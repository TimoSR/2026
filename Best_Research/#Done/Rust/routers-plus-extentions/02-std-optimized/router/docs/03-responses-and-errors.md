# 3. Responses & Error Handling

## Response helpers

`router` provides short constructors that accept either `&str` or `String`:

| Helper | Status |
|---|---|
| `router::ok(body)` | `200 OK` |
| `router::bad_request(body)` | `400 Bad Request` |
| `router::unauthorized(body)` | `401 Unauthorized` |
| `router::not_found(body)` | `404 Not Found` |
| `router::internal_error(body)` | `500 Internal Server Error` |
| `router::Response::new(status, body)` | custom status |

## `IntoResponse` return types

Controller actions can return any type implementing `router::IntoResponse`:

| Return type | HTTP behavior |
|---|---|
| `router::Response` | Returned as-is |
| `String` | `200 OK` with the string body |
| `&str` | `200 OK` with the string body |
| `Option<Value>` | `Some(v)` -> `v.into_response()`, `None` -> `404 Not Found` |
| `Result<OkValue, ErrValue>` | `Ok(v)` -> `v.into_response()`, `Err(e)` -> `e.into_response()` |

```rust
use router;

pub struct Catalog
{
    items: Vec<String>,
}

pub struct ItemsController;

#[router::controller]
impl ItemsController
{
    #[get]
    fn list(catalog: &Catalog) -> String
    {
        return catalog.items.join(", ");
    }

    #[get("{id}")]
    fn show(catalog: &Catalog, id: usize) -> Option<String>
    {
        let item = catalog.items.get(id)?;
        return Some(item.clone());
    }

    #[get("checked/{id}")]
    fn checked(catalog: &Catalog, id: usize) -> Result<String, router::Response>
    {
        let Some(item) = catalog.items.get(id) else
        {
            return Err(router::not_found("no such item"));
        };
        return Ok(item.clone());
    }
}
```

## Best-practice defaults (`Router::default()`)

`router::Router::default()` starts with both `.add_health_check()` and `.add_error_handling()` already enabled:

```rust
use router;

fn build_server() -> router::Router
{
    return router::Router::default();
}
```

- `GET /health` returns `200 ok` out of the box, and registering your own `GET /health` route cleanly overrides it.
- Panics inside routes or middlewares are caught (`500 internal error`) and `>= 500` responses are logged.
- Use `router::Router::new()` instead when you want a completely empty router with explicit opt-in via `.add_health_check()` and `.add_error_handling()`.

## Built-in health check

Call `.add_health_check()` on `router::Router` to register a liveness endpoint at `GET /health` returning `200 ok`:

```rust
use router;

fn build_server() -> router::Router
{
    return router::Router::new()
        .add_health_check()
        .add_error_handling();
}
```

## Built-in error handling

Call `.add_error_handling()` on `router::Router` to install the built-in `log_errors` and `catch_panic` layers:

```rust
use router;

fn build_server() -> router::Router
{
    return router::Router::new()
        .add_error_handling();
}
```

- Any panic inside a route or inner middleware is caught and turned into `500 Internal Server Error` (`"internal error"`), keeping the server running.
- Responses with status `>= 500` are logged to stderr.
- Add `.add_error_handling()` last so it sits as the outermost global layer.
