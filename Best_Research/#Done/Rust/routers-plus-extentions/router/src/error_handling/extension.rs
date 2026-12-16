use crate::Router;
use crate::error_handling::middleware;

impl Router
{
    /// Enables panic recovery (`500 internal error`) and `5xx` error logging.
    /// Calling this more than once is a no-op.
    pub fn add_error_handling(mut self) -> Router
    {
        if !self.mark_error_handling_enabled()
        {
            return self;
        }
        // `catch_panic` runs inside `log_errors` so recovered panics are also logged.
        return self
            .layer(middleware::catch_panic)
            .layer(middleware::log_errors);
    }
}
