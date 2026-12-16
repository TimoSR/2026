use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::{HttpMethod, Request, Response, Router, ServerConfig, Services, StandardMethod};

type SharedStopSignal = Arc<AtomicBool>;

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

    // Backtracks from static "active" branch into `{id}` when trailing segment differs.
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

    // >8 path parameters spill cleanly past the inline stack buffer.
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

    // Both have 2 static segments; the earlier-registered route wins the tie.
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
fn supports_http_keep_alive_body_draining_and_stalled_client_isolation()
{
    let listener = match TcpListener::bind("127.0.0.1:0")
    {
        Ok(listener) => listener,
        Err(error) => panic!("could not bind ephemeral port: {error}"),
    };
    let address = match listener.local_addr()
    {
        Ok(addr) => addr,
        Err(error) => panic!("could not read local_addr: {error}"),
    };
    if let Err(error) = listener.set_nonblocking(true)
    {
        panic!("could not set nonblocking: {error}");
    }

    let stop_signal: SharedStopSignal = Arc::new(AtomicBool::new(false));
    let server_stop = Arc::clone(&stop_signal);

    let server_thread = thread::spawn(move || {
        let router = Router::default()
            .route_method("GET", "/users/{id}", ok_param)
            .route_method("POST", "/submit", ok_post);
        let mut config = ServerConfig::new(&address.to_string());
        config.worker_threads = 4;
        config.keep_alive_timeout = Duration::from_secs(2);
        router.serve_listener(&listener, &config, &server_stop);
    });

    // Open a stalled client that connects and sends nothing.
    let _stalled = match TcpStream::connect(address)
    {
        Ok(stream) => stream,
        Err(error) => panic!("stalled client connect failed: {error}"),
    };

    // Fast client must still complete Keep-Alive requests immediately despite stalled client.
    let started = Instant::now();
    let mut fast = match TcpStream::connect(address)
    {
        Ok(stream) => stream,
        Err(error) => panic!("fast client connect failed: {error}"),
    };
    let _ = fast.set_read_timeout(Some(Duration::from_secs(2)));

    // 1. First Keep-Alive GET.
    assert!(
        fast.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .is_ok()
    );
    let resp1 = read_single_http_response(&mut fast);
    assert!(resp1.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp1.contains("Connection: keep-alive"));
    assert!(resp1.ends_with("\r\n\r\nok"));

    // 2. POST with body on the SAME socket, verifying body draining preserves framing.
    assert!(
        fast.write_all(
            b"POST /submit HTTP/1.1\r\nHost: localhost\r\nContent-Length: 11\r\n\r\nhello=world"
        )
        .is_ok()
    );
    let resp2 = read_single_http_response(&mut fast);
    assert!(resp2.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp2.ends_with("\r\n\r\nposted"));

    // 3. Parameterized GET on the SAME socket with `Connection: close`.
    assert!(
        fast.write_all(b"GET /users/42 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .is_ok()
    );
    let resp3 = read_single_http_response(&mut fast);
    assert!(resp3.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp3.contains("Connection: close"));
    assert!(resp3.ends_with("\r\n\r\n42"));

    assert!(
        started.elapsed() < Duration::from_secs(1),
        "stalled client should not block fast Keep-Alive requests"
    );

    stop_signal.store(true, Ordering::Relaxed);
    drop(_stalled);
    let _ = server_thread.join();
}
