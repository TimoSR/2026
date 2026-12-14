//! Writes the code that an output block is replaced with.
//!
//! A block with values becomes:
//!
//! ```text
//! {
//!     use ::azt::macro_support::IOutputValueContract as _;
//!     let mut azt_output_block: Vec<u8> = Vec::with_capacity(<text size + room for the values>);
//!     azt_output_block.extend_from_slice(b"distance = ");
//!     (&(distance)).write_output_value(&mut azt_output_block);
//!     azt_output_block.extend_from_slice(b" meters.\n");
//!     ::azt::macro_support::write_block_to_console(&azt_output_block);
//! }
//! ```
//!
//! A block of plain text needs no buffer and becomes one constant:
//!
//! ```text
//! {
//!     let azt_output_text: &[u8] = b"Please give me input!\n";
//!     ::azt::macro_support::write_block_to_console(azt_output_text);
//! }
//! ```
//!
//! Either way the finished program sends a block out in a single write.

use std::str::FromStr;

use proc_macro;

use crate::block_reader;
use crate::compile_error;

/// The room reserved for what one value prints, on top of the exact size of
/// the text. Most values are numbers, and a typical `f64` prints in at most
/// about 20 characters. A block that needs more still works: the buffer grows.
const RESERVED_BYTES_PER_VALUE: usize = 24;

const GENERATED_CODE_DOES_NOT_PARSE: &str =
    "azt internal error: the code generated for this output block does not parse";

/// Where a finished block is sent.
#[derive(Clone, Copy)]
enum Destination
{
    Console,
    /// The variable `azt_output_writer`, which holds the caller's writer.
    Writer,
}

/// `azt::output! { << line << line }`
pub fn write_console_output(input: proc_macro::TokenStream) -> proc_macro::TokenStream
{
    let token_list = block_reader::list_of(input);

    let block = match block_reader::read_block(&token_list)
    {
        Ok(block) => block,
        Err(error) => return compile_error::at(error.message, error.span),
    };

    let mut code = GeneratedCode::new();
    add_block_statements(&mut code, block, Destination::Console);

    return code.into_block();
}

/// `azt::output::to! { writer: <expression>, << line << line }`
pub fn write_writer_output(input: proc_macro::TokenStream) -> proc_macro::TokenStream
{
    let token_list = block_reader::list_of(input);

    let writer_split = match block_reader::split_off_writer(&token_list)
    {
        Ok(writer_split) => writer_split,
        Err(error) => return compile_error::at(error.message, error.span),
    };

    let line_token_list = &token_list[writer_split.first_line_index..];

    let block = match block_reader::read_block(line_token_list)
    {
        Ok(block) => block,
        Err(error) => return compile_error::at(error.message, error.span),
    };

    let mut code = GeneratedCode::new();
    let hygienic_span = proc_macro::Span::mixed_site();

    if block.pieces.is_empty()
    {
        // No lines: nothing is written. The writer is still mentioned, so that
        // the caller gets no "unused variable" warning for it while a block
        // is empty, for example with all its lines commented out.
        code.add_source("let _ =", hygienic_span);
        code.add_tokens(writer_split.writer_tokens);
        code.add_source(";", hygienic_span);

        return code.into_block();
    }

    // The writer is evaluated first, before any of the values.
    code.add_source("let mut azt_output_writer =", hygienic_span);
    code.add_tokens(writer_split.writer_tokens);
    code.add_source(";", hygienic_span);

    add_block_statements(&mut code, block, Destination::Writer);

    return code.into_block();
}

fn add_block_statements(
    code: &mut GeneratedCode,
    block: block_reader::Block,
    destination: Destination,
)
{
    if block.pieces.is_empty()
    {
        return;
    }

    if block.value_count == 0
    {
        add_plain_text_statements(code, block, destination);
        return;
    }

    let hygienic_span = proc_macro::Span::mixed_site();

    // Lets the statements below call `write_output_value` on the values.
    code.add_source(
        "use ::azt::macro_support::IOutputValueContract as _;",
        hygienic_span,
    );

    // The size of the text is known here, at compile time, so the buffer
    // rarely has to grow.
    let reserved_byte_count = block.text_byte_count + block.value_count * RESERVED_BYTES_PER_VALUE;
    let reserved_byte_count_token = number_token(reserved_byte_count, hygienic_span);
    let reserved_byte_count_argument = parenthesized(reserved_byte_count_token, hygienic_span);

    code.add_source(
        "let mut azt_output_block: ::std::vec::Vec<u8> = ::std::vec::Vec::with_capacity",
        hygienic_span,
    );
    code.add_token(reserved_byte_count_argument);
    code.add_source(";", hygienic_span);

    for piece in block.pieces
    {
        match piece
        {
            block_reader::Piece::Text(text) =>
            {
                let text_token = byte_string_token(&text, hygienic_span);
                let text_argument = parenthesized(text_token, hygienic_span);

                code.add_source("azt_output_block.extend_from_slice", hygienic_span);
                code.add_token(text_argument);
                code.add_source(";", hygienic_span);
            }
            block_reader::Piece::Value(value) => add_value_statement(code, value),
        }
    }

    let send_statement = match destination
    {
        Destination::Console => "::azt::macro_support::write_block_to_console(&azt_output_block);",
        Destination::Writer =>
        {
            "::azt::macro_support::write_block(&mut azt_output_writer, &azt_output_block);"
        }
    };

    code.add_source(send_statement, hygienic_span);
}

/// A block without values is one piece of text, known in full at compile time.
/// It is written straight from the program's constants: no buffer, nothing to
/// format.
fn add_plain_text_statements(
    code: &mut GeneratedCode,
    block: block_reader::Block,
    destination: Destination,
)
{
    let hygienic_span = proc_macro::Span::mixed_site();

    let send_statement = match destination
    {
        Destination::Console => "::azt::macro_support::write_block_to_console(azt_output_text);",
        Destination::Writer =>
        {
            "::azt::macro_support::write_block(&mut azt_output_writer, azt_output_text);"
        }
    };

    for piece in block.pieces
    {
        let block_reader::Piece::Text(text) = piece
        else
        {
            continue;
        };

        code.add_source("let azt_output_text: &[u8] =", hygienic_span);
        code.add_token(byte_string_token(&text, hygienic_span));
        code.add_source(";", hygienic_span);
        code.add_source(send_statement, hygienic_span);
    }
}

/// `(&(value)).write_output_value(&mut azt_output_block);`
fn add_value_statement(code: &mut GeneratedCode, value: block_reader::ValuePiece)
{
    // Compiler messages about this statement point at the `{value}` it was
    // written for, for example when the value is of a type that cannot be
    // printed.
    let value_span = proc_macro::Span::mixed_site().located_at(value.span);

    // The caller's tokens are passed on untouched, so every name in them
    // keeps its own place: a misspelled variable is reported at the variable,
    // and the editor can follow it. The parentheses around them keep an
    // expression such as `{distance / time}` together.
    let value_token = parenthesized_stream(value.tokens, value_span);

    let mut reference_tokens = source_tokens("&", value_span);
    reference_tokens.extend([value_token]);

    let receiver_token = parenthesized_stream(reference_tokens, value_span);

    code.add_token(receiver_token);
    code.add_source(".write_output_value(&mut azt_output_block);", value_span);
}

/// The code a macro call is replaced with, built up statement by statement.
struct GeneratedCode
{
    tokens: proc_macro::TokenStream,
}

impl GeneratedCode
{
    fn new() -> GeneratedCode
    {
        return GeneratedCode {
            tokens: proc_macro::TokenStream::new(),
        };
    }

    /// Adds code that is written out in this file.
    ///
    /// `span` says where compiler messages about it point. A hygienic span
    /// also hides the variables in it from the caller's code: a `{value}`
    /// that happens to use the name `azt_output_block` still means the
    /// caller's own variable.
    fn add_source(&mut self, source: &str, span: proc_macro::Span)
    {
        self.tokens.extend(source_tokens(source, span));
    }

    /// Adds tokens that are complete already, such as the caller's writer expression.
    fn add_tokens(&mut self, tokens: proc_macro::TokenStream)
    {
        self.tokens.extend(tokens);
    }

    fn add_token(&mut self, token: proc_macro::TokenTree)
    {
        self.tokens.extend([token]);
    }

    /// Wraps the statements in `{ ... }`: one block, valid as a statement and
    /// as an expression.
    fn into_block(self) -> proc_macro::TokenStream
    {
        let hygienic_span = proc_macro::Span::mixed_site();
        let block_token = group_token(proc_macro::Delimiter::Brace, self.tokens, hygienic_span);

        return proc_macro::TokenStream::from(block_token);
    }
}

/// Turns code written out in this file into tokens that all carry `span`.
fn source_tokens(source: &str, span: proc_macro::Span) -> proc_macro::TokenStream
{
    match proc_macro::TokenStream::from_str(source)
    {
        Ok(tokens) => return with_span(tokens, span),
        // Every snippet in this file is fixed text, so this cannot happen. If
        // it ever does, the caller gets a compiler message instead of
        // silently wrong code.
        Err(_lex_error) => return compile_error::at(GENERATED_CODE_DOES_NOT_PARSE, span),
    }
}

/// Gives every token the same span, also the tokens inside brackets.
fn with_span(tokens: proc_macro::TokenStream, span: proc_macro::Span) -> proc_macro::TokenStream
{
    let mut located_tokens = proc_macro::TokenStream::new();

    for token in tokens
    {
        match token
        {
            proc_macro::TokenTree::Group(group) =>
            {
                let located_inner_tokens = with_span(group.stream(), span);
                let located_group = group_token(group.delimiter(), located_inner_tokens, span);

                located_tokens.extend([located_group]);
            }
            mut single_token =>
            {
                single_token.set_span(span);
                located_tokens.extend([single_token]);
            }
        }
    }

    return located_tokens;
}

fn group_token(
    delimiter: proc_macro::Delimiter,
    inner_tokens: proc_macro::TokenStream,
    span: proc_macro::Span,
) -> proc_macro::TokenTree
{
    let mut group = proc_macro::Group::new(delimiter, inner_tokens);
    group.set_span(span);

    return proc_macro::TokenTree::Group(group);
}

/// `(token)`
fn parenthesized(token: proc_macro::TokenTree, span: proc_macro::Span) -> proc_macro::TokenTree
{
    let inner_tokens = proc_macro::TokenStream::from(token);

    return parenthesized_stream(inner_tokens, span);
}

/// `(tokens)`
fn parenthesized_stream(
    inner_tokens: proc_macro::TokenStream,
    span: proc_macro::Span,
) -> proc_macro::TokenTree
{
    return group_token(proc_macro::Delimiter::Parenthesis, inner_tokens, span);
}

/// `b"text"`
fn byte_string_token(text: &str, span: proc_macro::Span) -> proc_macro::TokenTree
{
    let mut literal = proc_macro::Literal::byte_string(text.as_bytes());
    literal.set_span(span);

    return proc_macro::TokenTree::Literal(literal);
}

/// `1356`
fn number_token(number: usize, span: proc_macro::Span) -> proc_macro::TokenTree
{
    let mut literal = proc_macro::Literal::usize_unsuffixed(number);
    literal.set_span(span);

    return proc_macro::TokenTree::Literal(literal);
}
