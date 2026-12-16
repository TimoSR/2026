use crate::{Next, Request, Response, Router, Services};

struct GreetingPrefix
{
    text: String,
}

fn greet(services: &Services, params: &[&str]) -> Response
{
    let Some(prefix) = services.get::<GreetingPrefix>()
    else
    {
        return Response::internal_error("missing prefix");
    };
    return Response::ok(format!("{} {}", prefix.text, params[0]));
}

fn wrap_outer(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[outer:{}]", response.body));
}

fn wrap_inner(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[inner:{}]", response.body));
}

#[test]
fn dispatches_matching_route_with_captured_params_and_services()
{
    let app = Router::new()
        .add_service(GreetingPrefix {
            text: String::from("hello"),
        })
        .route("/greet/{name}", greet);

    let response = app.handle(&Request::new("/greet/alice"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "hello alice");
}

#[test]
fn returns_overview_on_root_when_not_explicitly_registered()
{
    let app = Router::new().route("/greet/{name}", greet);

    let response = app.handle(&Request::new("/"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "API overview\n\n/greet/{name}\n");
}

#[test]
fn returns_not_found_for_unmatched_path()
{
    let app = Router::new().route("/greet/{name}", greet);

    let response = app.handle(&Request::new("/missing"));
    assert_eq!(response.status, 404);
    assert_eq!(response.body, "not found");
}

#[test]
fn runs_last_added_middleware_as_outermost_layer()
{
    let app = Router::new()
        .add_service(GreetingPrefix {
            text: String::from("hi"),
        })
        .route("/greet/{name}", greet)
        .layer(wrap_inner)
        .layer(wrap_outer);

    let response = app.handle(&Request::new("/greet/bob"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "[outer:[inner:hi bob]]");
}

#[test]
fn static_route_beats_parameter_route_regardless_of_registration_order()
{
    fn param_handler(_services: &Services, params: &[&str]) -> Response
    {
        return Response::ok(format!("param:{}", params[0]));
    }

    fn static_handler(_services: &Services, _params: &[&str]) -> Response
    {
        return Response::ok("static:active");
    }

    let app = Router::new()
        .route("/users/{id}", param_handler)
        .route("/users/active", static_handler);

    let active_response = app.handle(&Request::get("/users/active"));
    assert_eq!(active_response.status, 200);
    assert_eq!(active_response.body, "static:active");

    let param_response = app.handle(&Request::get("/users/42"));
    assert_eq!(param_response.status, 200);
    assert_eq!(param_response.body, "param:42");
}

#[test]
fn default_router_enables_health_check_and_error_handling()
{
    fn panicking(_services: &Services, _params: &[&str]) -> Response
    {
        panic!("boom");
    }

    let server = Router::default().route_method("GET", "/boom", panicking);

    let health = server.handle(&Request::get("/health"));
    assert_eq!(health.status, 200);
    assert_eq!(health.body, "ok");

    let boom = server.handle(&Request::get("/boom"));
    assert_eq!(boom.status, 500);
    assert_eq!(boom.body, "internal error");
}

#[test]
fn custom_health_route_overrides_default_health_check()
{
    fn custom_health(_services: &Services, _params: &[&str]) -> Response
    {
        return Response::ok("db: ok");
    }

    let server = Router::default()
        .route_method("GET", "/health", custom_health)
        .add_error_handling();

    let health = server.handle(&Request::get("/health"));
    assert_eq!(health.status, 200);
    assert_eq!(health.body, "db: ok");

    let overview = server.handle(&Request::get("/"));
    assert_eq!(overview.body, "API overview\n\nGET /health\n");
}

#[test]
fn request_pattern_matching_matrix()
{
    struct MatchCase
    {
        scenario: &'static str,
        path: &'static str,
        pattern: &'static str,
        expected: Option<Vec<&'static str>>,
    }

    let matrix = [
        MatchCase {
            scenario: "exact static match",
            path: "/users",
            pattern: "/users",
            expected: Some(vec![]),
        },
        MatchCase {
            scenario: "single parameter capture",
            path: "/users/7",
            pattern: "/users/{id}",
            expected: Some(vec!["7"]),
        },
        MatchCase {
            scenario: "different segment count fails",
            path: "/users/7/profile",
            pattern: "/users/{id}",
            expected: None,
        },
        MatchCase {
            scenario: "mismatched static segment fails",
            path: "/posts/7",
            pattern: "/users/{id}",
            expected: None,
        },
    ];

    for case in matrix
    {
        let request = Request::new(case.path);
        assert_eq!(
            request.match_pattern(case.pattern),
            case.expected,
            "{}",
            case.scenario
        );
    }
}
