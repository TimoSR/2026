// Example 1: Controllers, route prefixes, relative vs. absolute paths,
// HTTP verb attributes, Rails REST conventions, typed path params, and API overview.
//
// Run with:
//     cargo run -p router --example 01_controllers_and_routing

use router;

// Auto-derived prefix: `UsersController` -> "/users".
struct UsersController;

#[router::controller]
impl UsersController
{
    #[get]
    fn list() -> &'static str
    {
        return "alice, bob";
    }

    // No leading `/` -> relative to "/users" ("/users/{id}").
    #[get("{id}")]
    fn get(id: usize) -> String
    {
        return format!("user #{id}");
    }

    #[get("active")]
    fn active() -> &'static str
    {
        return "alice";
    }

    // Leading `/` -> absolute route from root ("/health"), ignoring "/users".
    #[get("/health")]
    fn health() -> &'static str
    {
        return "ok";
    }
}

// Multi-word PascalCase auto-prefix: `UserProfilesController` -> "/user-profiles".
struct UserProfilesController;

#[router::controller]
impl UserProfilesController
{
    #[get("{username}")]
    fn profile(username: &str) -> String
    {
        return format!("profile for {username}");
    }
}

// Explicit route prefix + Rails-style REST conventions (no attributes needed for
// `index`, `show`, `create`, `update`, `destroy`) + explicit verb attributes.
struct ItemsController;

#[router::controller("/api/v1/items")]
impl ItemsController
{
    // GET /api/v1/items
    fn index() -> &'static str
    {
        return "book, pen";
    }

    // GET /api/v1/items/{id}
    fn show(id: usize) -> String
    {
        return ItemsController::format_item(id);
    }

    // POST /api/v1/items
    fn create() -> &'static str
    {
        return "created item";
    }

    // PUT /api/v1/items/{id}
    fn update(id: usize) -> String
    {
        return format!("updated item #{id}");
    }

    // DELETE /api/v1/items/{id}
    fn destroy(id: usize) -> String
    {
        return format!("deleted item #{id}");
    }

    // Explicit PATCH verb.
    #[patch("{id}")]
    fn rename(id: usize) -> String
    {
        return format!("patched item #{id}");
    }

    // Method-agnostic route: matches any HTTP verb.
    #[route("/ping")]
    fn ping() -> &'static str
    {
        return "pong";
    }

    // Plain helper method (not a REST name, no attribute -> not registered as a route).
    fn format_item(id: usize) -> String
    {
        return format!("item #{id}");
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
        .add_controller::<UsersController>()
        .add_controller::<UserProfilesController>()
        .add_controller::<ItemsController>();

    println!("=== Built-in API overview (GET /) ===");
    let overview = server.handle(&router::Request::get("/"));
    println!("{}", overview.body);

    println!("=== Controller routes & HTTP methods ===");
    send(&server, router::Request::get("/users"));
    send(&server, router::Request::get("/users/42"));
    send(&server, router::Request::get("/users/not-a-number"));
    send(&server, router::Request::get("/users/active"));
    send(&server, router::Request::get("/health"));
    send(&server, router::Request::get("/user-profiles/alice"));
    send(&server, router::Request::get("/api/v1/items"));
    send(&server, router::Request::get("/api/v1/items/7"));
    send(
        &server,
        router::Request::with_method("POST", "/api/v1/items"),
    );
    send(
        &server,
        router::Request::with_method("PUT", "/api/v1/items/7"),
    );
    send(
        &server,
        router::Request::with_method("PATCH", "/api/v1/items/7"),
    );
    send(
        &server,
        router::Request::with_method("DELETE", "/api/v1/items/7"),
    );
    send(&server, router::Request::with_method("POST", "/ping"));
    send(&server, router::Request::get("/unknown"));
}
