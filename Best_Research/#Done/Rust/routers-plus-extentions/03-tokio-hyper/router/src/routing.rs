use std::future::Future;
use std::net::TcpListener as StdTcpListener;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio::signal;

use crate::config::ServerConfig;
use crate::controller::Controller;
use crate::http;
use crate::method::{HttpMethod, STANDARD_METHOD_COUNT, StandardMethod};
use crate::middleware::Middleware;
use crate::request::Request;
use crate::response::Response;
use crate::route_tree::{CapturedParams, RouteMatchMeta, RouteTree};
use crate::services::Services;

/// A route handler gets the app's services and the captured path parameters.
pub type RouteHandler = fn(&Services, &[&str]) -> Response;

// Thread-safe shared router table cloned into async connection tasks.
pub(crate) type SharedRouterState = Arc<RouterState>;

struct RouteEntry
{
    method: Option<HttpMethod>,
    pattern: String,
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

pub(crate) struct RouterState
{
    routes: Vec<RouteEntry>,
    standard_trees: [RouteTree; STANDARD_METHOD_COUNT],
    custom_trees: Vec<(String, RouteTree)>,
    any_method_tree: RouteTree,
    middlewares: Vec<Middleware>,
    services: Services,
    error_handling_enabled: bool,
    inline_error_handling: bool,
    has_route_middlewares: bool,
}

impl RouterState
{
    fn new() -> RouterState
    {
        return RouterState {
            routes: Vec::new(),
            standard_trees: [
                RouteTree::new(),
                RouteTree::new(),
                RouteTree::new(),
                RouteTree::new(),
                RouteTree::new(),
                RouteTree::new(),
                RouteTree::new(),
            ],
            custom_trees: Vec::new(),
            any_method_tree: RouteTree::new(),
            middlewares: Vec::new(),
            services: Services::new(),
            error_handling_enabled: false,
            inline_error_handling: false,
            has_route_middlewares: false,
        };
    }

    pub(crate) fn needs_request_headers(&self) -> bool
    {
        return !self.middlewares.is_empty() || self.has_route_middlewares;
    }

    pub(crate) fn handle(&self, request: &Request) -> Response
    {
        if self.middlewares.is_empty()
        {
            if self.inline_error_handling
            {
                return self.dispatch_with_error_handling(request);
            }
            return self.dispatch(request);
        }
        return self.run_chain(self.middlewares.len(), request);
    }

    /// Zero-copy hot path when no global or route-scoped middlewares inspect `Request`.
    pub(crate) fn handle_parts_fast(&self, method: &str, path: &str) -> Response
    {
        if self.inline_error_handling
        {
            let response = match panic::catch_unwind(AssertUnwindSafe(|| {
                self.dispatch_parts_fast(method, path)
            }))
            {
                Ok(resp) => resp,
                Err(_) => Response::internal_error("internal error"),
            };
            if response.status >= 500
            {
                eprintln!("request failed: {} {path}", response.status);
            }
            return response;
        }
        return self.dispatch_parts_fast(method, path);
    }

    fn dispatch_with_error_handling(&self, request: &Request) -> Response
    {
        let response = match panic::catch_unwind(AssertUnwindSafe(|| self.dispatch(request)))
        {
            Ok(resp) => resp,
            Err(_) => Response::internal_error("internal error"),
        };
        if response.status >= 500
        {
            eprintln!("request failed: {} {}", response.status, request.path);
        }
        return response;
    }

    // Runs the global middlewares from the outside in, then dispatches to the matching route.
    fn run_chain(&self, remaining: usize, request: &Request) -> Response
    {
        if remaining == 0
        {
            if self.inline_error_handling
            {
                return self.dispatch_with_error_handling(request);
            }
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

    fn match_route<'path>(
        &self,
        method: &str,
        path: &'path str,
        best_params: &mut CapturedParams<'path>,
    ) -> Option<RouteMatchMeta>
    {
        let mut best_meta: Option<RouteMatchMeta> = None;

        if let Some(standard) = StandardMethod::from_str_ignore_case(method)
        {
            self.standard_trees[standard.index()].find(path, &mut best_meta, best_params);
        }
        else
        {
            for (custom_name, tree) in &self.custom_trees
            {
                if custom_name.eq_ignore_ascii_case(method)
                {
                    tree.find(path, &mut best_meta, best_params);
                    break;
                }
            }
        }

        if !self.any_method_tree.is_empty()
        {
            self.any_method_tree.find(path, &mut best_meta, best_params);
        }

        return best_meta;
    }

    fn dispatch(&self, request: &Request) -> Response
    {
        let mut best_params = CapturedParams::new();
        if let Some(matched) = self.match_route(&request.method, &request.path, &mut best_params)
        {
            let route = &self.routes[matched.route_index];
            return self.run_route_chain(route, 0, request, best_params.as_slice());
        }
        if request.path == "/"
        {
            return self.overview();
        }
        return Response::not_found("not found");
    }

    fn dispatch_parts_fast(&self, method: &str, path: &str) -> Response
    {
        let mut best_params = CapturedParams::new();
        if let Some(matched) = self.match_route(method, path, &mut best_params)
        {
            let route = &self.routes[matched.route_index];
            return (route.handler)(&self.services, best_params.as_slice());
        }
        if path == "/"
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
                Some(method) =>
                {
                    body.push_str(method.as_str());
                    body.push(' ');
                    body.push_str(&route.pattern);
                    body.push('\n');
                }
                None =>
                {
                    body.push_str(&route.pattern);
                    body.push('\n');
                }
            }
        }
        return Response::ok(body);
    }

    fn upsert_route(
        &mut self,
        method: Option<HttpMethod>,
        pattern: &str,
        middlewares: &[Middleware],
        handler: RouteHandler,
    )
    {
        if !middlewares.is_empty()
        {
            self.has_route_middlewares = true;
        }
        let static_segment_count = count_static_segments(pattern);

        for existing_index in 0..self.routes.len()
        {
            let existing = &self.routes[existing_index];
            let same_method = match (&existing.method, &method)
            {
                (Some(left), Some(right)) => left == right,
                (None, None) => true,
                _ => false,
            };
            if same_method && existing.pattern == pattern
            {
                self.routes[existing_index] = RouteEntry {
                    method,
                    pattern: String::from(pattern),
                    handler,
                    middlewares: middlewares.to_vec(),
                };
                return;
            }
        }

        let route_index = self.routes.len();
        let meta = RouteMatchMeta {
            route_index,
            static_segment_count,
            registration_order: route_index,
        };

        match &method
        {
            Some(HttpMethod::Standard(standard)) =>
            {
                self.standard_trees[standard.index()].insert(pattern, meta);
            }
            Some(HttpMethod::Custom(custom_name)) =>
            {
                let mut found_slot: Option<usize> = None;
                for index in 0..self.custom_trees.len()
                {
                    if self.custom_trees[index].0 == *custom_name
                    {
                        found_slot = Some(index);
                        break;
                    }
                }
                match found_slot
                {
                    Some(slot) => self.custom_trees[slot].1.insert(pattern, meta),
                    None =>
                    {
                        let mut tree = RouteTree::new();
                        tree.insert(pattern, meta);
                        self.custom_trees.push((custom_name.clone(), tree));
                    }
                }
            }
            None =>
            {
                self.any_method_tree.insert(pattern, meta);
            }
        }

        self.routes.push(RouteEntry {
            method,
            pattern: String::from(pattern),
            handler,
            middlewares: middlewares.to_vec(),
        });
    }
}

pub struct Router
{
    state: SharedRouterState,
}

impl Router
{
    /// Creates an empty router with no pre-registered routes or middlewares.
    /// Use [`Router::default`] for best-practice defaults (`GET /health` and error handling).
    pub fn new() -> Router
    {
        return Router {
            state: Arc::new(RouterState::new()),
        };
    }

    fn state_mut(&mut self) -> Option<&mut RouterState>
    {
        return Arc::get_mut(&mut self.state);
    }

    /// Enables built-in error handling. Returns `true` if caller should still register
    /// legacy middleware layers (needed only when user `.layer(...)` already precedes it).
    pub(crate) fn enable_error_handling(&mut self) -> bool
    {
        let Some(state) = self.state_mut()
        else
        {
            return false;
        };
        if state.error_handling_enabled
        {
            return false;
        }
        state.error_handling_enabled = true;
        if state.middlewares.is_empty()
        {
            state.inline_error_handling = true;
            return false;
        }
        return true;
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
        if let Some(state) = self.state_mut()
        {
            state.upsert_route(None, pattern, middlewares, handler);
        }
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
        if let Some(state) = self.state_mut()
        {
            state.upsert_route(
                Some(HttpMethod::parse(method)),
                pattern,
                middlewares,
                handler,
            );
        }
        return self;
    }

    /// Registers a service instance that controllers and route handlers can inject by type.
    pub fn add_service<Service>(mut self, service: Service) -> Router
    where
        Service: Send + Sync + 'static,
    {
        if let Some(state) = self.state_mut()
        {
            state.services.add(service);
        }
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
        TargetController: Controller + Send + Sync + 'static,
    {
        let router = self.add_service(controller);
        return TargetController::register_routes(router);
    }

    // The hook point: the last layer added is the outermost one.
    pub fn layer(mut self, middleware: Middleware) -> Router
    {
        if let Some(state) = self.state_mut()
        {
            state.middlewares.push(middleware);
        }
        return self;
    }

    pub fn handle(&self, request: &Request) -> Response
    {
        return self.state.handle(request);
    }

    /// Listens on `address` using a multi-core Tokio + Hyper runtime until Ctrl+C is pressed.
    pub fn serve(&self, address: &str)
    {
        self.serve_with_config(ServerConfig::new(address));
    }

    /// Listens on the configured address using a thread-per-core Tokio + Hyper runtime until Ctrl+C.
    pub fn serve_with_config(&self, config: ServerConfig)
    {
        let listener = match StdTcpListener::bind(&config.address)
        {
            Ok(listener) => listener,
            Err(error) =>
            {
                eprintln!("could not bind {}: {error}", config.address);
                return;
            }
        };

        println!(
            "listening on http://{} (tokio+hyper thread-per-core, {} workers, http2={}, press Ctrl+C to stop)",
            config.address, config.worker_threads, config.http2
        );

        let router_state = Arc::clone(&self.state);
        http::serve_thread_per_core(listener, router_state, config, async {
            let _ = signal::ctrl_c().await;
        });

        println!("shutting down");
    }

    #[cfg(test)]
    pub(crate) fn serve_std_listener_thread_per_core<ShutdownSignal>(
        &self,
        listener: StdTcpListener,
        config: ServerConfig,
        shutdown_signal: ShutdownSignal,
    ) where
        ShutdownSignal: Future<Output = ()>,
    {
        let router_state = Arc::clone(&self.state);
        http::serve_thread_per_core(listener, router_state, config, shutdown_signal);
    }

    /// Async entry point for callers already running inside a Tokio runtime.
    pub async fn serve_async(&self, address: &str)
    {
        self.serve_with_config_async(ServerConfig::new(address))
            .await;
    }

    /// Async entry point with explicit [`ServerConfig`].
    pub async fn serve_with_config_async(&self, config: ServerConfig)
    {
        let listener = match TcpListener::bind(&config.address).await
        {
            Ok(listener) => listener,
            Err(error) =>
            {
                eprintln!("could not bind {}: {error}", config.address);
                return;
            }
        };

        println!(
            "listening on http://{} (tokio+hyper, {} workers, http2={}, press Ctrl+C to stop)",
            config.address, config.worker_threads, config.http2
        );

        self.serve_listener_async(listener, config, async {
            let _ = signal::ctrl_c().await;
        })
        .await;

        println!("shutting down");
    }

    pub(crate) async fn serve_listener_async<ShutdownSignal>(
        &self,
        listener: TcpListener,
        config: ServerConfig,
        shutdown_signal: ShutdownSignal,
    ) where
        ShutdownSignal: Future<Output = ()>,
    {
        let router_state = Arc::clone(&self.state);
        http::serve_listener(listener, router_state, config, shutdown_signal).await;
    }
}

impl Default for Router
{
    /// Creates a router with best-practice defaults enabled:
    /// - `GET /health` liveness endpoint (overridable by registering your own `GET /health`)
    /// - panic recovery and `5xx` error logging (`add_error_handling`)
    fn default() -> Router
    {
        return Router::new().add_health_check().add_error_handling();
    }
}
