use std::cell::RefCell;
use std::convert::Infallible;
use std::future::{self, Future};
use std::io;
use std::net::SocketAddr;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::Poll;

use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::header::{CONTENT_TYPE, HeaderValue};
use hyper::service::service_fn;
use hyper::{Request as HyperRequest, Response as HyperResponse, StatusCode};
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use hyper_util::server::conn::auto;
use hyper_util::server::graceful::GracefulShutdown;
use tokio::net::{TcpListener, TcpStream};
use tokio::time;

use crate::config::ServerConfig;
use crate::request::Request;
use crate::response::Response;
use crate::routing::SharedRouterState;

type HyperBody = Full<Bytes>;
type SharedConnectionBuilder = Arc<auto::Builder<TokioExecutor>>;

struct ReusableRequestBuffers
{
    request: Request,
    header_pool: Vec<(String, String)>,
}

impl ReusableRequestBuffers
{
    fn new() -> ReusableRequestBuffers
    {
        return ReusableRequestBuffers {
            request: Request::empty_reusable(),
            header_pool: Vec::with_capacity(16),
        };
    }
}

thread_local! {
    static THREAD_REQUEST_BUFFERS: RefCell<ReusableRequestBuffers> =
        RefCell::new(ReusableRequestBuffers::new());
}

pub(crate) async fn serve_listener<ShutdownSignal>(
    listener: TcpListener,
    router_state: SharedRouterState,
    config: ServerConfig,
    shutdown_signal: ShutdownSignal,
) where
    ShutdownSignal: Future<Output = ()>,
{
    let builder: SharedConnectionBuilder = Arc::new(build_connection_builder(&config));
    let graceful = GracefulShutdown::new();
    let log_requests = config.log_requests;

    let mut shutdown_signal = pin!(shutdown_signal);

    while let AcceptOrShutdown::Accepted(accepted) =
        accept_or_shutdown(&listener, &mut shutdown_signal).await
    {
        let (stream, _peer) = match accepted
        {
            Ok(connection) => connection,
            Err(_) => continue,
        };
        // Disable Nagle's algorithm to keep small HTTP responses low-latency.
        let _ = stream.set_nodelay(true);

        let io = TokioIo::new(stream);
        let conn_router = Arc::clone(&router_state);
        let conn_builder = Arc::clone(&builder);

        let service = service_fn(move |hyper_request: HyperRequest<Incoming>| {
            let response = dispatch_hyper_request(&conn_router, &hyper_request, log_requests);
            return future::ready(Ok::<HyperResponse<HyperBody>, Infallible>(
                to_hyper_response(response),
            ));
        });

        let connection = conn_builder.serve_connection(io, service).into_owned();
        let watched = graceful.watch(connection);

        tokio::spawn(async move {
            let _ = watched.await;
        });
    }

    let _ = time::timeout(config.graceful_shutdown_timeout, graceful.shutdown()).await;
}

enum AcceptOrShutdown
{
    Accepted(io::Result<(TcpStream, SocketAddr)>),
    Shutdown,
}

async fn accept_or_shutdown<ShutdownSignal>(
    listener: &TcpListener,
    shutdown_signal: &mut Pin<&mut ShutdownSignal>,
) -> AcceptOrShutdown
where
    ShutdownSignal: Future<Output = ()>,
{
    return future::poll_fn(|context| {
        if shutdown_signal.as_mut().poll(context).is_ready()
        {
            return Poll::Ready(AcceptOrShutdown::Shutdown);
        }
        match listener.poll_accept(context)
        {
            Poll::Ready(result) => return Poll::Ready(AcceptOrShutdown::Accepted(result)),
            Poll::Pending => return Poll::Pending,
        }
    })
    .await;
}

fn build_connection_builder(config: &ServerConfig) -> auto::Builder<TokioExecutor>
{
    let mut builder = if config.http2
    {
        auto::Builder::new(TokioExecutor::new())
    }
    else
    {
        auto::Builder::new(TokioExecutor::new()).http1_only()
    };

    builder
        .http1()
        .keep_alive(config.keep_alive)
        .timer(TokioTimer::new())
        .header_read_timeout(config.header_read_timeout)
        .writev(true);

    if config.http2
    {
        builder.http2().timer(TokioTimer::new());
    }

    return builder;
}

fn dispatch_hyper_request(
    router_state: &SharedRouterState,
    hyper_request: &HyperRequest<Incoming>,
    log_requests: bool,
) -> Response
{
    let method = hyper_request.method().as_str();
    let path = hyper_request.uri().path();

    let response = THREAD_REQUEST_BUFFERS.with(|cell| {
        if let Ok(mut buffers) = cell.try_borrow_mut()
        {
            populate_reusable_request(&mut buffers, method, path, hyper_request);
            return router_state.handle(&buffers.request);
        }

        // Re-entrant fallback: allocate a fresh Request instead of panicking.
        let mut fallback = Request::with_method(method, path);
        for (name, value) in hyper_request.headers()
        {
            if let Ok(value_str) = value.to_str()
            {
                fallback = fallback.with_header(name.as_str(), value_str);
            }
        }
        return router_state.handle(&fallback);
    });

    if log_requests
    {
        println!("{method} {path} -> {}", response.status);
    }

    return response;
}

fn populate_reusable_request(
    buffers: &mut ReusableRequestBuffers,
    method: &str,
    path: &str,
    hyper_request: &HyperRequest<Incoming>,
)
{
    let ReusableRequestBuffers {
        request,
        header_pool,
    } = buffers;
    request.reset_for_reuse(method, path, header_pool);

    for (name, value) in hyper_request.headers()
    {
        if let Ok(value_str) = value.to_str()
        {
            request.push_header_reusing(name.as_str(), value_str, header_pool);
        }
    }
}

fn to_hyper_response(response: Response) -> HyperResponse<HyperBody>
{
    let status = match StatusCode::from_u16(response.status)
    {
        Ok(valid_status) => valid_status,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };

    // Moving `String` directly into `Bytes` transfers ownership without copying bytes.
    let body = Full::new(Bytes::from(response.body));
    let mut hyper_response = HyperResponse::new(body);
    *hyper_response.status_mut() = status;
    hyper_response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    return hyper_response;
}
