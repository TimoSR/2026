use crate::{Request, Router};

#[test]
fn responds_ok_on_get_health()
{
    let server = Router::new().add_health_check();

    let response = server.handle(&Request::get("/health"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "ok");

    let wrong_method = server.handle(&Request::with_method("POST", "/health"));
    assert_eq!(wrong_method.status, 404);
}

#[test]
fn lists_health_route_in_api_overview()
{
    let server = Router::new().add_health_check();

    let overview = server.handle(&Request::get("/"));
    assert_eq!(overview.status, 200);
    assert_eq!(overview.body, "API overview\n\nGET /health\n");
}
