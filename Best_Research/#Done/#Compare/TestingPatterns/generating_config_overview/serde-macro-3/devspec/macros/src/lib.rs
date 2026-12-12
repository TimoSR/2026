use proc_macro::{Delimiter, TokenStream, TokenTree};

/// Registers a `const` or immutable `static` config item for automatic link-time discovery
/// by `devspec::generate()`.
///
/// Requirements:
/// - Must be placed on a named, typed `const` or immutable `static`.
/// - Accepts no arguments or an optional `version = <version>` where `<version>` is a
///   `major`, `major.minor`, or `major.minor.patch` version (bare or quoted, for example
///   `version = 1`, `version = 1.1`, `version = 1.1.0`, or `version = "1.1"`).
/// - The value's type must implement `serde::Serialize` and serialize to a JSON object.
/// - Register either one unversioned config per crate, or multiple configs with distinct
///   `version = ...` values per crate (wrapped under `"v1"`, `"v1.1"`, `"v2"`, ... in `<crate>.json`).
///
/// Examples:
/// ```ignore
/// #[devspec::config]
/// pub const CONFIG: Config = Config { ... };
///
/// #[devspec::config(version = 1)]
/// pub const CONFIG_V1: ConfigV1 = ConfigV1 { ... };
///
/// #[devspec::config(version = 1.1)]
/// pub const CONFIG_V1_1: ConfigV1_1 = ConfigV1_1 { ... };
/// ```
#[proc_macro_attribute]
pub fn config(attr: TokenStream, item: TokenStream) -> TokenStream
{
    let attr_tokens = collect_attr_tokens(&attr);
    let version = match parse_config_version(&attr_tokens)
    {
        Ok(version) => version,
        Err(message) => return compile_error(message),
    };

    let header_tokens = collect_header_tokens(&item);
    let config_ident = match parse_config_ident(&header_tokens)
    {
        Ok(ident) => ident,
        Err(message) => return compile_error(message),
    };

    let version_expr = match version
    {
        Some(parsed) =>
        {
            let minor_expr = match parsed.minor
            {
                Some(minor) => format!("Some({minor}u32)"),
                None => "None".to_string(),
            };
            let patch_expr = match parsed.patch
            {
                Some(patch) => format!("Some({patch}u32)"),
                None => "None".to_string(),
            };
            format!(
                "Some(::devspec::__private::ConfigVersion {{ major: {}u32, minor: {minor_expr}, patch: {patch_expr} }})",
                parsed.major,
            )
        }
        None => "None".to_string(),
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
                    version: {version_expr},\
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
enum AttrToken
{
    Ident(String),
    Punct(char),
    Literal(String),
    Other,
}

fn collect_attr_tokens(tokens: &TokenStream) -> Vec<AttrToken>
{
    let mut attr_tokens = Vec::new();

    for token in tokens.clone()
    {
        match token
        {
            TokenTree::Ident(ident) =>
            {
                attr_tokens.push(AttrToken::Ident(ident.to_string()));
            }
            TokenTree::Punct(punct) =>
            {
                attr_tokens.push(AttrToken::Punct(punct.as_char()));
            }
            TokenTree::Literal(literal) =>
            {
                attr_tokens.push(AttrToken::Literal(literal.to_string()));
            }
            TokenTree::Group(_) =>
            {
                attr_tokens.push(AttrToken::Other);
            }
        }
    }

    return attr_tokens;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ParsedVersion
{
    major: u32,
    minor: Option<u32>,
    patch: Option<u32>,
}

fn parse_config_version(tokens: &[AttrToken]) -> Result<Option<ParsedVersion>, &'static str>
{
    if tokens.is_empty()
    {
        return Ok(None);
    }

    // Allow an optional trailing comma: `#[devspec::config(version = 1.1,)]`.
    let trimmed_tokens = match tokens.last()
    {
        Some(AttrToken::Punct(',')) => &tokens[..tokens.len() - 1],
        _ => tokens,
    };

    if trimmed_tokens.len() < 3
    {
        return Err(
            "#[devspec::config] only accepts an optional `version = <major[.minor[.patch]]>` argument (for example `#[devspec::config(version = 1.1)]`)",
        );
    }

    match &trimmed_tokens[0]
    {
        AttrToken::Ident(key) if key == "version" =>
        {}
        _ =>
        {
            return Err(
                "#[devspec::config] only accepts an optional `version = <major[.minor[.patch]]>` argument (for example `#[devspec::config(version = 1.1)]`)",
            );
        }
    }

    if trimmed_tokens[1] != AttrToken::Punct('=')
    {
        return Err(
            "#[devspec::config(version = ...)] requires `=` followed by a version (for example `#[devspec::config(version = 1.1)]`)",
        );
    }

    let value_tokens = &trimmed_tokens[2..];
    let version_text = extract_version_text(value_tokens)?;
    let parsed = parse_version_text(&version_text)?;
    return Ok(Some(parsed));
}

fn extract_version_text(value_tokens: &[AttrToken]) -> Result<String, &'static str>
{
    match value_tokens
    {
        // Single numeric literal (`1`, `1.1`) or quoted string (`"1"`, `"1.1"`, `"1.1.0"`).
        [AttrToken::Literal(raw)] =>
        {
            if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2
            {
                return Ok(raw[1..raw.len() - 1].to_string());
            }
            return Ok(raw.clone());
        }
        // Bare three-part version (`1.1.0`), which Rust lexes as `Literal("1.1")`, `Punct('.')`, `Literal("0")`.
        [AttrToken::Literal(first), AttrToken::Punct('.'), AttrToken::Literal(third)] =>
        {
            if first.starts_with('"') || third.starts_with('"')
            {
                return Err(
                    "#[devspec::config(version = ...)] cannot mix quoted and unquoted version parts",
                );
            }
            if !first.contains('.') || third.contains('.')
            {
                return Err(
                    "#[devspec::config(version = ...)] requires `major`, `major.minor`, or `major.minor.patch` (for example `1`, `1.1`, or `1.1.0`)",
                );
            }
            return Ok(format!("{first}.{third}"));
        }
        _ =>
        {
            return Err(
                "#[devspec::config(version = ...)] requires `major`, `major.minor`, or `major.minor.patch` (for example `1`, `1.1`, `1.1.0`, or `\"1.1\"`)",
            );
        }
    }
}

fn parse_version_text(text: &str) -> Result<ParsedVersion, &'static str>
{
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split('.')
    {
        parts.push(part);
    }

    if parts.is_empty() || parts.len() > 3
    {
        return Err(
            "#[devspec::config(version = ...)] requires `major`, `major.minor`, or `major.minor.patch` (for example `1`, `1.1`, or `1.1.0`)",
        );
    }

    let major = parse_version_component(parts[0])?;
    let minor = if parts.len() >= 2
    {
        Some(parse_version_component(parts[1])?)
    }
    else
    {
        None
    };
    let patch = if parts.len() == 3
    {
        Some(parse_version_component(parts[2])?)
    }
    else
    {
        None
    };

    let all_zero = major == 0 && minor.unwrap_or(0) == 0 && patch.unwrap_or(0) == 0;
    if all_zero
    {
        return Err(
            "#[devspec::config(version = ...)] must be greater than 0 (for example `version = 1` or `version = 0.1`)",
        );
    }

    return Ok(ParsedVersion {
        major,
        minor,
        patch,
    });
}

fn parse_version_component(part: &str) -> Result<u32, &'static str>
{
    if part.is_empty()
    {
        return Err(
            "#[devspec::config(version = ...)] version components must be non-empty unsigned integers",
        );
    }

    // Reject leading zeros on multi-digit components (e.g. `1.01`) so every version has one canonical form.
    if part.len() > 1 && part.starts_with('0')
    {
        return Err(
            "#[devspec::config(version = ...)] version components cannot have leading zeros (use `1.1` instead of `1.01`)",
        );
    }

    for byte in part.bytes()
    {
        if !byte.is_ascii_digit()
        {
            return Err(
                "#[devspec::config(version = ...)] requires numeric `major`, `major.minor`, or `major.minor.patch` components (for example `1`, `1.1`, or `1.1.0`)",
            );
        }
    }

    match part.parse::<u32>()
    {
        Ok(value) => return Ok(value),
        Err(_) =>
        {
            return Err("#[devspec::config(version = ...)] version component overflows u32");
        }
    }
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
    use super::{
        AttrToken, GroupKind, HeaderToken, ParsedVersion, parse_config_ident, parse_config_version,
    };

    fn ident(name: &str) -> HeaderToken
    {
        return HeaderToken::Ident(name.to_string());
    }

    #[test]
    fn parses_empty_config_attribute_as_no_version()
    {
        assert_eq!(parse_config_version(&[]), Ok(None));
    }

    #[test]
    fn parses_major_version_attribute()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("1".to_string()),
        ];

        assert_eq!(
            parse_config_version(&tokens),
            Ok(Some(ParsedVersion {
                major: 1,
                minor: None,
                patch: None,
            })),
        );
    }

    #[test]
    fn parses_major_minor_version_attribute()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("1.10".to_string()),
        ];

        assert_eq!(
            parse_config_version(&tokens),
            Ok(Some(ParsedVersion {
                major: 1,
                minor: Some(10),
                patch: None,
            })),
        );
    }

    #[test]
    fn parses_major_minor_patch_bare_version_attribute()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("1.1".to_string()),
            AttrToken::Punct('.'),
            AttrToken::Literal("0".to_string()),
        ];

        assert_eq!(
            parse_config_version(&tokens),
            Ok(Some(ParsedVersion {
                major: 1,
                minor: Some(1),
                patch: Some(0),
            })),
        );
    }

    #[test]
    fn parses_quoted_dotted_version_attribute()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("\"0.1.2\"".to_string()),
        ];

        assert_eq!(
            parse_config_version(&tokens),
            Ok(Some(ParsedVersion {
                major: 0,
                minor: Some(1),
                patch: Some(2),
            })),
        );
    }

    #[test]
    fn parses_version_attribute_with_trailing_comma()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("42.1".to_string()),
            AttrToken::Punct(','),
        ];

        assert_eq!(
            parse_config_version(&tokens),
            Ok(Some(ParsedVersion {
                major: 42,
                minor: Some(1),
                patch: None,
            })),
        );
    }

    #[test]
    fn rejects_all_zero_versions()
    {
        let zero_tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("0".to_string()),
        ];
        let zero_minor_tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("0.0".to_string()),
        ];

        assert!(parse_config_version(&zero_tokens).is_err());
        assert!(parse_config_version(&zero_minor_tokens).is_err());
    }

    #[test]
    fn rejects_leading_zeros_in_version_components()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("1.01".to_string()),
        ];

        let error = parse_config_version(&tokens).expect_err("leading zeros should be rejected");
        assert!(error.contains("leading zeros"));
    }

    #[test]
    fn rejects_non_numeric_string_version()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("\"v1.1\"".to_string()),
        ];

        assert!(parse_config_version(&tokens).is_err());
    }

    #[test]
    fn rejects_four_part_version()
    {
        let tokens = [
            AttrToken::Ident("version".to_string()),
            AttrToken::Punct('='),
            AttrToken::Literal("\"1.2.3.4\"".to_string()),
        ];

        assert!(parse_config_version(&tokens).is_err());
    }

    #[test]
    fn rejects_unknown_attribute_argument()
    {
        let tokens = [AttrToken::Ident("unexpected".to_string())];

        assert!(parse_config_version(&tokens).is_err());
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
