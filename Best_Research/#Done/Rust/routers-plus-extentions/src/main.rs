use app;
use router;

fn main()
{
    let server = router::Router::default()
        .add_service(app::UserStore::with_default_users())
        .add_controller::<app::UsersController>();

    // Full control mode:
    // let server = router::Router::new()
    //     .add_service(app::UserStore::with_default_users())
    //     .add_controller::<app::UsersController>()
    //     .add_health_check()
    //     .add_error_handling();

    for path in ["/health", "/users/0", "/users/7", "/boom", "/nope"]
    {
        let response = server.handle(&router::Request::get(path));
        println!("{path} -> {} {}", response.status, response.body);
    }

    server.serve("127.0.0.1:3000");
}
