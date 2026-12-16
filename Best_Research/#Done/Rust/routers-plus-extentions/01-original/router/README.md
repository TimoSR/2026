# `router`

A zero-dependency Rust web framework with C# / Rails-style attribute controllers, type-based dependency injection, ergonomic responses, and scoped middlewares.

## Quick start

### 1. Define a service and controller

```rust
use router;

pub struct UserStore
{
    names: Vec<String>,
}

impl UserStore
{
    pub fn with_default_users() -> UserStore
    {
        return UserStore {
            names: vec![String::from("alice"), String::from("bob")],
        };
    }

    pub fn names(&self) -> &[String]
    {
        return &self.names;
    }

    pub fn get(&self, user_id: usize) -> Option<&str>
    {
        let name = self.names.get(user_id)?;
        return Some(name.as_str());
    }
}

pub struct UsersController;

#[router::controller] // derives "/users" from `UsersController`
impl UsersController
{
    #[get]
    fn list(store: &UserStore) -> String
    {
        let mut body = String::new();
        let mut user_id: usize = 0;
        for user_name in store.names()
        {
            body.push_str(&format!("{user_id}: {user_name}\n"));
            user_id += 1;
        }
        return body;
    }

    #[get("{id}")]
    fn get(store: &UserStore, id: usize) -> router::Response
    {
        let Some(user_name) = store.get(id) else
        {
            return router::not_found("no such user");
        };
        return router::ok(format!("user {user_name}"));
    }

    // Leading `/` makes this an absolute route from the root.
    #[get("/boom")]
    fn boom() -> router::Response
    {
        panic!("db connection lost");
    }
}
```

### 2. Wire the router in `src/main.rs`

```rust
use app;
use router;

fn main()
{
    let server = router::Router::default()
        .add_service(app::UserStore::with_default_users())
        .add_controller::<app::UsersController>();

    server.serve("127.0.0.1:3000");
}
```

`router::Router::default()` enables best-practice defaults out of the box (`GET /health` liveness check + panic/error handling). Use `router::Router::new()` when you want an empty router with manual opt-in.

## Guides

| # | Guide | Covers |
|---|---|---|
| 1 | [Controllers & Routing](docs/01-controllers-and-routing.md) | `#[router::controller]`, `*Controller` naming rule, auto prefixes, relative vs. `/absolute` paths, HTTP verbs, Rails conventions, typed params, `/` overview |
| 2 | [Dependency Injection](docs/02-dependency-injection.md) | `.add_service(...)`, injecting `&Service` by type, `&router::Services`, stateless vs. stateful controllers |
| 3 | [Responses & Error Handling](docs/03-responses-and-errors.md) | `router::ok` / `not_found` / `bad_request` / `unauthorized`, `IntoResponse`, `.add_health_check()`, `.add_error_handling()` |
| 4 | [Middlewares](docs/04-middlewares.md) | Global `.layer(...)`, controller `#[middleware(...)]`, action `#[middleware(...)]`, `#[skip_middleware(...)]`, bare `#[skip_middleware]`, headers |

## Runnable Examples

Each example in [examples/](examples/) is standalone and runnable via Cargo:

| Example | Command | Covers |
|---|---|---|
| [00_default_quick_start.rs](examples/00_default_quick_start.rs) | `cargo run -p router --example 00_default_quick_start` | `Router::default()` best-practice setup (built-in `/health` + error handling), full-control comparison, overriding `/health` |
| [01_controllers_and_routing.rs](examples/01_controllers_and_routing.rs) | `cargo run -p router --example 01_controllers_and_routing` | Auto & explicit prefixes, relative vs. `/absolute` routes, HTTP verbs, Rails conventions, typed params, `/` overview |
| [02_dependency_injection.rs](examples/02_dependency_injection.rs) | `cargo run -p router --example 02_dependency_injection` | `.add_service(...)`, `&Service` injection, `&router::Services`, stateful `&self` controllers, missing-service 500 |
| [03_responses_and_errors.rs](examples/03_responses_and_errors.rs) | `cargo run -p router --example 03_responses_and_errors` | Status helpers, `IntoResponse` (`&str`, `String`, `Option`, `Result`, `Response`), `.add_health_check()`, `.add_error_handling()` |
| [04_middlewares.rs](examples/04_middlewares.rs) | `cargo run -p router --example 04_middlewares` | Global `.layer`, controller & action `#[middleware(...)]`, `#[skip_middleware(name)]`, bare `#[skip_middleware]`, headers |
| [05_manual_routing.rs](examples/05_manual_routing.rs) | `cargo run -p router --example 05_manual_routing` | Manual `.route`, `.route_method`, and `.route_method_with_middlewares` without controller macros |

## Commands

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cargo doc --workspace --no-deps --open
```
