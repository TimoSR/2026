use proc_macro::{Delimiter, TokenStream, TokenTree};

/// Registers a `const` or immutable `static` config item for automatic link-time discovery
/// by `devspec::generate()`.
///
/// Requirements:
/// - Must be placed on a named, typed `const` or immutable `static` (takes no arguments).
/// - The value's type must implement `serde::Serialize` and serialize to a JSON object.
/// - Register at most one config per crate.
///
/// Example:
/// ```ignore
/// #[devspec::config]
/// pub const CONFIG: Config = Config { ... };
/// ```
#[proc_macro_attribute]
pub fn config(attr: TokenStream, item: TokenStream) -> TokenStream
{
    if !attr.is_empty()
    {
        return compile_error(
            "#[devspec::config] does not take arguments; place it directly on `pub const CONFIG: Config = ...;`",
        );
    }

    let header_tokens = collect_header_tokens(&item);
    let config_ident = match parse_config_ident(&header_tokens)
    {
        Ok(ident) => ident,
        Err(message) => return compile_error(message),
    };

    let registration_code = format!(
        "const _: () = {{\
            fn __devspec_serialize_config() -> ::devspec::__private::SerializeResult\
            {{\
                return ::devspec::__private::to_json_value(&{config_ident});\
            }}\
            #[::devspec::__private::linkme::distributed_slice(::devspec::__private::REGISTRY)]\
            #[linkme(crate = ::devspec::__private::linkme)]\
            static __DEVSPEC_REGISTERED_CONFIG: ::devspec::__private::RegisteredConfig =\
                ::devspec::__private::RegisteredConfig {{\
                    module_path: module_path!(),\
                    source_file: file!(),\
                    serialize: __devspec_serialize_config,\
                }};\
        }};"
    );
    let registration = match registration_code.parse::<TokenStream>()
    {
        Ok(stream) => stream,
        Err(_) =>
        {
            return compile_error("failed to generate devspec config registration");
        }
    };

    let mut output = item;
    output.extend(registration);
    return output;
}

#[derive(Debug, PartialEq, Eq)]
enum HeaderToken
{
    Ident(String),
    Punct(char),
    Group(GroupKind),
    Other,
}

#[derive(Debug, PartialEq, Eq)]
enum GroupKind
{
    Bracket,
    Parenthesis,
    Other,
}

fn collect_header_tokens(tokens: &TokenStream) -> Vec<HeaderToken>
{
    let mut header_tokens = Vec::new();

    for token in tokens.clone()
    {
        match token
        {
            TokenTree::Ident(ident) =>
            {
                header_tokens.push(HeaderToken::Ident(ident.to_string()));
            }
            TokenTree::Punct(punct) =>
            {
                let character = punct.as_char();
                header_tokens.push(HeaderToken::Punct(character));
                if character == '=' || character == ';'
                {
                    break;
                }
            }
            TokenTree::Group(group) =>
            {
                let kind = match group.delimiter()
                {
                    Delimiter::Bracket => GroupKind::Bracket,
                    Delimiter::Parenthesis => GroupKind::Parenthesis,
                    _ => GroupKind::Other,
                };
                header_tokens.push(HeaderToken::Group(kind));
            }
            TokenTree::Literal(_) =>
            {
                header_tokens.push(HeaderToken::Other);
            }
        }
    }

    return header_tokens;
}

fn parse_config_ident(tokens: &[HeaderToken]) -> Result<String, &'static str>
{
    let mut index = 0;

    // Skip leading outer attributes such as `#[allow(...)]` or doc comments (`#[doc = ...]`).
    while index + 1 < tokens.len()
    {
        let is_attribute = matches!(tokens[index], HeaderToken::Punct('#'))
            && matches!(tokens[index + 1], HeaderToken::Group(GroupKind::Bracket));
        if is_attribute
        {
            index += 2;
            continue;
        }
        break;
    }

    // Skip optional visibility (`pub`, `pub(crate)`, `pub(super)`, ...).
    if let Some(HeaderToken::Ident(keyword)) = tokens.get(index)
    {
        if keyword == "pub"
        {
            index += 1;
            if matches!(
                tokens.get(index),
                Some(HeaderToken::Group(GroupKind::Parenthesis))
            )
            {
                index += 1;
            }
        }
    }

    let item_keyword = match tokens.get(index)
    {
        Some(HeaderToken::Ident(keyword)) if keyword == "const" || keyword == "static" =>
        {
            index += 1;
            keyword.as_str()
        }
        _ =>
        {
            return Err(
                "#[devspec::config] must be applied to a `const` or immutable `static` item (for example `pub const CONFIG: Config = ...;`)",
            );
        }
    };

    let config_ident = match tokens.get(index)
    {
        Some(HeaderToken::Ident(name)) if name == "fn" || name == "unsafe" =>
        {
            return Err(
                "#[devspec::config] cannot be applied to a function; place it on a `const` or immutable `static` item",
            );
        }
        Some(HeaderToken::Ident(name)) if item_keyword == "static" && name == "mut" =>
        {
            return Err(
                "#[devspec::config] cannot be applied to a `static mut` item; use `const` or immutable `static`",
            );
        }
        Some(HeaderToken::Ident(name)) if name == "_" =>
        {
            return Err(
                "#[devspec::config] requires a named `const` or `static` item (not `_`)",
            );
        }
        Some(HeaderToken::Ident(name)) =>
        {
            index += 1;
            name.clone()
        }
        _ =>
        {
            return Err(
                "#[devspec::config] must be applied to a `const` or immutable `static` item (for example `pub const CONFIG: Config = ...;`)",
            );
        }
    };

    match tokens.get(index)
    {
        Some(HeaderToken::Punct(':')) => return Ok(config_ident),
        _ =>
        {
            return Err(
                "#[devspec::config] must be applied to a typed `const` or `static` item (for example `pub const CONFIG: Config = ...;`)",
            );
        }
    }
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

#[cfg(test)]
mod tests
{
    use super::{GroupKind, HeaderToken, parse_config_ident};

    fn ident(name: &str) -> HeaderToken
    {
        return HeaderToken::Ident(name.to_string());
    }

    #[test]
    fn parses_public_const_config()
    {
        let tokens = [
            ident("pub"),
            ident("const"),
            ident("CONFIG"),
            HeaderToken::Punct(':'),
            ident("Config"),
        ];

        assert_eq!(parse_config_ident(&tokens), Ok("CONFIG".to_string()));
    }

    #[test]
    fn parses_attributed_pub_crate_static_config()
    {
        let tokens = [
            HeaderToken::Punct('#'),
            HeaderToken::Group(GroupKind::Bracket),
            HeaderToken::Punct('#'),
            HeaderToken::Group(GroupKind::Bracket),
            ident("pub"),
            HeaderToken::Group(GroupKind::Parenthesis),
            ident("static"),
            ident("SETTINGS"),
            HeaderToken::Punct(':'),
            ident("Settings"),
        ];

        assert_eq!(parse_config_ident(&tokens), Ok("SETTINGS".to_string()));
    }

    #[test]
    fn rejects_const_fn()
    {
        let tokens = [
            ident("pub"),
            ident("const"),
            ident("fn"),
            ident("build_config"),
        ];

        let error = parse_config_ident(&tokens).expect_err("const fn should be rejected");
        assert!(error.contains("function"));
    }

    #[test]
    fn rejects_const_unsafe_fn()
    {
        let tokens = [
            ident("pub"),
            ident("const"),
            ident("unsafe"),
            ident("fn"),
            ident("build_config"),
        ];

        let error = parse_config_ident(&tokens).expect_err("const unsafe fn should be rejected");
        assert!(error.contains("function"));
    }

    #[test]
    fn rejects_fn_returning_const_pointer()
    {
        let tokens = [
            ident("pub"),
            ident("fn"),
            ident("pointer"),
            HeaderToken::Group(GroupKind::Parenthesis),
            HeaderToken::Punct('-'),
            HeaderToken::Punct('>'),
            HeaderToken::Punct('*'),
            ident("const"),
            ident("u8"),
        ];

        assert!(parse_config_ident(&tokens).is_err());
    }

    #[test]
    fn rejects_static_mut()
    {
        let tokens = [
            ident("pub"),
            ident("static"),
            ident("mut"),
            ident("CONFIG"),
            HeaderToken::Punct(':'),
            ident("Config"),
        ];

        let error = parse_config_ident(&tokens).expect_err("static mut should be rejected");
        assert!(error.contains("static mut"));
    }

    #[test]
    fn rejects_unnamed_const()
    {
        let tokens = [
            ident("const"),
            ident("_"),
            HeaderToken::Punct(':'),
            ident("Config"),
        ];

        let error = parse_config_ident(&tokens).expect_err("const _ should be rejected");
        assert!(error.contains("named"));
    }

    #[test]
    fn rejects_struct_item()
    {
        let tokens = [
            ident("pub"),
            ident("struct"),
            ident("Config"),
            HeaderToken::Group(GroupKind::Other),
        ];

        assert!(parse_config_ident(&tokens).is_err());
    }
}
