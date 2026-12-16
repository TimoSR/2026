use router;

use crate::{UserStore, UsersController};

fn build_test_server() -> router::Router
{
    return router::Router::new()
        .add_service(UserStore::with_default_users())
        .add_controller::<UsersController>();
}

#[test]
fn lists_registered_users()
{
    let server = build_test_server();

    let response = server.handle(&router::Request::get("/users"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "0: alice\n1: bob\n");
}

#[test]
fn fetches_existing_missing_and_invalid_users()
{
    struct LookupCase
    {
        scenario: &'static str,
        path: &'static str,
        expected_status: u16,
        expected_body: &'static str,
    }

    let server = build_test_server();

    let matrix = [
        LookupCase {
            scenario: "first user",
            path: "/users/0",
            expected_status: 200,
            expected_body: "user alice",
        },
        LookupCase {
            scenario: "second user",
            path: "/users/1",
            expected_status: 200,
            expected_body: "user bob",
        },
        LookupCase {
            scenario: "out-of-range id",
            path: "/users/7",
            expected_status: 404,
            expected_body: "no such user",
        },
        LookupCase {
            scenario: "non-numeric id",
            path: "/users/abc",
            expected_status: 400,
            expected_body: "invalid parameter 'id'",
        },
    ];

    for case in matrix
    {
        let response = server.handle(&router::Request::get(case.path));
        assert_eq!(response.status, case.expected_status, "{}", case.scenario);
        assert_eq!(response.body, case.expected_body, "{}", case.scenario);
    }
}

#[test]
fn catches_boom_when_error_handling_is_enabled()
{
    let server = build_test_server().add_error_handling();

    let response = server.handle(&router::Request::get("/boom"));
    assert_eq!(response.status, 500);
    assert_eq!(response.body, "internal error");
}

#[test]
fn overview_lists_controller_routes_with_methods()
{
    let server = build_test_server();

    let response = server.handle(&router::Request::get("/"));
    assert_eq!(response.status, 200);
    assert_eq!(
        response.body,
        "API overview\n\nGET /users\nGET /users/{id}\nGET /boom\n"
    );
}
