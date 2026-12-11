use proc_macro::{TokenStream, TokenTree};

/// Registers a `const` or `static` config item for automatic discovery by `config_overview::generate()`.
///
/// Example:
/// ```ignore
/// #[config_overview::register]
/// pub const CONFIG: Config = Config { ... };
/// ```
#[proc_macro_attribute]
pub fn register(attr: TokenStream, item: TokenStream) -> TokenStream
{
    if !attr.is_empty()
    {
        return compile_error(
            "#[config_overview::register] does not take arguments; place it directly on `pub const CONFIG: Config = ...;`",
        );
    }

    let config_ident = match find_config_ident(&item)
    {
        Some(ident) => ident,
        None =>
        {
            return compile_error(
                "#[config_overview::register] must be applied to a `const` or `static` item (for example `pub const CONFIG: Config = ...;`)",
            );
        }
    };

    let registration_code = format!("::config_overview::register_config!({config_ident});");
    let registration = match registration_code.parse::<TokenStream>()
    {
        Ok(stream) => stream,
        Err(_) =>
        {
            return compile_error("failed to generate config_overview registration");
        }
    };

    let mut output = item;
    output.extend(registration);
    return output;
}

fn find_config_ident(tokens: &TokenStream) -> Option<String>
{
    let mut expect_ident = false;

    for token in tokens.clone()
    {
        if let TokenTree::Ident(ident) = token
        {
            let text = ident.to_string();
            if expect_ident
            {
                if text == "mut"
                {
                    continue;
                }

                return Some(text);
            }

            if text == "const" || text == "static"
            {
                expect_ident = true;
            }
        }
    }

    return None;
}

fn compile_error(message: &str) -> TokenStream
{
    let source = format!("compile_error!({message:?});");
    match source.parse::<TokenStream>()
    {
        Ok(stream) => return stream,
        Err(_) => return TokenStream::new(),
    }
}
