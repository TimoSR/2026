# 4. Middlewares

A middleware has the signature `fn(&router::Request, router::Next) -> router::Response`. It can inspect the request (including headers via `request.header("...")`), short-circuit with an early response, or call `next(request)` to continue the chain.

Middlewares can be configured at three scopes: **global**, **controller (`impl`)**, and **action (`fn`)**, and actions can opt out of controller-level middlewares.

## Execution order

```text
global (.layer / .add_error_handling)
  -> controller #[middleware(...)] (in declaration order, minus skipped)
    -> action #[middleware(...)] (in declaration order)
      -> action handler
```

## Writing a middleware

```rust
use router;

pub fn require_auth(request: &router::Request, next: router::Next) -> router::Response
{
    let Some(token) = request.header("Authorization") else
    {
        return router::unauthorized("missing token");
    };
    if token != "Bearer secret"
    {
        return router::unauthorized("invalid token");
    }
    return next(request);
}

pub fn log_access(request: &router::Request, next: router::Next) -> router::Response
{
    let response = next(request);
    println!("accessed {} -> {}", request.path, response.status);
    return response;
}
```

## Controller-level, action-level, and opt-out (`#[skip_middleware]`)

Place `#[middleware(...)]` below `#[router::controller]` on the `impl` block to apply middlewares to every action on that controller. Both comma-separated (`#[middleware(a, b)]`) and stacked attributes are supported.

```rust
use router;

pub struct AccountsController;

#[router::controller]
#[middleware(require_auth, trace_request)] // runs on every action in order
impl AccountsController
{
    // Inherits both `require_auth` and `trace_request`.
    #[get]
    fn list() -> &'static str
    {
        return "account-list";
    }

    // Inherits controller middlewares and adds `log_access` after them.
    #[get("{id}")]
    #[middleware(log_access)]
    fn get(id: usize) -> String
    {
        return format!("account {id}");
    }

    // Opts out of `require_auth` only; `trace_request` still runs.
    // Works with either the short function name (`require_auth`) or full path (`auth::require_auth`).
    #[get("public-summary")]
    #[skip_middleware(require_auth)]
    fn public_summary() -> &'static str
    {
        return "public-summary";
    }

    // Bare `#[skip_middleware]` removes all controller-level middlewares on this action.
    // Global middlewares (such as `.add_error_handling()`) still run.
    #[get("/health")]
    #[skip_middleware]
    fn health() -> &'static str
    {
        return "ok";
    }
}
```

## Action-only middlewares

You do not need controller-level middlewares to use `#[middleware(...)]` on individual actions:

```rust
use router;

pub struct ReportsController;

#[router::controller]
impl ReportsController
{
    #[get("public")]
    fn public_report() -> &'static str
    {
        return "public";
    }

    #[get("admin")]
    #[middleware(require_auth)]
    fn admin_report() -> &'static str
    {
        return "admin";
    }
}
```

## Compile-time safety

`#[skip_middleware(name)]` is validated at compile time:
- Skipping a middleware that was not declared on the controller's `#[middleware(...)]` list fails to compile (catching typos immediately).
- If two controller middlewares share the same trailing function name, the compiler asks for the full module path.

## Testing requests with headers

```rust
use router;

let request = router::Request::get("/accounts")
    .with_header("Authorization", "Bearer secret");
let response = server.handle(&request);
```
