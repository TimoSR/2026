//! Procedural macros backing `#[router::controller]`.
//!
//! Callers reach this macro through `router::controller`, never directly through
//! this crate. Proc-macro entry points must live at the crate root, so this file
//! forwards straight into the internal modules below.

use proc_macro;

mod compile_error;
mod controller;

/// Turns an inherent `impl MyController { ... }` block into a registered
/// `router::Controller`.
///
/// Naming convention:
/// - The controller type name must end with `Controller` and include a resource
///   name prefix (for example `UsersController`, not `Users` or `Controller`).
///
/// Controller route prefix:
/// - `#[router::controller]` derives the prefix from the type name
///   (`UsersController` -> `"/users"`, `UserProfilesController` -> `"/user-profiles"`).
/// - `#[router::controller("/custom")]` overrides the prefix explicitly.
/// - `#[router::controller("")]` or `#[router::controller("/")]` disables the prefix.
///
/// Method routing:
/// - Explicit attributes: `#[get]`, `#[get("{id}")]`, `#[post]`, `#[put]`,
///   `#[patch]`, `#[delete]`, `#[route("path")]`, `#[route("GET", "path")]`.
/// - Relative vs absolute: paths without a leading `/` append to the controller
///   prefix (`#[get("{id}")]` -> `"/users/{id}"`); paths starting with `/` are
///   absolute from the root (`#[get("/boom")]` -> `"/boom"`).
/// - Rails conventions (when no attribute is present): `index` -> `GET ""`,
///   `show` -> `GET "{id}"`, `create` -> `POST ""`, `update` -> `PUT "{id}"`,
///   `destroy` -> `DELETE "{id}"`.
///
/// Scoped middlewares:
/// - Controller-level: place `#[middleware(fn_a)]` or `#[middleware(fn_a, fn_b)]`
///   below `#[router::controller]` on the `impl` block. Runs on every action in
///   declaration order, inside global `router.layer(...)` middlewares.
/// - Action-level: place `#[middleware(fn_c)]` on an action method to run it only
///   for that action (after controller-level middlewares).
/// - Opt-out: place `#[skip_middleware(fn_a)]` on an action to remove specific
///   controller-level middlewares, or bare `#[skip_middleware]` to skip all of them.
///
/// Action parameters:
/// - `&self`: resolves the controller instance from `router::Services`.
/// - `&router::Services`: passes the full service container.
/// - `&SomeService`: injects `SomeService` from `router::Services` by type.
/// - `name: &str` or `name: Type`: extracts and parses `{name}` from the path.
#[proc_macro_attribute]
pub fn controller(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream
{
    return controller::expand_controller(attr, item);
}
