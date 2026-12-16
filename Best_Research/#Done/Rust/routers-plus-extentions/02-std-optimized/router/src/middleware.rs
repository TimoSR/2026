use crate::request::Request;
use crate::response::Response;

/// Continuation passed to a middleware that runs the rest of the chain.
pub type Next<'chain> = &'chain dyn Fn(&Request) -> Response;

/// A middleware gets the request and a `next` function that runs the rest of the chain.
pub type Middleware = fn(&Request, Next) -> Response;
