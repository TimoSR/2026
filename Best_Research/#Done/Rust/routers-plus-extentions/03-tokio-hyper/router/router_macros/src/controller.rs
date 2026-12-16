use proc_macro::{Delimiter, Group, Span, TokenStream, TokenTree};

use crate::compile_error;

struct MacroError
{
    message: String,
    span: Span,
}

impl MacroError
{
    fn at(span: Span, message: String) -> MacroError
    {
        return MacroError { message, span };
    }
}

enum PrefixSpec
{
    Auto,
    Explicit(String),
}

struct RouteAttribute
{
    method: Option<String>,
    raw_path: String,
    span: Span,
}

#[derive(Clone)]
struct MiddlewareRef
{
    code: String,
    normalized: String,
    short_name: String,
    span: Span,
}

enum SkipMiddlewareSpec
{
    All,
    Specific(Vec<MiddlewareRef>),
}

enum ParamKind
{
    Services,
    ServiceRef
    {
        name: String,
        type_text: String,
    },
    PathStr
    {
        name: String,
        span: Span,
    },
    PathParsed
    {
        name: String,
        type_text: String,
        span: Span,
    },
}

struct ParsedMethod
{
    name: String,
    has_self: bool,
    params: Vec<ParamKind>,
}

struct RegisteredAction
{
    method: Option<String>,
    full_pattern: String,
    middlewares: Vec<String>,
    action: ParsedMethod,
}

pub(crate) fn expand_controller(attr: TokenStream, item: TokenStream) -> TokenStream
{
    let item_tokens: Vec<TokenTree> = collect_tokens(item);
    let prefix_result = parse_controller_prefix(attr);

    let (kept_outer_attrs, controller_middlewares, impl_index) =
        match parse_impl_outer_attributes(&item_tokens)
        {
            Ok(parsed) => parsed,
            Err(error) => return compile_error::at(&error.message, error.span),
        };

    let Some(TokenTree::Group(body_group)) = item_tokens.last()
    else
    {
        return compile_error::make(
            "#[router::controller] must be placed on an `impl ControllerType { ... }` block",
        );
    };
    if body_group.delimiter() != Delimiter::Brace
    {
        return compile_error::at(
            "#[router::controller] must be placed on an `impl ControllerType { ... }` block",
            body_group.span(),
        );
    }

    let header_after_impl = &item_tokens[impl_index + 1..item_tokens.len() - 1];
    let target_type_tokens = match extract_controller_target_tokens(header_after_impl)
    {
        Ok(tokens) => tokens,
        Err(error) => return compile_error::at(&error.message, error.span),
    };
    let controller_type = tokens_to_string(target_type_tokens);
    let controller_name_span = match target_type_tokens.last()
    {
        Some(token) => token.span(),
        None => Span::call_site(),
    };

    // From this point on, any error keeps the cleaned `impl` block + a stub `Controller`
    // impl so rustc does not emit cascade `unused_imports`, `dead_code`, or missing-trait noise.
    let prefix_spec = match prefix_result
    {
        Ok(spec) => spec,
        Err(error) =>
        {
            return emit_error_preserving_impl(
                &kept_outer_attrs,
                &item_tokens[impl_index],
                target_type_tokens,
                body_group,
                &controller_type,
                error,
            );
        }
    };

    if let Err(error) = validate_controller_name(&controller_type, controller_name_span)
    {
        return emit_error_preserving_impl(
            &kept_outer_attrs,
            &item_tokens[impl_index],
            target_type_tokens,
            body_group,
            &controller_type,
            error,
        );
    }

    let prefix = match prefix_spec
    {
        PrefixSpec::Auto => derive_route_prefix(&controller_type),
        PrefixSpec::Explicit(explicit) => explicit,
    };

    let (cleaned_body, actions) =
        match parse_impl_body(body_group.stream(), &prefix, &controller_middlewares)
        {
            Ok(result) => result,
            Err(error) =>
            {
                return emit_error_preserving_impl(
                    &kept_outer_attrs,
                    &item_tokens[impl_index],
                    target_type_tokens,
                    body_group,
                    &controller_type,
                    error,
                );
            }
        };

    let registration_stream = match generate_controller_impl(&controller_type, &actions)
    {
        Ok(stream) => stream,
        Err(error) =>
        {
            return emit_error_preserving_impl(
                &kept_outer_attrs,
                &item_tokens[impl_index],
                target_type_tokens,
                body_group,
                &controller_type,
                error,
            );
        }
    };

    let mut output = rebuild_impl_block(
        &kept_outer_attrs,
        &item_tokens[impl_index],
        target_type_tokens,
        cleaned_body,
        body_group.span(),
    );
    output.extend(registration_stream);

    return output;
}

fn rebuild_impl_block(
    kept_outer_attrs: &[TokenTree],
    impl_keyword: &TokenTree,
    target_type_tokens: &[TokenTree],
    cleaned_body: TokenStream,
    body_span: Span,
) -> TokenStream
{
    let mut output = TokenStream::new();
    for token in kept_outer_attrs
    {
        output.extend([token.clone()]);
    }
    output.extend([impl_keyword.clone()]);
    for token in target_type_tokens
    {
        output.extend([token.clone()]);
    }
    let mut rebuilt_body = Group::new(Delimiter::Brace, cleaned_body);
    rebuilt_body.set_span(body_span);
    output.extend([TokenTree::Group(rebuilt_body)]);
    return output;
}

/// Emits `compile_error!` anchored to `error.span` while preserving the cleaned
/// `impl` block (with `#[allow(dead_code)]`) and a stub `Controller` impl so the
/// compiler reports only the real error without cascade warnings.
fn emit_error_preserving_impl(
    kept_outer_attrs: &[TokenTree],
    impl_keyword: &TokenTree,
    target_type_tokens: &[TokenTree],
    body_group: &Group,
    controller_type: &str,
    error: MacroError,
) -> TokenStream
{
    let mut output = TokenStream::new();

    if let Ok(allow_attr) = "#[allow(dead_code)]".parse::<TokenStream>()
    {
        output.extend(allow_attr);
    }

    let cleaned_body = strip_framework_attributes(body_group.stream());
    output.extend(rebuild_impl_block(
        kept_outer_attrs,
        impl_keyword,
        target_type_tokens,
        cleaned_body,
        body_group.span(),
    ));

    let stub_impl = format!(
        "impl ::router::Controller for {controller_type} {{\n\
         fn register_routes(router: ::router::Router) -> ::router::Router {{ return router; }}\n\
         }}\n"
    );
    if let Ok(stub_stream) = stub_impl.parse::<TokenStream>()
    {
        output.extend(stub_stream);
    }

    output.extend(compile_error::at(&error.message, error.span));
    return output;
}

/// Strips framework-specific attributes from an `impl` body without failing,
/// used on the error fallback path so method bodies stay valid Rust.
fn strip_framework_attributes(body_stream: TokenStream) -> TokenStream
{
    let tokens = collect_tokens(body_stream);
    let mut cleaned = TokenStream::new();
    let mut index = 0;

    while index < tokens.len()
    {
        if index + 1 < tokens.len()
            && is_outer_attribute(&tokens, index)
            && let TokenTree::Group(group) = &tokens[index + 1]
            && is_framework_attribute(group)
        {
            index += 2;
            continue;
        }
        cleaned.extend([tokens[index].clone()]);
        index += 1;
    }

    return cleaned;
}

fn is_framework_attribute(attr_group: &Group) -> bool
{
    let tokens = collect_tokens(attr_group.stream());
    let (attr_name, _args_index) = extract_attribute_name(&tokens);
    let Some(name) = attr_name
    else
    {
        return false;
    };
    return matches!(
        name.as_str(),
        "get" | "post" | "put" | "patch" | "delete" | "route" | "middleware" | "skip_middleware"
    );
}

fn collect_tokens(stream: TokenStream) -> Vec<TokenTree>
{
    let mut tokens = Vec::new();
    for token in stream
    {
        tokens.push(token);
    }
    return tokens;
}

fn tokens_to_string(tokens: &[TokenTree]) -> String
{
    let mut stream = TokenStream::new();
    for token in tokens
    {
        stream.extend([token.clone()]);
    }
    return stream.to_string();
}

fn parse_controller_prefix(attr: TokenStream) -> Result<PrefixSpec, MacroError>
{
    let tokens = collect_tokens(attr);
    if tokens.is_empty()
    {
        return Ok(PrefixSpec::Auto);
    }

    if tokens.len() == 1
        && let TokenTree::Literal(literal) = &tokens[0]
    {
        let explicit = parse_string_literal(&literal.to_string(), literal.span())?;
        return Ok(PrefixSpec::Explicit(explicit));
    }

    let error_span = tokens[0].span();
    return Err(MacroError::at(
        error_span,
        String::from(
            "#[router::controller] expects either no arguments or a single route prefix string, e.g. #[router::controller(\"/users\")]",
        ),
    ));
}

fn parse_impl_outer_attributes(
    tokens: &[TokenTree],
) -> Result<(Vec<TokenTree>, Vec<MiddlewareRef>, usize), MacroError>
{
    let mut kept_tokens = Vec::new();
    let mut controller_middlewares = Vec::new();
    let mut index = 0;

    while index + 1 < tokens.len() && is_outer_attribute(tokens, index)
    {
        let attr_group = match &tokens[index + 1]
        {
            TokenTree::Group(group) => group,
            _ => break,
        };

        if let Some(parsed_middlewares) = try_parse_middleware_attribute(attr_group)?
        {
            for middleware_ref in parsed_middlewares
            {
                controller_middlewares.push(middleware_ref);
            }
        }
        else if try_parse_skip_middleware_attribute(attr_group)?.is_some()
        {
            return Err(MacroError::at(
                attr_group.span(),
                String::from(
                    "#[skip_middleware] can only be placed on controller action methods, not on the `impl` block",
                ),
            ));
        }
        else
        {
            kept_tokens.push(tokens[index].clone());
            kept_tokens.push(tokens[index + 1].clone());
        }

        index += 2;
    }

    if let Some(TokenTree::Ident(ident)) = tokens.get(index)
        && ident.to_string() == "impl"
    {
        return Ok((kept_tokens, controller_middlewares, index));
    }

    let error_span = match tokens.get(index)
    {
        Some(token) => token.span(),
        None => Span::call_site(),
    };
    return Err(MacroError::at(
        error_span,
        String::from(
            "#[router::controller] must be placed on an `impl ControllerType { ... }` block",
        ),
    ));
}

fn extract_controller_target_tokens(after_impl: &[TokenTree]) -> Result<&[TokenTree], MacroError>
{
    if after_impl.is_empty()
    {
        return Err(MacroError::at(
            Span::call_site(),
            String::from("#[router::controller] requires a controller type after `impl`"),
        ));
    }

    if let TokenTree::Punct(punct) = &after_impl[0]
        && punct.as_char() == '<'
    {
        return Err(MacroError::at(
            punct.span(),
            String::from("#[router::controller] does not support generic `impl<...>` blocks"),
        ));
    }

    for token in after_impl
    {
        if let TokenTree::Ident(ident) = token
            && ident.to_string() == "for"
        {
            return Err(MacroError::at(
                ident.span(),
                String::from(
                    "#[router::controller] must be placed on an inherent `impl ControllerType` block, not a trait impl",
                ),
            ));
        }
    }

    return Ok(after_impl);
}

fn validate_controller_name(controller_type: &str, span: Span) -> Result<(), MacroError>
{
    let short_name = match controller_type.rsplit("::").next()
    {
        Some(segment) => segment.trim(),
        None => controller_type.trim(),
    };

    match short_name.strip_suffix("Controller")
    {
        Some(prefix) if !prefix.is_empty() => return Ok(()),
        Some(_) =>
        {
            return Err(MacroError::at(
                span,
                String::from(
                    "#[router::controller] requires a resource name before `Controller` (for example `UsersController`)",
                ),
            ));
        }
        None =>
        {
            return Err(MacroError::at(
                span,
                format!(
                    "#[router::controller] requires the type name to end with `Controller` (for example `{short_name}Controller` instead of `{short_name}`)"
                ),
            ));
        }
    }
}

/// Derives a route prefix from the controller's type name (C# `[controller]` / Rails style):
/// `UsersController` -> `"/users"`, `UserProfilesController` -> `"/user-profiles"`.
fn derive_route_prefix(controller_type: &str) -> String
{
    let short_name = match controller_type.rsplit("::").next()
    {
        Some(segment) => segment.trim(),
        None => controller_type.trim(),
    };

    let base_name = match short_name.strip_suffix("Controller")
    {
        Some(stripped) if !stripped.is_empty() => stripped,
        _ => short_name,
    };

    let mut kebab = String::new();
    let mut is_first = true;
    for character in base_name.chars()
    {
        if character.is_ascii_uppercase()
        {
            if !is_first
            {
                kebab.push('-');
            }
            kebab.push(character.to_ascii_lowercase());
        }
        else if character == '_'
        {
            if !is_first
            {
                kebab.push('-');
            }
        }
        else
        {
            kebab.push(character);
        }
        is_first = false;
    }

    return format!("/{kebab}");
}

fn parse_impl_body(
    body_stream: TokenStream,
    prefix: &str,
    controller_middlewares: &[MiddlewareRef],
) -> Result<(TokenStream, Vec<RegisteredAction>), MacroError>
{
    let tokens = collect_tokens(body_stream);
    let mut cleaned_tokens: Vec<TokenTree> = Vec::new();
    let mut actions: Vec<RegisteredAction> = Vec::new();

    let mut index = 0;
    while index < tokens.len()
    {
        let mut route_attrs: Vec<RouteAttribute> = Vec::new();
        let mut action_middlewares: Vec<MiddlewareRef> = Vec::new();
        let mut skip_all_controller_middlewares = false;
        let mut skipped_middlewares: Vec<MiddlewareRef> = Vec::new();
        let mut first_middleware_attr_span: Option<Span> = None;

        // Collect all outer attributes before the next item in the impl block.
        while index + 1 < tokens.len() && is_outer_attribute(&tokens, index)
        {
            let attr_group = match &tokens[index + 1]
            {
                TokenTree::Group(group) => group,
                _ => break,
            };

            if let Some(parsed_route) = try_parse_route_attribute(attr_group)?
            {
                route_attrs.push(parsed_route);
            }
            else if let Some(parsed_middlewares) = try_parse_middleware_attribute(attr_group)?
            {
                if first_middleware_attr_span.is_none()
                {
                    first_middleware_attr_span = Some(attr_group.span());
                }
                for middleware_ref in parsed_middlewares
                {
                    action_middlewares.push(middleware_ref);
                }
            }
            else if let Some(skip_spec) = try_parse_skip_middleware_attribute(attr_group)?
            {
                if first_middleware_attr_span.is_none()
                {
                    first_middleware_attr_span = Some(attr_group.span());
                }
                match skip_spec
                {
                    SkipMiddlewareSpec::All =>
                    {
                        skip_all_controller_middlewares = true;
                    }
                    SkipMiddlewareSpec::Specific(items) =>
                    {
                        for middleware_ref in items
                        {
                            skipped_middlewares.push(middleware_ref);
                        }
                    }
                }
            }
            else
            {
                cleaned_tokens.push(tokens[index].clone());
                cleaned_tokens.push(tokens[index + 1].clone());
            }
            index += 2;
        }

        let has_middleware_attrs = !action_middlewares.is_empty()
            || skip_all_controller_middlewares
            || !skipped_middlewares.is_empty();

        if index >= tokens.len()
        {
            if let Some(route_attr) = route_attrs.first()
            {
                return Err(MacroError::at(
                    route_attr.span,
                    String::from(
                        "route attribute inside #[router::controller] must be followed by a method",
                    ),
                ));
            }
            if let Some(mw_span) = first_middleware_attr_span
            {
                return Err(MacroError::at(
                    mw_span,
                    String::from(
                        "middleware attribute inside #[router::controller] must be followed by a method",
                    ),
                ));
            }
            break;
        }

        let item_start = index;
        let item_end = find_impl_item_end(&tokens, item_start);
        let item_slice = &tokens[item_start..item_end];

        for token in item_slice
        {
            cleaned_tokens.push(token.clone());
        }

        if !route_attrs.is_empty()
        {
            let parsed_method = parse_method_signature(item_slice)?;
            let effective_middlewares = resolve_action_middlewares(
                controller_middlewares,
                skip_all_controller_middlewares,
                &skipped_middlewares,
                &action_middlewares,
                &parsed_method.name,
            )?;

            for route_attr in route_attrs
            {
                let full_pattern = join_route_path(prefix, &route_attr.raw_path);
                validate_route_params(&full_pattern, &parsed_method)?;
                actions.push(RegisteredAction {
                    method: route_attr.method,
                    full_pattern,
                    middlewares: effective_middlewares.clone(),
                    action: clone_parsed_method(&parsed_method),
                });
            }
        }
        else if let Some((inferred_route, parsed_method)) = try_infer_rails_action(item_slice)?
        {
            let effective_middlewares = resolve_action_middlewares(
                controller_middlewares,
                skip_all_controller_middlewares,
                &skipped_middlewares,
                &action_middlewares,
                &parsed_method.name,
            )?;
            let full_pattern = join_route_path(prefix, &inferred_route.raw_path);
            validate_route_params(&full_pattern, &parsed_method)?;
            actions.push(RegisteredAction {
                method: inferred_route.method,
                full_pattern,
                middlewares: effective_middlewares,
                action: parsed_method,
            });
        }
        else if has_middleware_attrs
        {
            let error_span = first_middleware_attr_span.unwrap_or_else(Span::call_site);
            return Err(MacroError::at(
                error_span,
                String::from(
                    "#[middleware] and #[skip_middleware] can only be placed on controller action methods",
                ),
            ));
        }

        index = item_end;
    }

    let mut cleaned_stream = TokenStream::new();
    for token in cleaned_tokens
    {
        cleaned_stream.extend([token]);
    }
    return Ok((cleaned_stream, actions));
}

fn resolve_action_middlewares(
    controller_middlewares: &[MiddlewareRef],
    skip_all: bool,
    skipped: &[MiddlewareRef],
    action_middlewares: &[MiddlewareRef],
    action_name: &str,
) -> Result<Vec<String>, MacroError>
{
    let mut skipped_slots = vec![false; controller_middlewares.len()];

    if skip_all
    {
        skipped_slots.fill(true);
    }

    for skip_ref in skipped
    {
        let matched_slot =
            find_controller_middleware_slot(controller_middlewares, skip_ref, action_name)?;
        skipped_slots[matched_slot] = true;
    }

    let mut effective = Vec::new();
    for index in 0..controller_middlewares.len()
    {
        if !skipped_slots[index]
        {
            effective.push(controller_middlewares[index].code.clone());
        }
    }
    for action_middleware in action_middlewares
    {
        effective.push(action_middleware.code.clone());
    }

    return Ok(effective);
}

fn find_controller_middleware_slot(
    controller_middlewares: &[MiddlewareRef],
    skip_ref: &MiddlewareRef,
    action_name: &str,
) -> Result<usize, MacroError>
{
    // First try an exact path match (`auth::require_auth` == `auth::require_auth`).
    for index in 0..controller_middlewares.len()
    {
        if controller_middlewares[index].normalized == skip_ref.normalized
        {
            return Ok(index);
        }
    }

    // If the caller passed a bare function name (`require_auth`), match a unique
    // controller middleware with the same trailing identifier (e.g. `auth::require_auth`).
    if !skip_ref.normalized.contains("::")
    {
        let mut found: Option<usize> = None;
        for index in 0..controller_middlewares.len()
        {
            if controller_middlewares[index].short_name == skip_ref.short_name
            {
                if found.is_some()
                {
                    return Err(MacroError::at(
                        skip_ref.span,
                        format!(
                            "ambiguous #[skip_middleware({})] on action `{action_name}`: multiple controller middlewares end with `{}`; specify the full path",
                            skip_ref.normalized, skip_ref.short_name,
                        ),
                    ));
                }
                found = Some(index);
            }
        }
        if let Some(slot) = found
        {
            return Ok(slot);
        }
    }

    return Err(MacroError::at(
        skip_ref.span,
        format!(
            "cannot skip middleware `{}` on action `{action_name}`: it is not declared with #[middleware(...)] on the controller",
            skip_ref.normalized,
        ),
    ));
}

fn try_parse_middleware_attribute(
    attr_group: &Group,
) -> Result<Option<Vec<MiddlewareRef>>, MacroError>
{
    let tokens = collect_tokens(attr_group.stream());
    let (attr_name, args_index) = extract_attribute_name(&tokens);
    let Some(name) = attr_name
    else
    {
        return Ok(None);
    };
    if name != "middleware"
    {
        return Ok(None);
    }

    let arg_tokens = match tokens.get(args_index)
    {
        Some(TokenTree::Group(group))
            if group.delimiter() == Delimiter::Parenthesis && args_index + 1 == tokens.len() =>
        {
            collect_tokens(group.stream())
        }
        _ =>
        {
            return Err(MacroError::at(
                attr_group.span(),
                String::from(
                    "#[middleware(...)] requires one or more middleware function paths, e.g. #[middleware(require_auth)]",
                ),
            ));
        }
    };

    let middlewares = parse_middleware_path_list(&arg_tokens, "middleware", attr_group.span())?;
    if middlewares.is_empty()
    {
        return Err(MacroError::at(
            attr_group.span(),
            String::from(
                "#[middleware(...)] requires at least one middleware function path, e.g. #[middleware(require_auth)]",
            ),
        ));
    }

    return Ok(Some(middlewares));
}

fn try_parse_skip_middleware_attribute(
    attr_group: &Group,
) -> Result<Option<SkipMiddlewareSpec>, MacroError>
{
    let tokens = collect_tokens(attr_group.stream());
    let (attr_name, args_index) = extract_attribute_name(&tokens);
    let Some(name) = attr_name
    else
    {
        return Ok(None);
    };
    if name != "skip_middleware"
    {
        return Ok(None);
    }

    match tokens.get(args_index)
    {
        None => return Ok(Some(SkipMiddlewareSpec::All)),
        Some(TokenTree::Group(group))
            if group.delimiter() == Delimiter::Parenthesis && args_index + 1 == tokens.len() =>
        {
            let arg_tokens = collect_tokens(group.stream());
            let middlewares =
                parse_middleware_path_list(&arg_tokens, "skip_middleware", attr_group.span())?;
            if middlewares.is_empty()
            {
                return Err(MacroError::at(
                    attr_group.span(),
                    String::from(
                        "use bare #[skip_middleware] to skip all controller middlewares, or list specific names like #[skip_middleware(require_auth)]",
                    ),
                ));
            }
            return Ok(Some(SkipMiddlewareSpec::Specific(middlewares)));
        }
        _ =>
        {
            return Err(MacroError::at(
                attr_group.span(),
                String::from(
                    "#[skip_middleware] must be written as #[skip_middleware] or #[skip_middleware(require_auth)]",
                ),
            ));
        }
    }
}

fn parse_middleware_path_list(
    tokens: &[TokenTree],
    attr_name: &str,
    fallback_span: Span,
) -> Result<Vec<MiddlewareRef>, MacroError>
{
    if tokens.is_empty()
    {
        return Ok(Vec::new());
    }

    let raw_entries = split_top_level_commas(tokens);
    let mut parsed = Vec::new();

    for entry in raw_entries
    {
        if entry.is_empty()
        {
            continue;
        }
        parsed.push(parse_single_middleware_path(
            entry,
            attr_name,
            fallback_span,
        )?);
    }

    return Ok(parsed);
}

fn parse_single_middleware_path(
    tokens: &[TokenTree],
    attr_name: &str,
    fallback_span: Span,
) -> Result<MiddlewareRef, MacroError>
{
    let mut index = 0;
    let mut normalized = String::new();
    let mut last_ident = String::new();
    let mut last_span = fallback_span;

    // Optional leading `::`.
    if index + 1 < tokens.len()
        && matches!(&tokens[index], TokenTree::Punct(p) if p.as_char() == ':')
        && matches!(&tokens[index + 1], TokenTree::Punct(p) if p.as_char() == ':')
    {
        normalized.push_str("::");
        index += 2;
    }

    let mut expect_ident = true;
    while index < tokens.len()
    {
        if expect_ident
        {
            let TokenTree::Ident(ident) = &tokens[index]
            else
            {
                return Err(MacroError::at(
                    tokens[index].span(),
                    format!(
                        "#[{attr_name}(...)] expects middleware function paths, e.g. #[{attr_name}(require_auth)]"
                    ),
                ));
            };
            let segment = ident.to_string();
            normalized.push_str(&segment);
            last_ident = segment;
            last_span = ident.span();
            index += 1;
            expect_ident = false;
        }
        else
        {
            let has_sep = index + 1 < tokens.len()
                && matches!(&tokens[index], TokenTree::Punct(p) if p.as_char() == ':')
                && matches!(&tokens[index + 1], TokenTree::Punct(p) if p.as_char() == ':');
            if !has_sep
            {
                return Err(MacroError::at(
                    tokens[index].span(),
                    format!(
                        "#[{attr_name}(...)] expects middleware function paths separated by `,`, e.g. #[{attr_name}(require_auth, log_access)]"
                    ),
                ));
            }
            normalized.push_str("::");
            index += 2;
            expect_ident = true;
        }
    }

    if expect_ident || last_ident.is_empty()
    {
        return Err(MacroError::at(
            last_span,
            format!("#[{attr_name}(...)] contains an incomplete middleware path"),
        ));
    }

    return Ok(MiddlewareRef {
        code: tokens_to_string(tokens),
        normalized,
        short_name: last_ident,
        span: last_span,
    });
}

/// Applies Rails REST conventions for unattributed methods (`index`, `show`,
/// `create`, `update`, `destroy`) while leaving helper methods untouched.
fn try_infer_rails_action(
    item_slice: &[TokenTree],
) -> Result<Option<(RouteAttribute, ParsedMethod)>, MacroError>
{
    let Some((method_name, method_span)) = peek_fn_name(item_slice)
    else
    {
        return Ok(None);
    };

    let (http_method, raw_path, requires_id) = match method_name.as_str()
    {
        "index" => ("GET", "", false),
        "show" => ("GET", "{id}", true),
        "create" => ("POST", "", false),
        "update" => ("PUT", "{id}", true),
        "destroy" => ("DELETE", "{id}", true),
        _ => return Ok(None),
    };

    let parsed_method = parse_method_signature(item_slice)?;
    if requires_id && !method_has_path_param(&parsed_method, "id")
    {
        return Ok(None);
    }

    let route_attr = RouteAttribute {
        method: Some(String::from(http_method)),
        raw_path: String::from(raw_path),
        span: method_span,
    };
    return Ok(Some((route_attr, parsed_method)));
}

fn method_has_path_param(method: &ParsedMethod, target_name: &str) -> bool
{
    for param in &method.params
    {
        match param
        {
            ParamKind::PathStr { name, .. } | ParamKind::PathParsed { name, .. }
                if name == target_name =>
            {
                return true;
            }
            _ =>
            {}
        }
    }
    return false;
}

fn clone_parsed_method(method: &ParsedMethod) -> ParsedMethod
{
    let mut cloned_params = Vec::new();
    for param in &method.params
    {
        match param
        {
            ParamKind::Services => cloned_params.push(ParamKind::Services),
            ParamKind::ServiceRef { name, type_text } =>
            {
                cloned_params.push(ParamKind::ServiceRef {
                    name: name.clone(),
                    type_text: type_text.clone(),
                });
            }
            ParamKind::PathStr { name, span } => cloned_params.push(ParamKind::PathStr {
                name: name.clone(),
                span: *span,
            }),
            ParamKind::PathParsed {
                name,
                type_text,
                span,
            } =>
            {
                cloned_params.push(ParamKind::PathParsed {
                    name: name.clone(),
                    type_text: type_text.clone(),
                    span: *span,
                });
            }
        }
    }
    return ParsedMethod {
        name: method.name.clone(),
        has_self: method.has_self,
        params: cloned_params,
    };
}

fn is_outer_attribute(tokens: &[TokenTree], index: usize) -> bool
{
    let is_hash = match tokens.get(index)
    {
        Some(TokenTree::Punct(punct)) => punct.as_char() == '#',
        _ => false,
    };
    let is_bracket = match tokens.get(index + 1)
    {
        Some(TokenTree::Group(group)) => group.delimiter() == Delimiter::Bracket,
        _ => false,
    };
    return is_hash && is_bracket;
}

fn find_impl_item_end(tokens: &[TokenTree], start: usize) -> usize
{
    let mut index = start;
    while index < tokens.len()
    {
        match &tokens[index]
        {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace =>
            {
                return index + 1;
            }
            TokenTree::Punct(punct) if punct.as_char() == ';' =>
            {
                return index + 1;
            }
            _ =>
            {
                index += 1;
            }
        }
    }
    return tokens.len();
}

fn try_parse_route_attribute(attr_group: &Group) -> Result<Option<RouteAttribute>, MacroError>
{
    let tokens = collect_tokens(attr_group.stream());
    if tokens.is_empty()
    {
        return Ok(None);
    }

    // Support both `#[get(...)]` and `#[router::get(...)]`.
    let (attr_name, args_index) = extract_attribute_name(&tokens);
    let Some(name) = attr_name
    else
    {
        return Ok(None);
    };

    let fixed_method = match name.as_str()
    {
        "get" => Some("GET"),
        "post" => Some("POST"),
        "put" => Some("PUT"),
        "patch" => Some("PATCH"),
        "delete" => Some("DELETE"),
        "route" => None,
        _ => return Ok(None),
    };

    let arg_tokens = match tokens.get(args_index)
    {
        None => Vec::new(),
        Some(TokenTree::Group(group))
            if group.delimiter() == Delimiter::Parenthesis && args_index + 1 == tokens.len() =>
        {
            collect_tokens(group.stream())
        }
        _ =>
        {
            return Err(MacroError::at(
                attr_group.span(),
                format!("#[{name}] must be written as #[{name}] or #[{name}(\"path\")]"),
            ));
        }
    };

    if name == "route"
    {
        let parsed = parse_generic_route_args(&arg_tokens, attr_group.span())?;
        return Ok(Some(parsed));
    }

    let raw_path = if arg_tokens.is_empty()
    {
        String::new()
    }
    else if arg_tokens.len() == 1
    {
        match &arg_tokens[0]
        {
            TokenTree::Literal(literal) =>
            {
                parse_string_literal(&literal.to_string(), literal.span())?
            }
            other =>
            {
                return Err(MacroError::at(
                    other.span(),
                    format!(
                        "#[{name}(...)] expects a string literal path, e.g. #[{name}(\"{{id}}\")]"
                    ),
                ));
            }
        }
    }
    else
    {
        return Err(MacroError::at(
            attr_group.span(),
            format!("#[{name}(...)] expects at most one string literal path"),
        ));
    };

    let method = match fixed_method
    {
        Some(verb) => Some(String::from(verb)),
        None => None,
    };

    return Ok(Some(RouteAttribute {
        method,
        raw_path,
        span: attr_group.span(),
    }));
}

fn extract_attribute_name(tokens: &[TokenTree]) -> (Option<String>, usize)
{
    // Match `ident` or `router :: ident`.
    if let Some(TokenTree::Ident(first)) = tokens.first()
    {
        let first_text = first.to_string();
        if first_text == "router" && tokens.len() >= 4
        {
            let is_colon_1 = matches!(&tokens[1], TokenTree::Punct(p) if p.as_char() == ':');
            let is_colon_2 = matches!(&tokens[2], TokenTree::Punct(p) if p.as_char() == ':');
            if is_colon_1
                && is_colon_2
                && let Some(TokenTree::Ident(second)) = tokens.get(3)
            {
                return (Some(second.to_string()), 4);
            }
        }
        return (Some(first_text), 1);
    }
    return (None, 0);
}

fn parse_generic_route_args(
    arg_tokens: &[TokenTree],
    attr_span: Span,
) -> Result<RouteAttribute, MacroError>
{
    // #[route("/path")] -> any HTTP method.
    if arg_tokens.len() == 1
        && let TokenTree::Literal(literal) = &arg_tokens[0]
    {
        let raw_path = parse_string_literal(&literal.to_string(), literal.span())?;
        return Ok(RouteAttribute {
            method: None,
            raw_path,
            span: attr_span,
        });
    }

    // #[route("GET", "/path")] -> explicit HTTP method and path.
    if arg_tokens.len() == 3
    {
        let is_comma = matches!(&arg_tokens[1], TokenTree::Punct(p) if p.as_char() == ',');
        if is_comma
            && let (TokenTree::Literal(method_lit), TokenTree::Literal(path_lit)) =
                (&arg_tokens[0], &arg_tokens[2])
        {
            let method = parse_string_literal(&method_lit.to_string(), method_lit.span())?;
            let raw_path = parse_string_literal(&path_lit.to_string(), path_lit.span())?;
            return Ok(RouteAttribute {
                method: Some(method),
                raw_path,
                span: attr_span,
            });
        }
    }

    return Err(MacroError::at(
        attr_span,
        String::from(
            "#[route(...)] expects either #[route(\"/path\")] or #[route(\"GET\", \"/path\")]",
        ),
    ));
}

fn skip_fn_prefix(item_tokens: &[TokenTree]) -> usize
{
    let mut index = 0;

    // Skip optional visibility (`pub`, `pub(crate)`, ...).
    if let Some(TokenTree::Ident(ident)) = item_tokens.get(index)
        && ident.to_string() == "pub"
    {
        index += 1;
        if let Some(TokenTree::Group(group)) = item_tokens.get(index)
            && group.delimiter() == Delimiter::Parenthesis
        {
            index += 1;
        }
    }

    // Skip optional qualifiers (`const`, `unsafe`).
    while let Some(TokenTree::Ident(ident)) = item_tokens.get(index)
    {
        let word = ident.to_string();
        if word == "const" || word == "unsafe"
        {
            index += 1;
            continue;
        }
        break;
    }

    return index;
}

fn peek_fn_name(item_tokens: &[TokenTree]) -> Option<(String, Span)>
{
    let index = skip_fn_prefix(item_tokens);
    let is_fn = match item_tokens.get(index)
    {
        Some(TokenTree::Ident(ident)) => ident.to_string() == "fn",
        _ => false,
    };
    if !is_fn
    {
        return None;
    }
    if let Some(TokenTree::Ident(name)) = item_tokens.get(index + 1)
    {
        return Some((name.to_string(), name.span()));
    }
    return None;
}

fn parse_method_signature(item_tokens: &[TokenTree]) -> Result<ParsedMethod, MacroError>
{
    let mut index = skip_fn_prefix(item_tokens);

    let is_fn = match item_tokens.get(index)
    {
        Some(TokenTree::Ident(ident)) => ident.to_string() == "fn",
        _ => false,
    };
    if !is_fn
    {
        let error_span = match item_tokens.get(index)
        {
            Some(token) => token.span(),
            None => Span::call_site(),
        };
        return Err(MacroError::at(
            error_span,
            String::from(
                "route attributes can only be placed on `fn` methods inside #[router::controller]",
            ),
        ));
    }
    index += 1;

    let (method_name, method_span) = match item_tokens.get(index)
    {
        Some(TokenTree::Ident(ident)) => (ident.to_string(), ident.span()),
        other =>
        {
            let error_span = match other
            {
                Some(token) => token.span(),
                None => Span::call_site(),
            };
            return Err(MacroError::at(
                error_span,
                String::from("expected method name after `fn`"),
            ));
        }
    };
    index += 1;

    let params_group = match item_tokens.get(index)
    {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => group,
        other =>
        {
            let error_span = match other
            {
                Some(token) => token.span(),
                None => method_span,
            };
            return Err(MacroError::at(
                error_span,
                format!(
                    "controller action `{method_name}` cannot be generic and must have a parameter list"
                ),
            ));
        }
    };

    let (has_self, params) = parse_parameters(params_group.stream(), &method_name)?;
    return Ok(ParsedMethod {
        name: method_name,
        has_self,
        params,
    });
}

fn parse_parameters(
    stream: TokenStream,
    method_name: &str,
) -> Result<(bool, Vec<ParamKind>), MacroError>
{
    let tokens = collect_tokens(stream);
    if tokens.is_empty()
    {
        return Ok((false, Vec::new()));
    }

    let raw_params = split_top_level_commas(&tokens);
    let mut has_self = false;
    let mut params = Vec::new();

    let mut param_index: usize = 0;
    for param_tokens in raw_params
    {
        let current_index = param_index;
        param_index += 1;

        if param_tokens.is_empty()
        {
            continue;
        }

        let param_span = param_tokens[0].span();

        if current_index == 0 && is_receiver(param_tokens)
        {
            if is_shared_self_receiver(param_tokens)
            {
                has_self = true;
                continue;
            }
            return Err(MacroError::at(
                param_span,
                format!(
                    "controller action `{method_name}` must take `&self` (not `self` or `&mut self`)"
                ),
            ));
        }

        let Some(colon_index) = find_colon(param_tokens)
        else
        {
            return Err(MacroError::at(
                param_span,
                format!(
                    "parameter in controller action `{method_name}` must have the form `name: Type`"
                ),
            ));
        };

        let name_tokens = &param_tokens[..colon_index];
        let type_tokens = &param_tokens[colon_index + 1..];
        let (param_name, name_span) = extract_param_name(name_tokens, method_name, param_span)?;

        if type_tokens.is_empty()
        {
            return Err(MacroError::at(
                name_span,
                format!("missing type for parameter `{param_name}` in `{method_name}`"),
            ));
        }

        if is_mut_ref_type(type_tokens)
        {
            return Err(MacroError::at(
                type_tokens[0].span(),
                format!(
                    "injected service parameter `{param_name}` in `{method_name}` must be a shared reference `&Type`, not `&mut Type`"
                ),
            ));
        }
        else if is_services_ref_type(type_tokens)
        {
            params.push(ParamKind::Services);
        }
        else if is_str_ref_type(type_tokens)
        {
            params.push(ParamKind::PathStr {
                name: param_name,
                span: name_span,
            });
        }
        else if let Some(inner_service_type) = extract_shared_ref_inner_type(type_tokens)
        {
            params.push(ParamKind::ServiceRef {
                name: param_name,
                type_text: inner_service_type,
            });
        }
        else
        {
            params.push(ParamKind::PathParsed {
                name: param_name,
                type_text: tokens_to_string(type_tokens),
                span: name_span,
            });
        }
    }

    return Ok((has_self, params));
}

fn split_top_level_commas(tokens: &[TokenTree]) -> Vec<&[TokenTree]>
{
    let mut parts = Vec::new();
    let mut start = 0;
    let mut angle_depth: usize = 0;

    for index in 0..tokens.len()
    {
        if let TokenTree::Punct(punct) = &tokens[index]
        {
            match punct.as_char()
            {
                '<' => angle_depth += 1,
                '>' => angle_depth = angle_depth.saturating_sub(1),
                ',' if angle_depth == 0 =>
                {
                    parts.push(&tokens[start..index]);
                    start = index + 1;
                }
                _ =>
                {}
            }
        }
    }
    if start < tokens.len()
    {
        parts.push(&tokens[start..]);
    }
    return parts;
}

fn is_receiver(tokens: &[TokenTree]) -> bool
{
    if let Some(TokenTree::Ident(ident)) = tokens.last()
        && ident.to_string() == "self"
    {
        return true;
    }
    return false;
}

fn is_shared_self_receiver(tokens: &[TokenTree]) -> bool
{
    if tokens.len() == 2
    {
        let is_amp = matches!(&tokens[0], TokenTree::Punct(p) if p.as_char() == '&');
        let is_self = matches!(&tokens[1], TokenTree::Ident(id) if id.to_string() == "self");
        return is_amp && is_self;
    }
    return false;
}

fn find_colon(tokens: &[TokenTree]) -> Option<usize>
{
    for index in 0..tokens.len()
    {
        if let TokenTree::Punct(punct) = &tokens[index]
            && punct.as_char() == ':'
        {
            return Some(index);
        }
    }
    return None;
}

fn extract_param_name(
    tokens: &[TokenTree],
    method_name: &str,
    fallback_span: Span,
) -> Result<(String, Span), MacroError>
{
    // Support `id` and `mut id`.
    let name_token = match tokens
    {
        [TokenTree::Ident(name)] => name,
        [TokenTree::Ident(mut_kw), TokenTree::Ident(name)] if mut_kw.to_string() == "mut" => name,
        _ =>
        {
            return Err(MacroError::at(
                fallback_span,
                format!(
                    "unsupported parameter pattern in controller action `{method_name}`; use `name: Type`"
                ),
            ));
        }
    };
    return Ok((name_token.to_string(), name_token.span()));
}

fn strip_reference_prefix(tokens: &[TokenTree]) -> Option<&[TokenTree]>
{
    let starts_with_amp = matches!(tokens.first(), Some(TokenTree::Punct(p)) if p.as_char() == '&');
    if !starts_with_amp
    {
        return None;
    }

    let mut offset = 1;
    // Skip an optional explicit lifetime like `&'req Type`.
    if offset + 1 < tokens.len()
        && matches!(&tokens[offset], TokenTree::Punct(p) if p.as_char() == '\'')
        && matches!(&tokens[offset + 1], TokenTree::Ident(_))
    {
        offset += 2;
    }

    if offset >= tokens.len()
    {
        return None;
    }
    return Some(&tokens[offset..]);
}

fn is_mut_ref_type(tokens: &[TokenTree]) -> bool
{
    let Some(inner) = strip_reference_prefix(tokens)
    else
    {
        return false;
    };
    return matches!(inner.first(), Some(TokenTree::Ident(id)) if id.to_string() == "mut");
}

fn is_services_ref_type(tokens: &[TokenTree]) -> bool
{
    let Some(inner) = strip_reference_prefix(tokens)
    else
    {
        return false;
    };
    return matches!(inner.last(), Some(TokenTree::Ident(id)) if id.to_string() == "Services");
}

fn is_str_ref_type(tokens: &[TokenTree]) -> bool
{
    let Some(inner) = strip_reference_prefix(tokens)
    else
    {
        return false;
    };
    return inner.len() == 1
        && matches!(&inner[0], TokenTree::Ident(id) if id.to_string() == "str");
}

fn extract_shared_ref_inner_type(tokens: &[TokenTree]) -> Option<String>
{
    let inner = strip_reference_prefix(tokens)?;
    return Some(tokens_to_string(inner));
}

fn join_route_path(prefix: &str, raw_path: &str) -> String
{
    // A leading `/` is an absolute route from the root, ignoring the controller prefix.
    if raw_path.starts_with('/')
    {
        return String::from(raw_path);
    }

    let clean_prefix = prefix.trim_end_matches('/');

    if clean_prefix.is_empty()
    {
        if raw_path.is_empty()
        {
            return String::from("/");
        }
        return format!("/{raw_path}");
    }

    let normalized_prefix = if clean_prefix.starts_with('/')
    {
        String::from(clean_prefix)
    }
    else
    {
        format!("/{clean_prefix}")
    };

    if raw_path.is_empty()
    {
        return normalized_prefix;
    }

    return format!("{normalized_prefix}/{raw_path}");
}

fn extract_placeholders(pattern: &str) -> Vec<String>
{
    let mut placeholders = Vec::new();
    for segment in pattern.split('/')
    {
        if segment.starts_with('{') && segment.ends_with('}') && segment.len() > 2
        {
            placeholders.push(String::from(&segment[1..segment.len() - 1]));
        }
    }
    return placeholders;
}

fn find_placeholder_index(placeholders: &[String], name: &str) -> Option<usize>
{
    for index in 0..placeholders.len()
    {
        if placeholders[index] == name
        {
            return Some(index);
        }
    }
    return None;
}

fn validate_route_params(full_pattern: &str, method: &ParsedMethod) -> Result<(), MacroError>
{
    let placeholders = extract_placeholders(full_pattern);
    for param in &method.params
    {
        let (param_name, param_span) = match param
        {
            ParamKind::Services | ParamKind::ServiceRef { .. } => continue,
            ParamKind::PathStr { name, span } => (name.as_str(), *span),
            ParamKind::PathParsed { name, span, .. } => (name.as_str(), *span),
        };

        if find_placeholder_index(&placeholders, param_name).is_none()
        {
            return Err(MacroError::at(
                param_span,
                format!(
                    "parameter `{param_name}` on controller action `{}` does not match any `{{{param_name}}}` segment in route `{full_pattern}`",
                    method.name,
                ),
            ));
        }
    }
    return Ok(());
}

fn generate_controller_impl(
    controller_type: &str,
    actions: &[RegisteredAction],
) -> Result<TokenStream, MacroError>
{
    let mut wrappers = String::new();
    let mut registrations = String::new();

    let mut index: usize = 0;
    for registered in actions
    {
        let action = &registered.action;
        let wrapper_name = format!("__route_{index}_{}", action.name);
        index += 1;
        let placeholders = extract_placeholders(&registered.full_pattern);

        let mut uses_params = false;
        let mut uses_services = action.has_self;
        for param in &action.params
        {
            match param
            {
                ParamKind::Services | ParamKind::ServiceRef { .. } => uses_services = true,
                ParamKind::PathStr { .. } | ParamKind::PathParsed { .. } => uses_params = true,
            }
        }

        let services_arg = if uses_services
        {
            "services"
        }
        else
        {
            "_services"
        };
        let params_arg = if uses_params { "params" } else { "_params" };

        let mut body = String::new();
        if action.has_self
        {
            let missing_message = format!("{controller_type} is not registered");
            body.push_str(&format!(
                "let Some(controller) = services.get::<{controller_type}>() else {{ \
                 return ::router::Response::internal_error({missing_message:?}); }};\n"
            ));
        }

        let mut call_args = Vec::new();
        for param in &action.params
        {
            match param
            {
                ParamKind::Services =>
                {
                    call_args.push(String::from("services"));
                }
                ParamKind::ServiceRef { name, type_text } =>
                {
                    let missing_message = format!("{type_text} is not registered");
                    body.push_str(&format!(
                        "let Some({name}) = services.get::<{type_text}>() else {{ \
                         return ::router::Response::internal_error({missing_message:?}); }};\n"
                    ));
                    call_args.push(name.clone());
                }
                ParamKind::PathStr { name, span } =>
                {
                    let Some(slot) = find_placeholder_index(&placeholders, name)
                    else
                    {
                        return Err(MacroError::at(
                            *span,
                            format!("missing route parameter `{name}`"),
                        ));
                    };
                    call_args.push(format!("params[{slot}]"));
                }
                ParamKind::PathParsed {
                    name,
                    type_text,
                    span,
                } =>
                {
                    let Some(slot) = find_placeholder_index(&placeholders, name)
                    else
                    {
                        return Err(MacroError::at(
                            *span,
                            format!("missing route parameter `{name}`"),
                        ));
                    };
                    let invalid_message = format!("invalid parameter '{name}'");
                    body.push_str(&format!(
                        "let Ok({name}) = params[{slot}].parse::<{type_text}>() else {{ \
                         return ::router::Response::bad_request({invalid_message:?}); }};\n"
                    ));
                    call_args.push(name.clone());
                }
            }
        }

        let joined_args = call_args.join(", ");
        let invocation = if action.has_self
        {
            format!("controller.{}({joined_args})", action.name)
        }
        else
        {
            format!("{controller_type}::{}({joined_args})", action.name)
        };

        wrappers.push_str(&format!(
            "fn {wrapper_name}({services_arg}: &::router::Services, {params_arg}: &[&str]) -> ::router::Response {{\n\
             {body}\
             return ::router::IntoResponse::into_response({invocation});\n\
             }}\n"
        ));

        if registered.middlewares.is_empty()
        {
            match &registered.method
            {
                Some(method) =>
                {
                    registrations.push_str(&format!(
                        ".route_method({method:?}, {:?}, {wrapper_name})",
                        registered.full_pattern,
                    ));
                }
                None =>
                {
                    registrations.push_str(&format!(
                        ".route({:?}, {wrapper_name})",
                        registered.full_pattern,
                    ));
                }
            }
        }
        else
        {
            let mw_list = registered.middlewares.join(", ");
            match &registered.method
            {
                Some(method) =>
                {
                    registrations.push_str(&format!(
                        ".route_method_with_middlewares({method:?}, {:?}, &[{mw_list}], {wrapper_name})",
                        registered.full_pattern,
                    ));
                }
                None =>
                {
                    registrations.push_str(&format!(
                        ".route_with_middlewares({:?}, &[{mw_list}], {wrapper_name})",
                        registered.full_pattern,
                    ));
                }
            }
        }
    }

    let source = format!(
        "impl ::router::Controller for {controller_type} {{\n\
         fn register_routes(router: ::router::Router) -> ::router::Router {{\n\
         {wrappers}\
         return router{registrations};\n\
         }}\n\
         }}\n"
    );

    match source.parse::<TokenStream>()
    {
        Ok(stream) => return Ok(stream),
        Err(_) =>
        {
            return Err(MacroError::at(
                Span::call_site(),
                String::from("failed to generate controller route registration"),
            ));
        }
    }
}

fn parse_string_literal(raw: &str, span: Span) -> Result<String, MacroError>
{
    if !raw.starts_with('"') || !raw.ends_with('"') || raw.len() < 2
    {
        return Err(MacroError::at(
            span,
            format!("expected a string literal, found `{raw}`"),
        ));
    }

    let inner = &raw[1..raw.len() - 1];
    let mut output = String::new();
    let mut chars = inner.chars();

    while let Some(character) = chars.next()
    {
        if character != '\\'
        {
            output.push(character);
            continue;
        }
        match chars.next()
        {
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some('n') => output.push('\n'),
            Some('r') => output.push('\r'),
            Some('t') => output.push('\t'),
            Some(other) =>
            {
                output.push('\\');
                output.push(other);
            }
            None =>
            {
                return Err(MacroError::at(
                    span,
                    format!("unterminated escape in string literal `{raw}`"),
                ));
            }
        }
    }

    return Ok(output);
}
