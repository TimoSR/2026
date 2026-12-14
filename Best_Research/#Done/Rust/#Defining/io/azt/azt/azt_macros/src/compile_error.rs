//! Turns a mistake in an output block into a compiler message.

use proc_macro;

/// Writes the code `{ compile_error!("message"); }`.
///
/// Every token gets `span`, so the compiler underlines that place in the
/// caller's code. The braces make the code valid both where a statement and
/// where an expression is expected.
pub fn at(message: &str, span: proc_macro::Span) -> proc_macro::TokenStream
{
    let mut message_literal = proc_macro::Literal::string(message);
    message_literal.set_span(span);

    let message_token = proc_macro::TokenTree::Literal(message_literal);
    let message_tokens = proc_macro::TokenStream::from(message_token);

    let mut argument_group =
        proc_macro::Group::new(proc_macro::Delimiter::Parenthesis, message_tokens);
    argument_group.set_span(span);

    let macro_name = proc_macro::Ident::new("compile_error", span);

    let mut exclamation_mark = proc_macro::Punct::new('!', proc_macro::Spacing::Alone);
    exclamation_mark.set_span(span);

    let mut semicolon = proc_macro::Punct::new(';', proc_macro::Spacing::Alone);
    semicolon.set_span(span);

    let statement_token_list = [
        proc_macro::TokenTree::Ident(macro_name),
        proc_macro::TokenTree::Punct(exclamation_mark),
        proc_macro::TokenTree::Group(argument_group),
        proc_macro::TokenTree::Punct(semicolon),
    ];

    let mut statement_tokens = proc_macro::TokenStream::new();
    statement_tokens.extend(statement_token_list);

    let mut block_group = proc_macro::Group::new(proc_macro::Delimiter::Brace, statement_tokens);
    block_group.set_span(span);

    let block_token = proc_macro::TokenTree::Group(block_group);

    return proc_macro::TokenStream::from(block_token);
}
