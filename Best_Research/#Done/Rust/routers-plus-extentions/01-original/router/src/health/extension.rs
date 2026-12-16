use crate::Router;
use crate::health::handlers;

impl Router
{
    /// Registers a liveness endpoint at `GET /health` returning `200 ok`.
    pub fn add_health_check(self) -> Router
    {
        return self.route_method("GET", "/health", handlers::check);
    }
}
