// Example 4: Global, controller-level, and action-level middlewares, opting out
// with `#[skip_middleware(name)]` and bare `#[skip_middleware]`, and request headers.
//
// Run with:
//     cargo run -p router --example 04_middlewares

use router;

mod auth
{
    use router;

    pub fn require_auth(request: &router::Request, next: router::Next) -> router::Response
    {
        let Some(token) = request.header("Authorization")
        else
        {
            return router::unauthorized("missing Authorization header");
        };
        if token != "Bearer secret"
        {
            return router::unauthorized("invalid token");
        }
        return next(request);
    }
}

fn tag_global(request: &router::Request, next: router::Next) -> router::Response
{
    let response = next(request);
    return router::Response::new(response.status, format!("[global:{}]", response.body));
}

fn trace_controller(request: &router::Request, next: router::Next) -> router::Response
{
    let response = next(request);
    return router::Response::new(response.status, format!("[ctrl:{}]", response.body));
}

fn audit_action(request: &router::Request, next: router::Next) -> router::Response
{
    let response = next(request);
    return router::Response::new(response.status, format!("[audit:{}]", response.body));
}

// Controller-level middlewares run on every action in declaration order
// (`auth::require_auth` -> `trace_controller`), unless skipped on a specific action.
struct AccountsController;

#[router::controller]
#[middleware(auth::require_auth)]
#[middleware(trace_controller)]
impl AccountsController
{
    // Inherits both controller middlewares.
    #[get]
    fn list() -> &'static str
    {
        return "account-list";
    }

    // Inherits controller middlewares and appends `audit_action`.
    #[get("{id}")]
    #[middleware(audit_action)]
    fn get(id: usize) -> String
    {
        return format!("account #{id}");
    }

    // Removes `auth::require_auth` by short name; `trace_controller` and `audit_action` still run.
    #[get("summary")]
    #[skip_middleware(require_auth)]
    #[middleware(audit_action)]
    fn public_summary() -> &'static str
    {
        return "public-summary";
    }

    // Bare `#[skip_middleware]` skips all controller-level middlewares; global layers still run.
    #[get("/health")]
    #[skip_middleware]
    fn health() -> &'static str
    {
        return "ok";
    }
}

// Action-only middlewares without any controller-level middleware.
struct ReportsController;

#[router::controller]
impl ReportsController
{
    #[get("public")]
    fn public_report() -> &'static str
    {
        return "public-report";
    }

    #[get("admin")]
    #[middleware(auth::require_auth, audit_action)]
    fn admin_report() -> &'static str
    {
        return "admin-report";
    }
}

fn send(server: &router::Router, request: router::Request)
{
    let response = server.handle(&request);
    println!(
        "{} {} -> {} | {}",
        request.method, request.path, response.status, response.body
    );
}

fn main()
{
    let server = router::Router::new()
        .add_controller::<AccountsController>()
        .add_controller::<ReportsController>()
        .layer(tag_global)
        .add_error_handling();

    println!("=== Controller-level middlewares + opt-out ===");
    send(&server, router::Request::get("/accounts"));
    send(
        &server,
        router::Request::get("/accounts").with_header("Authorization", "Bearer secret"),
    );
    send(
        &server,
        router::Request::get("/accounts/5").with_header("Authorization", "Bearer secret"),
    );
    send(&server, router::Request::get("/accounts/summary"));
    send(&server, router::Request::get("/health"));

    println!("\n=== Action-only middlewares ===");
    send(&server, router::Request::get("/reports/public"));
    send(&server, router::Request::get("/reports/admin"));
    send(
        &server,
        router::Request::get("/reports/admin").with_header("Authorization", "Bearer secret"),
    );
}
