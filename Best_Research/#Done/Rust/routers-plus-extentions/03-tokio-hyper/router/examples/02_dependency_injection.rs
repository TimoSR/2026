// Example 2: Dependency injection with `.add_service(...)`, stateless controllers,
// manual `&router::Services` lookup, and stateful controllers (`&self`).
//
// Run with:
//     cargo run -p router --example 02_dependency_injection

use router;

struct AppConfig
{
    greeting: String,
}

struct UserDirectory
{
    names: Vec<String>,
}

impl UserDirectory
{
    fn sample() -> UserDirectory
    {
        return UserDirectory {
            names: vec![String::from("alice"), String::from("bob")],
        };
    }

    fn get(&self, id: usize) -> Option<&str>
    {
        let name = self.names.get(id)?;
        return Some(name.as_str());
    }
}

// Stateless controller: services are injected automatically by `&Type`.
struct GreetingsController;

#[router::controller]
impl GreetingsController
{
    #[get("{id}")]
    fn greet_user(config: &AppConfig, users: &UserDirectory, id: usize) -> router::Response
    {
        let Some(name) = users.get(id)
        else
        {
            return router::not_found("no such user");
        };
        return router::ok(format!("{}, {name}!", config.greeting));
    }

    // You can also inspect `&router::Services` directly when lookup is dynamic.
    #[get("inspect")]
    fn inspect(services: &router::Services) -> &'static str
    {
        if services.get::<AppConfig>().is_some()
        {
            return "AppConfig is registered";
        }
        return "AppConfig is missing";
    }
}

// Stateful controller: owns its own state and combines `&self` with DI services.
struct BannerController
{
    title: String,
}

impl BannerController
{
    fn new(title: &str) -> BannerController
    {
        return BannerController {
            title: String::from(title),
        };
    }
}

#[router::controller("/banner")]
impl BannerController
{
    #[get("{name}")]
    fn show(&self, config: &AppConfig, name: &str) -> String
    {
        return format!("[{}] {} {name}", self.title, config.greeting);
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
    let server = router::Router::new()
        .add_service(AppConfig {
            greeting: String::from("Welcome"),
        })
        .add_service(UserDirectory::sample())
        .add_controller::<GreetingsController>()
        .add_controller_instance(BannerController::new("Demo App"));

    println!("=== Registered services + stateless & stateful controllers ===");
    send(&server, router::Request::get("/greetings/0"));
    send(&server, router::Request::get("/greetings/9"));
    send(&server, router::Request::get("/greetings/inspect"));
    send(&server, router::Request::get("/banner/alice"));

    println!("\n=== Missing service fails gracefully with 500 ===");
    let incomplete_server = router::Router::new().add_controller::<GreetingsController>();
    send(&incomplete_server, router::Request::get("/greetings/0"));
}
