use crate::{Request, Response, Router, Services};

fn ok_handler(_services: &Services, _params: &[&str]) -> Response
{
    return Response::new(200, String::from("all good"));
}

fn panicking_handler(_services: &Services, _params: &[&str]) -> Response
{
    panic!("simulated failure");
}

#[test]
fn passes_normal_responses_through_unchanged()
{
    let app = Router::new()
        .route("/ok", ok_handler)
        .add_error_handling();

    let response = app.handle(&Request::new("/ok"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "all good");
}

#[test]
fn turns_panics_into_internal_server_error()
{
    let app = Router::new()
        .route("/boom", panicking_handler)
        .add_error_handling();

    let response = app.handle(&Request::new("/boom"));
    assert_eq!(response.status, 500);
    assert_eq!(response.body, "internal error");
}
