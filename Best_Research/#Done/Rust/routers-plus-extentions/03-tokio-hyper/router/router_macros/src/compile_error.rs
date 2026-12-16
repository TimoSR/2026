use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Emits `compile_error!("message");` with every token anchored to `span` so
/// the compiler underlines the exact offending token in the caller's code.
pub(crate) fn at(message: &str, span: Span) -> TokenStream
{
    let mut message_literal = Literal::string(message);
    message_literal.set_span(span);

    let message_tokens = TokenStream::from(TokenTree::Literal(message_literal));

    let mut argument_group = Group::new(Delimiter::Parenthesis, message_tokens);
    argument_group.set_span(span);

    let macro_name = Ident::new("compile_error", span);

    let mut exclamation = Punct::new('!', Spacing::Alone);
    exclamation.set_span(span);

    let mut semicolon = Punct::new(';', Spacing::Alone);
    semicolon.set_span(span);

    let mut tokens = TokenStream::new();
    tokens.extend([
        TokenTree::Ident(macro_name),
        TokenTree::Punct(exclamation),
        TokenTree::Group(argument_group),
        TokenTree::Punct(semicolon),
    ]);

    return tokens;
}

/// Emits `compile_error!("message");` at `Span::call_site()`.
pub(crate) fn make(message: &str) -> TokenStream
{
    return at(message, Span::call_site());
}
