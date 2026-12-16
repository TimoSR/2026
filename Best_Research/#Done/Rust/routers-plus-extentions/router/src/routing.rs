use std::io;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use crate::controller::Controller;
use crate::http;
use crate::middleware::Middleware;
use crate::request::Request;
use crate::response::Response;
use crate::services::Services;
use crate::shutdown;

/// A route handler gets the app's services and the captured path parameters.
pub type RouteHandler = fn(&Services, &[&str]) -> Response;

struct RouteEntry
{
    method: Option<String>,
    pattern: String,
    static_segment_count: usize,
    handler: RouteHandler,
    middlewares: Vec<Middleware>,
}

fn count_static_segments(pattern: &str) -> usize
{
    let mut count: usize = 0;
    for segment in pattern.split('/')
    {
        if !segment.is_empty() && !segment.starts_with('{')
        {
            count += 1;
        }
    }
    return count;
}

pub struct Router
{
    routes: Vec<RouteEntry>,
    middlewares: Vec<Middleware>,
    services: Services,
    error_handling_enabled: bool,
}

impl Router
{
    /// Creates an empty router with no pre-registered routes or middlewares.
    /// Use [`Router::default`] for best-practice defaults (`GET /health` and error handling).
    pub fn new() -> Router
    {
        return Router {
            routes: Vec::new(),
            middlewares: Vec::new(),
            services: Services::new(),
            error_handling_enabled: false,
        };
    }

    pub(crate) fn mark_error_handling_enabled(&mut self) -> bool
    {
        if self.error_handling_enabled
        {
            return false;
        }
        self.error_handling_enabled = true;
        return true;
    }

    fn upsert_route(&mut self, entry: RouteEntry)
    {
        for existing in &mut self.routes
        {
            let same_method = match (&existing.method, &entry.method)
            {
                (Some(left), Some(right)) => left.eq_ignore_ascii_case(right),
                (None, None) => true,
                _ => false,
            };
            if same_method && existing.pattern == entry.pattern
            {
                *existing = entry;
                return;
            }
        }
        self.routes.push(entry);
    }

    /// Registers a route that matches any HTTP method.
    pub fn route(self, pattern: &str, handler: RouteHandler) -> Router
    {
        return self.route_with_middlewares(pattern, &[], handler);
    }

    /// Registers a method-agnostic route with route-scoped middlewares (first is outermost).
    pub fn route_with_middlewares(
        mut self,
        pattern: &str,
        middlewares: &[Middleware],
        handler: RouteHandler,
    ) -> Router
    {
        self.upsert_route(RouteEntry {
            method: None,
            pattern: String::from(pattern),
            static_segment_count: count_static_segments(pattern),
            handler,
            middlewares: middlewares.to_vec(),
        });
        return self;
    }

    /// Registers a route restricted to a specific HTTP method (for example `"GET"`).
    pub fn route_method(self, method: &str, pattern: &str, handler: RouteHandler) -> Router
    {
        return self.route_method_with_middlewares(method, pattern, &[], handler);
    }

    /// Registers an HTTP-method route with route-scoped middlewares (first is outermost).
    pub fn route_method_with_middlewares(
        mut self,
        method: &str,
        pattern: &str,
        middlewares: &[Middleware],
        handler: RouteHandler,
    ) -> Router
    {
        self.upsert_route(RouteEntry {
            method: Some(String::from(method)),
            pattern: String::from(pattern),
            static_segment_count: count_static_segments(pattern),
            handler,
            middlewares: middlewares.to_vec(),
        });
        return self;
    }

    /// Registers a service instance that controllers and route handlers can inject by type.
    pub fn add_service<Service>(mut self, service: Service) -> Router
    where
        Service: 'static,
    {
        self.services.add(service);
        return self;
    }

    /// Registers all routes declared on a stateless controller type (`#[router::controller]`).
    pub fn add_controller<TargetController>(self) -> Router
    where
        TargetController: Controller,
    {
        return TargetController::register_routes(self);
    }

    /// Registers a stateful controller instance along with its declared routes.
    pub fn add_controller_instance<TargetController>(self, controller: TargetController) -> Router
    where
        TargetController: Controller + 'static,
    {
        let router = self.add_service(controller);
        return TargetController::register_routes(router);
    }

    // The hook point: the last layer added is the outermost one.
    pub fn layer(mut self, middleware: Middleware) -> Router
    {
        self.middlewares.push(middleware);
        return self;
    }

    pub fn handle(&self, request: &Request) -> Response
    {
        return self.run_chain(self.middlewares.len(), request);
    }

    // Runs the global middlewares from the outside in, then dispatches to the matching route.
    fn run_chain(&self, remaining: usize, request: &Request) -> Response
    {
        if remaining == 0
        {
            return self.dispatch(request);
        }
        let middleware = self.middlewares[remaining - 1];
        return middleware(request, &|next_request| {
            self.run_chain(remaining - 1, next_request)
        });
    }

    // Runs route-scoped middlewares (controller -> action) in declaration order, then the handler.
    fn run_route_chain(
        &self,
        route: &RouteEntry,
        middleware_index: usize,
        request: &Request,
        params: &[&str],
    ) -> Response
    {
        if middleware_index >= route.middlewares.len()
        {
            return (route.handler)(&self.services, params);
        }
        let middleware = route.middlewares[middleware_index];
        return middleware(request, &|next_request| {
            self.run_route_chain(route, middleware_index + 1, next_request, params)
        });
    }

    fn dispatch(&self, request: &Request) -> Response
    {
        let mut best_match: Option<(&RouteEntry, Vec<&str>)> = None;

        for route in &self.routes
        {
            if let Some(method) = &route.method
                && !method.eq_ignore_ascii_case(&request.method)
            {
                continue;
            }
            if let Some(params) = request.match_pattern(&route.pattern)
            {
                let is_more_specific = match &best_match
                {
                    None => true,
                    Some((current_best, _)) =>
                    {
                        route.static_segment_count > current_best.static_segment_count
                    }
                };
                if is_more_specific
                {
                    best_match = Some((route, params));
                }
            }
        }

        if let Some((route, params)) = best_match
        {
            return self.run_route_chain(route, 0, request, &params);
        }
        if request.path == "/"
        {
            return self.overview();
        }
        return Response::not_found("not found");
    }

    // Lists every registered route pattern, one per line.
    fn overview(&self) -> Response
    {
        let mut body = String::from("API overview\n\n");
        for route in &self.routes
        {
            match &route.method
            {
                Some(method) => body.push_str(&format!("{method} {}\n", route.pattern)),
                None => body.push_str(&format!("{}\n", route.pattern)),
            }
        }
        return Response::ok(body);
    }

    // Listens on the address and answers requests until Ctrl+C is pressed.
    pub fn serve(&self, address: &str)
    {
        let listener = match TcpListener::bind(address)
        {
            Ok(listener) => listener,
            Err(error) =>
            {
                eprintln!("could not bind {address}: {error}");
                return;
            }
        };
        if let Err(error) = listener.set_nonblocking(true)
        {
            eprintln!("could not configure listener on {address}: {error}");
            return;
        }

        shutdown::reset();
        shutdown::install_ctrl_c_handler();
        println!("listening on http://{address} (press Ctrl+C to stop)");

        while !shutdown::is_requested()
        {
            match listener.accept()
            {
                Ok((mut stream, _peer)) =>
                {
                    if stream.set_nonblocking(false).is_err()
                    {
                        continue;
                    }
                    let Some(request) = http::read_request(&stream) else
                    {
                        continue;
                    };
                    let response = self.handle(&request);
                    println!("{} {} -> {}", request.method, request.path, response.status);
                    http::write_response(&mut stream, &response);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock =>
                {
                    thread::sleep(Duration::from_millis(20));
                }
                Err(_) =>
                {
                    continue;
                }
            }
        }

        println!("shutting down");
    }
}

impl Default for Router
{
    /// Creates a router with best-practice defaults enabled:
    /// - `GET /health` liveness endpoint (overridable by registering your own `GET /health`)
    /// - panic recovery and `5xx` error logging (`add_error_handling`)
    fn default() -> Router
    {
        return Router::new()
            .add_health_check()
            .add_error_handling();
    }
}
