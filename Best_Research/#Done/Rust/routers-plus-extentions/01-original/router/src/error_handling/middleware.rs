use std::panic::{self, AssertUnwindSafe};

use crate::{Next, Request, Response};

pub(crate) fn log_errors(request: &Request, next: Next) -> Response
{
    let response = next(request);
    if response.status >= 500
    {
        eprintln!("request failed: {} {}", response.status, request.path);
    }
    return response;
}

pub(crate) fn catch_panic(request: &Request, next: Next) -> Response
{
    match panic::catch_unwind(AssertUnwindSafe(|| next(request)))
    {
        Ok(response) => return response,
        Err(_) => return Response::internal_error("internal error"),
    }
}
