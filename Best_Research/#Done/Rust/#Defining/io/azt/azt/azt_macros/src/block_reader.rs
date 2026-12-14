//! Reads the tokens of an output block and sorts them into text and values.
//!
//! ```text
//! << distance = {distance} meters.
//! << done!
//! ```
//!
//! Every `<<` starts a line, `{...}` holds a value, and everything else is
//! text.
//!
//! The text is rebuilt exactly as it was typed, from where each token sits in
//! the source file: two tokens that touch stay together (`km/h`,
//! `well-known`, `accepted;`), and a gap of any size between two tokens, a
//! line break included, becomes one space.

use proc_macro;

/// One part of an output block, in the order it is printed.
pub enum Piece
{
    /// Text, with the line ends already in it.
    Text(String),
    /// A `{value}`.
    Value(ValuePiece),
}

pub struct ValuePiece
{
    /// The tokens between the braces, exactly as the caller wrote them.
    pub tokens: proc_macro::TokenStream,
    /// Where the braces are in the source file. Compiler messages about the
    /// value point here.
    pub span: proc_macro::Span,
}

/// An output block after reading.
pub struct Block
{
    pub pieces: Vec<Piece>,
    /// How many bytes of text the block prints, not counting what the values print.
    pub text_byte_count: usize,
    pub value_count: usize,
}

/// The first part of the input of `azt::output::to!`: the writer, and where
/// the lines begin.
pub struct WriterSplit
{
    /// The writer expression, exactly as the caller wrote it.
    pub writer_tokens: proc_macro::TokenStream,
    /// The place in the token list where the output lines start.
    pub first_line_index: usize,
}

/// A mistake in an output block, and the place the compiler should point at.
pub struct ReadError
{
    pub message: &'static str,
    pub span: proc_macro::Span,
}

const MISSING_LINE_MARKER: &str = "every output line starts with `<<`, for example: azt::output! { << distance = {distance} meters. }";

const EMPTY_VALUE: &str = "expected a value between `{` and `}`, for example: {distance}";

const MISSING_WRITER: &str = "azt::output::to! starts with the writer, for example: azt::output::to! { writer: &mut text, << distance = {distance} meters. }";

const MISSING_WRITER_COMMA: &str = "expected `,` after the writer, before the first `<<` line";

/// `<<` is two tokens.
const LINE_MARKER_TOKEN_COUNT: usize = 2;

/// A word that starts with an apostrophe, such as `'tis`, is two tokens.
const APOSTROPHE_WORD_TOKEN_COUNT: usize = 2;

/// `writer:` is two tokens.
const WRITER_LABEL_TOKEN_COUNT: usize = 2;

/// Where a run of tokens sits.
#[derive(Clone, Copy, PartialEq)]
enum Nesting
{
    /// Directly in the block, where `<<` starts a line.
    Block,
    /// Inside `[...]` or `(...)`, where `<<` is ordinary text.
    Brackets,
}

/// A place in the source file.
#[derive(Clone, Copy, PartialEq)]
struct SourcePosition
{
    line: usize,
    column: usize,
}

impl SourcePosition
{
    fn at_start_of(span: proc_macro::Span) -> SourcePosition
    {
        return SourcePosition {
            line: span.line(),
            column: span.column(),
        };
    }

    fn at_end_of(span: proc_macro::Span) -> SourcePosition
    {
        let end = span.end();

        return SourcePosition {
            line: end.line(),
            column: end.column(),
        };
    }
}

struct BlockReader
{
    pieces: Vec<Piece>,
    /// Text read since the last value. It becomes one piece when a value or
    /// the end of the block comes.
    pending_text: String,
    text_byte_count: usize,
    value_count: usize,
    /// False until the first `<<`.
    line_is_open: bool,
    /// Where the previous token of the current line ended. `None` right after
    /// a `<<`.
    previous_end: Option<SourcePosition>,
}

impl BlockReader
{
    const fn new() -> BlockReader
    {
        return BlockReader {
            pieces: Vec::new(),
            pending_text: String::new(),
            text_byte_count: 0,
            value_count: 0,
            line_is_open: false,
            previous_end: None,
        };
    }

    /// A `<<`: ends the line before it, if there is one, and starts the next.
    /// A `<<` with nothing behind it therefore prints an empty line.
    fn start_line(&mut self)
    {
        if self.line_is_open
        {
            self.pending_text.push('\n');
        }

        self.line_is_open = true;
        self.previous_end = None;
    }

    /// `starts_at` and `ends_at` are the same span for a single token.
    fn add_text(&mut self, text: &str, starts_at: proc_macro::Span, ends_at: proc_macro::Span)
    {
        self.add_gap_before(starts_at);
        self.pending_text.push_str(text);
        self.previous_end = Some(SourcePosition::at_end_of(ends_at));
    }

    fn add_value(&mut self, tokens: proc_macro::TokenStream, span: proc_macro::Span)
    {
        self.add_gap_before(span);
        self.finish_text_piece();

        let value = ValuePiece { tokens, span };
        self.pieces.push(Piece::Value(value));
        self.value_count += 1;
        self.previous_end = Some(SourcePosition::at_end_of(span));
    }

    /// A gap of any size between two tokens prints as one space.
    fn add_gap_before(&mut self, span: proc_macro::Span)
    {
        let Some(previous_end) = self.previous_end
        else
        {
            // The first token of a line: what comes before it is not part of the text.
            return;
        };

        if SourcePosition::at_start_of(span) != previous_end
        {
            self.pending_text.push(' ');
        }
    }

    fn finish_text_piece(&mut self)
    {
        if self.pending_text.is_empty()
        {
            return;
        }

        let text = std::mem::take(&mut self.pending_text);
        self.text_byte_count += text.len();
        self.pieces.push(Piece::Text(text));
    }

    fn finish(mut self) -> Block
    {
        if self.line_is_open
        {
            self.pending_text.push('\n');
        }

        self.finish_text_piece();

        return Block {
            pieces: self.pieces,
            text_byte_count: self.text_byte_count,
            value_count: self.value_count,
        };
    }
}

/// A token stream can only be walked from front to back. A list also allows
/// looking at the token after the current one.
pub fn list_of(tokens: proc_macro::TokenStream) -> Vec<proc_macro::TokenTree>
{
    let mut token_list = Vec::new();

    for token in tokens
    {
        token_list.push(token);
    }

    return token_list;
}

/// Reads the lines of an output block.
pub fn read_block(token_list: &[proc_macro::TokenTree]) -> Result<Block, ReadError>
{
    let mut reader = BlockReader::new();

    read_tokens(&mut reader, token_list, Nesting::Block)?;

    return Ok(reader.finish());
}

/// Splits `writer: <expression>, << line << line` into the writer and the lines.
pub fn split_off_writer(token_list: &[proc_macro::TokenTree]) -> Result<WriterSplit, ReadError>
{
    let starts_with_label = is_word(token_list, 0, "writer") && is_character(token_list, 1, ':');

    if !starts_with_label
    {
        let error = ReadError {
            message: MISSING_WRITER,
            span: span_at(token_list, 0),
        };
        return Err(error);
    }

    // The writer is an expression, and an expression may have commas of its
    // own: `pick::<First, Second>()`. So it ends at the first comma that is
    // followed by a `<<` line or by the end of the block.
    let mut comma_index = WRITER_LABEL_TOKEN_COUNT;

    while comma_index < token_list.len()
    {
        let is_last_token = comma_index + 1 == token_list.len();
        let is_followed_by_a_line = is_line_marker(token_list, comma_index + 1);
        let ends_the_writer =
            is_character(token_list, comma_index, ',') && (is_last_token || is_followed_by_a_line);

        if ends_the_writer
        {
            break;
        }

        comma_index += 1;
    }

    if comma_index == token_list.len()
    {
        let error = ReadError {
            message: MISSING_WRITER_COMMA,
            span: span_at(token_list, 0),
        };
        return Err(error);
    }

    if comma_index == WRITER_LABEL_TOKEN_COUNT
    {
        let error = ReadError {
            message: MISSING_WRITER,
            span: span_at(token_list, comma_index),
        };
        return Err(error);
    }

    let writer_tokens = stream_of(&token_list[WRITER_LABEL_TOKEN_COUNT..comma_index]);

    return Ok(WriterSplit {
        writer_tokens,
        first_line_index: comma_index + 1,
    });
}

fn read_tokens(
    reader: &mut BlockReader,
    token_list: &[proc_macro::TokenTree],
    nesting: Nesting,
) -> Result<(), ReadError>
{
    let mut index = 0;

    while index < token_list.len()
    {
        let token = &token_list[index];

        if nesting == Nesting::Block && is_line_marker(token_list, index)
        {
            reader.start_line();
            index += LINE_MARKER_TOKEN_COUNT;
            continue;
        }

        if !reader.line_is_open
        {
            let error = ReadError {
                message: MISSING_LINE_MARKER,
                span: token.span(),
            };
            return Err(error);
        }

        if is_apostrophe_word(token_list, index)
        {
            // `'tis` arrives as an apostrophe and a name: print it as the one
            // word it was typed as.
            let name_token = &token_list[index + 1];
            let word = format!("'{}", name_token);

            reader.add_text(&word, token.span(), name_token.span());
            index += APOSTROPHE_WORD_TOKEN_COUNT;
            continue;
        }

        match token
        {
            proc_macro::TokenTree::Group(group) => read_group(reader, group)?,
            // A word, a punctuation character, or a literal such as `1.0` or
            // `"quoted"`: printed as typed.
            proc_macro::TokenTree::Ident(_)
            | proc_macro::TokenTree::Punct(_)
            | proc_macro::TokenTree::Literal(_) =>
            {
                let text = token.to_string();
                reader.add_text(&text, token.span(), token.span());
            }
        }

        index += 1;
    }

    return Ok(());
}

fn read_group(reader: &mut BlockReader, group: &proc_macro::Group) -> Result<(), ReadError>
{
    let delimiter = group.delimiter();

    if delimiter == proc_macro::Delimiter::Brace
    {
        let value_tokens = group.stream();

        if value_tokens.is_empty()
        {
            let error = ReadError {
                message: EMPTY_VALUE,
                span: group.span(),
            };
            return Err(error);
        }

        reader.add_value(value_tokens, group.span());
        return Ok(());
    }

    let inner_token_list = list_of(group.stream());

    if delimiter == proc_macro::Delimiter::None
    {
        // An invisible group, which appears when another macro passes one of
        // its arguments on. Its content is read as if the group were not there.
        return read_tokens(reader, &inner_token_list, Nesting::Brackets);
    }

    // `[...]` and `(...)` are text, and a `{value}` inside them is still a
    // value: `[{distance}]`.
    let is_square = delimiter == proc_macro::Delimiter::Bracket;
    let opening_text = if is_square { "[" } else { "(" };
    let closing_text = if is_square { "]" } else { ")" };

    reader.add_text(opening_text, group.span_open(), group.span_open());
    read_tokens(reader, &inner_token_list, Nesting::Brackets)?;
    reader.add_text(closing_text, group.span_close(), group.span_close());

    return Ok(());
}

/// `<<` typed without a space arrives as two `<` tokens, the first one marked
/// as joined to the second.
fn is_line_marker(token_list: &[proc_macro::TokenTree], index: usize) -> bool
{
    let Some(proc_macro::TokenTree::Punct(first)) = token_list.get(index)
    else
    {
        return false;
    };

    let Some(proc_macro::TokenTree::Punct(second)) = token_list.get(index + 1)
    else
    {
        return false;
    };

    return first.as_char() == '<'
        && first.spacing() == proc_macro::Spacing::Joint
        && second.as_char() == '<';
}

/// An apostrophe directly followed by a name, as in `'tis`.
fn is_apostrophe_word(token_list: &[proc_macro::TokenTree], index: usize) -> bool
{
    let Some(proc_macro::TokenTree::Punct(apostrophe)) = token_list.get(index)
    else
    {
        return false;
    };

    let Some(proc_macro::TokenTree::Ident(_)) = token_list.get(index + 1)
    else
    {
        return false;
    };

    return apostrophe.as_char() == '\'' && apostrophe.spacing() == proc_macro::Spacing::Joint;
}

fn is_word(token_list: &[proc_macro::TokenTree], index: usize, expected_word: &str) -> bool
{
    let Some(proc_macro::TokenTree::Ident(word)) = token_list.get(index)
    else
    {
        return false;
    };

    return word.to_string() == expected_word;
}

fn is_character(
    token_list: &[proc_macro::TokenTree],
    index: usize,
    expected_character: char,
) -> bool
{
    let Some(proc_macro::TokenTree::Punct(character)) = token_list.get(index)
    else
    {
        return false;
    };

    return character.as_char() == expected_character;
}

/// The place of a token, or of the whole macro call when the list is shorter
/// than that.
fn span_at(token_list: &[proc_macro::TokenTree], index: usize) -> proc_macro::Span
{
    let Some(token) = token_list.get(index)
    else
    {
        return proc_macro::Span::call_site();
    };

    return token.span();
}

fn stream_of(token_list: &[proc_macro::TokenTree]) -> proc_macro::TokenStream
{
    let mut tokens = proc_macro::TokenStream::new();

    for token in token_list
    {
        tokens.extend([token.clone()]);
    }

    return tokens;
}
