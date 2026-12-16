use crate::Router;

/// Contract implemented by controllers wired with `#[router::controller]`.
pub trait Controller
{
    fn register_routes(router: Router) -> Router;
}
