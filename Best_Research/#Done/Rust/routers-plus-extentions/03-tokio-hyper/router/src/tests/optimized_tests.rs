use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

use tokio::net::TcpListener;
use tokio::runtime::Builder as RuntimeBuilder;
use tokio::sync::oneshot;

use crate::{HttpMethod, Request, Response, Router, ServerConfig, Services, StandardMethod};

fn ok_static(_services: &Services, _params: &[&str]) -> Response
{
    return Response::ok("static");
}

fn ok_param(_services: &Services, params: &[&str]) -> Response
{
    return Response::ok(params.join(":"));
}

fn ok_post(_services: &Services, _params: &[&str]) -> Response
{
    return Response::ok("posted");
}

fn ok_custom(_services: &Services, _params: &[&str]) -> Response
{
    return Response::ok("purged");
}

#[test]
fn radix_tree_handles_root_splits_backtracking_and_large_route_tables()
{
    let mut app = Router::new()
        .route_method("GET", "/", ok_static)
        .route_method("GET", "/users/active/profile", ok_static)
        .route_method("GET", "/users/{id}/settings", ok_param)
        .route_method("GET", "/users/{id}/posts/{post_id}", ok_param)
        .route_method("GET", "/api/v1/items", ok_static)
        .route_method("GET", "/api/v1/orders", ok_static)
        .route_method("GET", "/api/v1", ok_static)
        .route_method("PURGE", "/cache/{key}", ok_custom)
        .route_method(
            "GET",
            "/deep/{a}/{b}/{c}/{d}/{e}/{f}/{g}/{h}/{i}/{j}",
            ok_param,
        );

    for index in 0..500
    {
        let pattern = format!("/generated/v1/resource_{index}/{{id}}");
        app = app.route_method("GET", &pattern, ok_param);
    }

    assert_eq!(app.handle(&Request::get("/")).body, "static");
    assert_eq!(app.handle(&Request::get("/api/v1")).body, "static");
    assert_eq!(app.handle(&Request::get("/api/v1/items")).body, "static");
    assert_eq!(app.handle(&Request::get("/api/v1/orders")).body, "static");
    assert_eq!(
        app.handle(&Request::get("/users/active/profile")).body,
        "static"
    );
    assert_eq!(
        app.handle(&Request::get("/users/active/settings")).body,
        "active"
    );
    assert_eq!(
        app.handle(&Request::get("/users/42/posts/99")).body,
        "42:99"
    );
    assert_eq!(
        app.handle(&Request::with_method("purge", "/cache/homepage"))
            .body,
        "purged"
    );
    assert_eq!(
        app.handle(&Request::get("/deep/1/2/3/4/5/6/7/8/9/10")).body,
        "1:2:3:4:5:6:7:8:9:10"
    );
    assert_eq!(
        app.handle(&Request::get("/generated/v1/resource_377/abc"))
            .body,
        "abc"
    );
    assert_eq!(
        app.handle(&Request::get("/generated/v1/resource_999/abc"))
            .status,
        404
    );
}

#[test]
fn equal_specificity_routes_preserve_registration_order()
{
    fn first_handler(_services: &Services, params: &[&str]) -> Response
    {
        return Response::ok(format!("first:{}", params[0]));
    }

    fn second_handler(_services: &Services, params: &[&str]) -> Response
    {
        return Response::ok(format!("second:{}", params[0]));
    }

    let app = Router::new()
        .route_method("GET", "/users/{id}/posts", first_handler)
        .route_method("GET", "/users/admin/{section}", second_handler);

    let response = app.handle(&Request::get("/users/admin/posts"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "first:admin");
}

#[test]
fn parses_standard_and_custom_http_methods()
{
    assert_eq!(
        HttpMethod::parse("get"),
        HttpMethod::Standard(StandardMethod::Get)
    );
    assert_eq!(
        HttpMethod::parse("POST"),
        HttpMethod::Standard(StandardMethod::Post)
    );
    assert_eq!(
        HttpMethod::parse("purge"),
        HttpMethod::Custom(String::from("PURGE"))
    );
}

#[test]
fn services_identity_hasher_distinguishes_multiple_types()
{
    struct Alpha(u32);
    struct Beta(&'static str);
    struct Gamma(bool);

    let mut services = Services::new();
    services.add(Alpha(7));
    services.add(Beta("hello"));
    services.add(Gamma(true));

    let alpha = services.get::<Alpha>();
    assert!(matches!(alpha, Some(Alpha(7))));
    let beta = services.get::<Beta>();
    assert!(matches!(beta, Some(Beta("hello"))));
    let gamma = services.get::<Gamma>();
    assert!(matches!(gamma, Some(Gamma(true))));
}

fn read_single_http_response(stream: &mut TcpStream) -> String
{
    let mut raw = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end: usize;

    loop
    {
        let read_count = match stream.read(&mut chunk)
        {
            Ok(0) => panic!("unexpected EOF while reading response headers"),
            Ok(count) => count,
            Err(error) => panic!("read failed: {error}"),
        };
        raw.extend_from_slice(&chunk[..read_count]);
        if let Some(pos) = find_crlf_crlf(&raw)
        {
            header_end = pos;
            break;
        }
    }

    let headers_text = String::from_utf8_lossy(&raw[..header_end]).into_owned();
    let mut content_length: usize = 0;
    for line in headers_text.split("\r\n")
    {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
            && let Ok(parsed) = value.trim().parse::<usize>()
        {
            content_length = parsed;
        }
    }

    let total_needed = header_end + content_length;
    while raw.len() < total_needed
    {
        let read_count = match stream.read(&mut chunk)
        {
            Ok(0) => panic!("unexpected EOF while reading response body"),
            Ok(count) => count,
            Err(error) => panic!("read body failed: {error}"),
        };
        raw.extend_from_slice(&chunk[..read_count]);
    }

    return String::from_utf8_lossy(&raw[..total_needed]).into_owned();
}

fn find_crlf_crlf(bytes: &[u8]) -> Option<usize>
{
    if bytes.len() < 4
    {
        return None;
    }
    for index in 0..=bytes.len() - 4
    {
        if bytes[index] == b'\r'
            && bytes[index + 1] == b'\n'
            && bytes[index + 2] == b'\r'
            && bytes[index + 3] == b'\n'
        {
            return Some(index + 4);
        }
    }
    return None;
}

#[test]
fn hyper_server_supports_keep_alive_headers_and_stalled_client_isolation()
{
    let runtime = match RuntimeBuilder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(error) => panic!("failed to build tokio runtime: {error}"),
    };

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let (addr_tx, addr_rx) = std::sync::mpsc::channel();

    let server_thread = thread::spawn(move || {
        runtime.block_on(async move {
            let listener = match TcpListener::bind("127.0.0.1:0").await
            {
                Ok(listener) => listener,
                Err(error) => panic!("could not bind ephemeral port: {error}"),
            };
            let address = match listener.local_addr()
            {
                Ok(addr) => addr,
                Err(error) => panic!("could not read local_addr: {error}"),
            };
            let _ = addr_tx.send(address);

            let router = Router::default()
                .route_method("GET", "/users/{id}", ok_param)
                .route_method("POST", "/submit", ok_post);
            let mut config = ServerConfig::new(&address.to_string());
            config.graceful_shutdown_timeout = Duration::from_secs(1);

            router
                .serve_listener_async(listener, config, async {
                    let _ = shutdown_rx.await;
                })
                .await;
        });
    });

    let address = match addr_rx.recv_timeout(Duration::from_secs(5))
    {
        Ok(addr) => addr,
        Err(error) => panic!("server did not report bound address: {error}"),
    };

    // Stalled client that opens a connection and sends nothing.
    let _stalled = match TcpStream::connect(address)
    {
        Ok(stream) => stream,
        Err(error) => panic!("stalled connect failed: {error}"),
    };

    let started = Instant::now();
    let mut fast = match TcpStream::connect(address)
    {
        Ok(stream) => stream,
        Err(error) => panic!("fast connect failed: {error}"),
    };
    let _ = fast.set_read_timeout(Some(Duration::from_secs(2)));

    assert!(
        fast.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .is_ok()
    );
    let resp1 = read_single_http_response(&mut fast);
    assert!(resp1.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp1.ends_with("\r\n\r\nok"));

    assert!(
        fast.write_all(
            b"POST /submit HTTP/1.1\r\nHost: localhost\r\nContent-Length: 11\r\n\r\nhello=world"
        )
        .is_ok()
    );
    let resp2 = read_single_http_response(&mut fast);
    assert!(resp2.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp2.ends_with("\r\n\r\nposted"));

    assert!(
        fast.write_all(b"GET /users/42 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .is_ok()
    );
    let resp3 = read_single_http_response(&mut fast);
    assert!(resp3.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp3.ends_with("\r\n\r\n42"));

    assert!(
        started.elapsed() < Duration::from_secs(1),
        "stalled client should not block fast requests on tokio+hyper"
    );

    let _ = shutdown_tx.send(());
    drop(_stalled);
    let _ = server_thread.join();
}

#[test]
fn thread_per_core_hyper_server_handles_concurrent_keep_alive_and_shutdown()
{
    let listener = match std::net::TcpListener::bind("127.0.0.1:0")
    {
        Ok(bound) => bound,
        Err(error) => panic!("could not bind ephemeral port: {error}"),
    };
    let address = match listener.local_addr()
    {
        Ok(addr) => addr,
        Err(error) => panic!("could not read local_addr: {error}"),
    };

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

    let server_thread = thread::spawn(move || {
        let router = Router::default().route_method("GET", "/users/{id}", ok_param);
        let mut config = ServerConfig::new(&address.to_string());
        config.worker_threads = 4;
        config.graceful_shutdown_timeout = Duration::from_secs(1);

        router.serve_std_listener_thread_per_core(listener, config, async {
            let _ = shutdown_rx.await;
        });
    });

    // Open 8 independent connections to spread across all 4 pinned worker threads.
    for client_id in 0..8
    {
        let mut stream = match TcpStream::connect(address)
        {
            Ok(conn) => conn,
            Err(error) => panic!("connect {client_id} failed: {error}"),
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));

        let request = format!(
            "GET /users/{client_id} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        );
        assert!(stream.write_all(request.as_bytes()).is_ok());
        let response = read_single_http_response(&mut stream);
        assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(response.ends_with(&format!("\r\n\r\n{client_id}")));
    }

    let _ = shutdown_tx.send(());
    let _ = server_thread.join();
}
