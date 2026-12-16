// Example 0: Best-practice defaults with `router::Router::default()`.
//
// `Router::default()` starts with `GET /health` and panic/error handling enabled,
// and lets you override `GET /health` by registering your own `HealthController`.
//
// Run with:
//     cargo run -p router --example 00_default_quick_start

use router;

struct UserStore
{
    names: Vec<String>,
}

impl UserStore
{
    fn sample() -> UserStore
    {
        return UserStore {
            names: vec![String::from("alice"), String::from("bob")],
        };
    }

    fn names(&self) -> &[String]
    {
        return &self.names;
    }

    fn get(&self, id: usize) -> Option<&str>
    {
        let name = self.names.get(id)?;
        return Some(name.as_str());
    }
}

struct UsersController;

#[router::controller]
impl UsersController
{
    #[get]
    fn list(store: &UserStore) -> String
    {
        return store.names().join(", ");
    }

    #[get("{id}")]
    fn get(store: &UserStore, id: usize) -> router::Response
    {
        let Some(name) = store.get(id)
        else
        {
            return router::not_found("no such user");
        };
        return router::ok(format!("user {name}"));
    }

    #[get("/boom")]
    fn boom() -> router::Response
    {
        panic!("simulated crash");
    }
}

// Optional: define your own `HealthController` to override `Router::default()`'s `/health`.
struct HealthController;

#[router::controller]
impl HealthController
{
    #[get]
    fn check(store: &UserStore) -> String
    {
        return format!("ready (users: {})", store.names().len());
    }
}

fn send(server: &router::Router, request: router::Request)
{
    let response = server.handle(&request);
    println!(
        "{} {} -> {} | {}",
        request.method, request.path, response.status, response.body
    );
}

fn main()
{
    let server = router::Router::default()
        .add_service(UserStore::sample())
        .add_controller::<UsersController>();

    // Full control mode (starts empty and opts into each built-in feature manually):
    // let server = router::Router::new()
    //     .add_service(UserStore::sample())
    //     .add_controller::<UsersController>()
    //     .add_health_check()
    //     .add_error_handling();

    println!("=== Router::default() (built-in /health + error handling) ===");
    send(&server, router::Request::get("/"));
    send(&server, router::Request::get("/health"));
    send(&server, router::Request::get("/users"));
    send(&server, router::Request::get("/users/0"));
    send(&server, router::Request::get("/users/7"));
    send(&server, router::Request::get("/boom"));
    send(&server, router::Request::get("/nope"));

    println!("\n=== Overriding /health with a custom HealthController ===");
    let custom_server = router::Router::default()
        .add_service(UserStore::sample())
        .add_controller::<UsersController>()
        .add_controller::<HealthController>();
    send(&custom_server, router::Request::get("/health"));
}
