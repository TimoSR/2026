# 2. Dependency Injection

Services are registered once on `router::Router` with `.add_service(...)` (one instance per type) and injected into controller actions by parameter type.

## Injecting services into stateless controllers

Any shared-reference parameter `&ServiceType` (other than `&str` and `&router::Services`) is automatically resolved from the router's service container:

```rust
use router;

pub struct GreetingConfig
{
    pub prefix: String,
}

pub struct GreetingsController;

#[router::controller]
impl GreetingsController
{
    #[get("{name}")]
    fn greet(config: &GreetingConfig, name: &str) -> String
    {
        return format!("{} {name}", config.prefix);
    }
}

fn build_server() -> router::Router
{
    return router::Router::new()
        .add_service(GreetingConfig {
            prefix: String::from("hello"),
        })
        .add_controller::<GreetingsController>();
}
```

- If a required service was not registered with `.add_service(...)`, the route returns `500 Internal Server Error` (`"<Type> is not registered"`) instead of panicking.
- Mutable references (`&mut ServiceType`) are rejected at compile time.
- You can also take `services: &router::Services` directly if you need manual lookup via `services.get::<MyService>()`.

## Stateful controllers (`&self`)

When a controller owns its own state directly, take `&self` on its actions and register the instance with `.add_controller_instance(...)`:

```rust
use router;

pub struct CounterController
{
    label: String,
}

impl CounterController
{
    pub fn new(label: &str) -> CounterController
    {
        return CounterController {
            label: String::from(label),
        };
    }
}

#[router::controller("/counter")]
impl CounterController
{
    #[get]
    fn label(&self) -> router::Response
    {
        return router::ok(self.label.clone());
    }
}

fn build_server() -> router::Router
{
    return router::Router::new()
        .add_controller_instance(CounterController::new("primary"));
}
```

Stateful controller actions can still combine `&self` with injected `&ServiceType` and typed path parameters in the same method.
