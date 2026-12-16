use std::collections::VecDeque;
use std::io;
use std::net::{TcpListener, TcpStream};
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

use crate::config::ServerConfig;
use crate::controller::Controller;
use crate::http::{self, WorkerIoBuffers};
use crate::method::{HttpMethod, STANDARD_METHOD_COUNT, StandardMethod};
use crate::middleware::Middleware;
use crate::request::Request;
use crate::response::Response;
use crate::route_tree::{CapturedParams, RouteMatchMeta, RouteTree};
use crate::services::Services;
use crate::shutdown;

/// A route handler gets the app's services and the captured path parameters.
pub type RouteHandler = fn(&Services, &[&str]) -> Response;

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

struct QueueState
{
    pending: VecDeque<TcpStream>,
    closed: bool,
}

struct ConnectionQueue
{
    state: Mutex<QueueState>,
    pending_count: AtomicUsize,
    active_workers: AtomicUsize,
    worker_count: usize,
    notify: Condvar,
    max_capacity: usize,
}

impl ConnectionQueue
{
    fn new(worker_count: usize, max_capacity: usize) -> ConnectionQueue
    {
        return ConnectionQueue {
            state: Mutex::new(QueueState {
                pending: VecDeque::with_capacity(max_capacity.min(1024)),
                closed: false,
            }),
            pending_count: AtomicUsize::new(0),
            active_workers: AtomicUsize::new(0),
            worker_count,
            notify: Condvar::new(),
            max_capacity,
        };
    }

    fn push(&self, stream: TcpStream) -> bool
    {
        let mut guard = match self.state.lock()
        {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if guard.closed || guard.pending.len() >= self.max_capacity
        {
            return false;
        }
        guard.pending.push_back(stream);
        self.pending_count
            .store(guard.pending.len(), Ordering::Release);
        self.notify.notify_one();
        return true;
    }

    fn pop(&self) -> Option<TcpStream>
    {
        let mut guard = match self.state.lock()
        {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        loop
        {
            if let Some(stream) = guard.pending.pop_front()
            {
                self.pending_count
                    .store(guard.pending.len(), Ordering::Release);
                return Some(stream);
            }
            if guard.closed
            {
                return None;
            }
            guard = match self.notify.wait(guard)
            {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    fn mark_worker_active(&self)
    {
        self.active_workers.fetch_add(1, Ordering::Relaxed);
    }

    fn mark_worker_idle(&self)
    {
        self.active_workers.fetch_sub(1, Ordering::Relaxed);
    }

    /// True only when all worker threads are occupied AND new connections are queued.
    fn is_saturated(&self) -> bool
    {
        return self.pending_count.load(Ordering::Relaxed) > 0
            && self.active_workers.load(Ordering::Relaxed) >= self.worker_count;
    }

    fn close(&self)
    {
        let mut guard = match self.state.lock()
        {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.closed = true;
        self.notify.notify_all();
    }
}

pub struct Router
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

impl Router
{
    /// Creates an empty router with no pre-registered routes or middlewares.
    /// Use [`Router::default`] for best-practice defaults (`GET /health` and error handling).
    pub fn new() -> Router
    {
        return Router {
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

    /// Enables built-in error handling. Returns `true` if caller should still register
    /// legacy middleware layers (needed only when user `.layer(...)` already precedes it).
    pub(crate) fn enable_error_handling(&mut self) -> bool
    {
        if self.error_handling_enabled
        {
            return false;
        }
        self.error_handling_enabled = true;
        if self.middlewares.is_empty()
        {
            self.inline_error_handling = true;
            return false;
        }
        return true;
    }

    pub(crate) fn needs_request_headers(&self) -> bool
    {
        return !self.middlewares.is_empty() || self.has_route_middlewares;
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
        self.upsert_route(None, pattern, middlewares, handler);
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
        self.upsert_route(
            Some(HttpMethod::parse(method)),
            pattern,
            middlewares,
            handler,
        );
        return self;
    }

    /// Registers a service instance that controllers and route handlers can inject by type.
    pub fn add_service<Service>(mut self, service: Service) -> Router
    where
        Service: Send + Sync + 'static,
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
        TargetController: Controller + Send + Sync + 'static,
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
        if self.middlewares.is_empty()
        {
            return self.dispatch_with_error_handling(request);
        }
        return self.run_chain(self.middlewares.len(), request);
    }

    /// Zero-copy fast path for HTTP servers when no custom middlewares inspect `Request`.
    pub(crate) fn handle_parts_fast(&self, method: &str, path: &str) -> Response
    {
        if !self.inline_error_handling
        {
            return self.dispatch_parts(method, path);
        }
        let response =
            match panic::catch_unwind(AssertUnwindSafe(|| self.dispatch_parts(method, path)))
            {
                Ok(response) => response,
                Err(_) => Response::internal_error("internal error"),
            };
        if response.status >= 500
        {
            eprintln!("request failed: {} {}", response.status, path);
        }
        return response;
    }

    fn dispatch_with_error_handling(&self, request: &Request) -> Response
    {
        if !self.inline_error_handling
        {
            return self.dispatch(request);
        }
        let response = match panic::catch_unwind(AssertUnwindSafe(|| self.dispatch(request)))
        {
            Ok(response) => response,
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
            return self.dispatch_with_error_handling(request);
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
        let mut best_meta: Option<RouteMatchMeta> = None;
        let mut best_params = CapturedParams::new();
        self.find_route(
            &request.method,
            &request.path,
            &mut best_meta,
            &mut best_params,
        );

        if let Some(matched) = best_meta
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

    fn dispatch_parts(&self, method: &str, path: &str) -> Response
    {
        let mut best_meta: Option<RouteMatchMeta> = None;
        let mut best_params = CapturedParams::new();
        self.find_route(method, path, &mut best_meta, &mut best_params);

        if let Some(matched) = best_meta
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

    fn find_route<'path>(
        &self,
        method: &str,
        path: &'path str,
        best_meta: &mut Option<RouteMatchMeta>,
        best_params: &mut CapturedParams<'path>,
    )
    {
        if let Some(standard) = StandardMethod::from_str_ignore_case(method)
        {
            self.standard_trees[standard.index()].find(path, best_meta, best_params);
        }
        else
        {
            for (custom_name, tree) in &self.custom_trees
            {
                if custom_name.eq_ignore_ascii_case(method)
                {
                    tree.find(path, best_meta, best_params);
                    break;
                }
            }
        }

        if !self.any_method_tree.is_empty()
        {
            self.any_method_tree.find(path, best_meta, best_params);
        }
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

    /// Listens on `address` with multi-core Keep-Alive defaults until Ctrl+C is pressed.
    pub fn serve(&self, address: &str)
    {
        self.serve_with_config(ServerConfig::new(address));
    }

    /// Listens on the configured address using a fixed worker thread pool until Ctrl+C is pressed.
    pub fn serve_with_config(&self, config: ServerConfig)
    {
        let listener = match TcpListener::bind(&config.address)
        {
            Ok(listener) => listener,
            Err(error) =>
            {
                eprintln!("could not bind {}: {error}", config.address);
                return;
            }
        };
        if let Err(error) = listener.set_nonblocking(true)
        {
            eprintln!(
                "could not configure listener on {}: {error}",
                config.address
            );
            return;
        }

        shutdown::reset();
        shutdown::install_ctrl_c_handler();
        println!(
            "listening on http://{} ({} workers, keep-alive={}, press Ctrl+C to stop)",
            config.address, config.worker_threads, config.keep_alive
        );

        self.serve_listener(&listener, &config, shutdown::flag());
        println!("shutting down");
    }

    pub(crate) fn serve_listener(
        &self,
        listener: &TcpListener,
        config: &ServerConfig,
        stop_signal: &AtomicBool,
    )
    {
        let worker_count = if config.worker_threads == 0
        {
            1
        }
        else
        {
            config.worker_threads
        };
        let queue_capacity = if config.max_queued_connections == 0
        {
            worker_count * 4
        }
        else
        {
            config.max_queued_connections
        };
        let queue = ConnectionQueue::new(worker_count, queue_capacity);

        thread::scope(|scope| {
            for _worker_id in 0..worker_count
            {
                scope.spawn(|| {
                    let mut buffers = WorkerIoBuffers::new();
                    while let Some(stream) = queue.pop()
                    {
                        queue.mark_worker_active();
                        http::serve_connection(
                            stream,
                            self,
                            config,
                            &mut buffers,
                            stop_signal,
                            || queue.is_saturated(),
                        );
                        queue.mark_worker_idle();
                    }
                });
            }

            while !stop_signal.load(Ordering::Relaxed)
            {
                match listener.accept()
                {
                    Ok((stream, _peer)) =>
                    {
                        if stream.set_nonblocking(false).is_err()
                        {
                            continue;
                        }
                        if !queue.push(stream)
                        {
                            // Queue saturated: drop connection gracefully instead of OOMing.
                            continue;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock =>
                    {
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(_) =>
                    {
                        continue;
                    }
                }
            }

            queue.close();
        });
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
