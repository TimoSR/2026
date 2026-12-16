// Example 5: Low-level manual routing without controller macros, using
// `.route(...)`, `.route_method(...)`, `.route_method_with_middlewares(...)`,
// `.add_service(...)`, and `.layer(...)`.
//
// Run with:
//     cargo run -p router --example 05_manual_routing

use router;

struct AppName
{
    value: String,
}

fn get_info(services: &router::Services, _params: &[&str]) -> router::Response
{
    let Some(app_name) = services.get::<AppName>() else
    {
        return router::internal_error("AppName is not registered");
    };
    return router::ok(format!("service: {}", app_name.value));
}

fn echo_word(_services: &router::Services, params: &[&str]) -> router::Response
{
    return router::ok(format!("echo: {}", params[0]));
}

fn uppercase_middleware(request: &router::Request, next: router::Next) -> router::Response
{
    let response = next(request);
    return router::Response::new(response.status, response.body.to_uppercase());
}

fn send(server: &router::Router, request: router::Request)
{
    let response = server.handle(&request);
    println!("{} {} -> {} | {}", request.method, request.path, response.status, response.body);
}

fn main()
{
    let server = router::Router::new()
        .add_service(AppName {
            value: String::from("manual-router"),
        })
        .route("/info", get_info)
        .route_method("GET", "/echo/{word}", echo_word)
        .route_method_with_middlewares(
            "GET",
            "/shout/{word}",
            &[uppercase_middleware],
            echo_word,
        )
        .add_error_handling();

    send(&server, router::Request::get("/"));
    send(&server, router::Request::get("/info"));
    send(&server, router::Request::get("/echo/hello"));
    send(&server, router::Request::get("/shout/hello"));
}
