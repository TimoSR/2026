# 1. Controllers & Routing

Controllers group related HTTP actions on a Rust struct using `#[router::controller]`.

## Naming standard

`#[router::controller]` enforces at compile time that the controller type name ends with `Controller` and includes a resource name before it:

| Struct name | Result |
|---|---|
| `UsersController` | compiles (`"/users"`) |
| `UserProfilesController` | compiles (`"/user-profiles"`) |
| `Users` | compile error — must end with `Controller` |
| `Controller` | compile error — needs a resource name before `Controller` |

## Route prefixes

Omitting an argument derives the route prefix from the struct name (stripping the trailing `Controller` suffix and converting PascalCase to kebab-case):

| Struct name | Attribute | Derived prefix |
|---|---|---|
| `UsersController` | `#[router::controller]` | `"/users"` |
| `UserProfilesController` | `#[router::controller]` | `"/user-profiles"` |
| `UsersController` | `#[router::controller("/api/v1/users")]` | `"/api/v1/users"` |
| `RootController` | `#[router::controller("")]` or `#[router::controller("/")]` | no prefix (`"/"`) |

## Relative vs. absolute paths

- **No leading `/`** appends to the controller's prefix.
- **Leading `/`** is an absolute path from the root and ignores the controller prefix.

```rust
use router;

pub struct UsersController;

#[router::controller] // prefix: "/users"
impl UsersController
{
    #[get]                 // GET /users
    fn list() -> &'static str
    {
        return "alice, bob";
    }

    #[get("{id}")]         // GET /users/{id}
    fn get(id: usize) -> String
    {
        return format!("user {id}");
    }

    #[get("active")]       // GET /users/active
    fn active() -> &'static str
    {
        return "alice";
    }

    #[get("/health")]      // GET /health (absolute: ignores "/users")
    fn health() -> &'static str
    {
        return "ok";
    }
}
```

## HTTP verb attributes

Supported method attributes:
- `#[get]`, `#[get("...")]`
- `#[post]`, `#[post("...")]`
- `#[put]`, `#[put("...")]`
- `#[patch]`, `#[patch("...")]`
- `#[delete]`, `#[delete("...")]`
- `#[route("...")]` — matches any HTTP method
- `#[route("GET", "...")]` — explicit HTTP method and path

Multiple route attributes may be stacked on the same action method.

## Rails-style REST conventions

Inside `#[router::controller]`, standard REST action names work without an attribute:

| Method signature | Inferred route (for `ItemsController`) |
|---|---|
| `fn index(...)` | `GET /items` |
| `fn show(..., id: ...)` | `GET /items/{id}` |
| `fn create(...)` | `POST /items` |
| `fn update(..., id: ...)` | `PUT /items/{id}` |
| `fn destroy(..., id: ...)` | `DELETE /items/{id}` |

Any other unattributed method stays a regular helper method and is not exposed as a route.

```rust
use router;

pub struct ItemsController;

#[router::controller]
impl ItemsController
{
    fn index() -> &'static str
    {
        return "book, pen";
    }

    fn show(id: usize) -> String
    {
        return format!("item {id}");
    }

    // Not a REST name and no attribute -> stays an internal helper.
    fn format_label(id: usize) -> String
    {
        return format!("#{id}");
    }
}
```

## Typed path parameters

Action parameters that are not `&self` or `&SomeService` are matched by name against `{placeholder}` segments in the route pattern:

- `&str` receives the raw captured segment directly.
- Any owned type implementing `std::str::FromStr` (`usize`, `u64`, `i32`, `String`, ...) is parsed automatically; invalid values return `400 Bad Request` (`invalid parameter '<name>'`).
- Declaring a parameter that does not match any `{placeholder}` in the route fails at **compile time**.

## Built-in API overview

If no route explicitly registers `"/"`, requesting `GET /` returns a plain-text overview of all registered routes:

```text
API overview

GET /users
GET /users/{id}
GET /boom
```
