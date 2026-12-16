use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::str;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::config::ServerConfig;
use crate::request::Request;
use crate::response::Response;
use crate::routing::Router;

const INITIAL_READ_BUFFER_BYTES: usize = 8 * 1024;
const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_DRAIN_BODY_BYTES: usize = 1024 * 1024;
const INITIAL_WRITE_BUFFER_BYTES: usize = 8 * 1024;
const MAX_BATCHED_WRITE_BYTES: usize = 32 * 1024;
const READ_POLL_SLICE: Duration = Duration::from_millis(250);
const SATURATED_MAX_REQUESTS_PER_TURN: usize = 128;
const SATURATED_MAX_TURN_DURATION: Duration = Duration::from_millis(25);
const SATURATED_IDLE_EVICT_TIMEOUT: Duration = Duration::from_secs(1);

/// Per-worker reusable I/O and request buffers (eliminates per-request heap allocations).
pub(crate) struct WorkerIoBuffers
{
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
    request: Request,
    header_pool: Vec<(String, String)>,
}

impl WorkerIoBuffers
{
    pub(crate) fn new() -> WorkerIoBuffers
    {
        return WorkerIoBuffers {
            read_buf: vec![0; INITIAL_READ_BUFFER_BYTES],
            write_buf: Vec::with_capacity(INITIAL_WRITE_BUFFER_BYTES),
            request: Request::empty_reusable(),
            header_pool: Vec::with_capacity(16),
        };
    }
}

struct ParsedMeta
{
    header_start: usize,
    header_end: usize,
    method_start: usize,
    method_end: usize,
    path_start: usize,
    path_end: usize,
    client_keep_alive: bool,
    content_length: usize,
}

enum ReadStatus
{
    Ready(ParsedMeta),
    Closed,
}

/// Serves one TCP connection across multiple HTTP/1.1 Keep-Alive requests.
pub(crate) fn serve_connection<WaitingCheck>(
    mut stream: TcpStream,
    router: &Router,
    config: &ServerConfig,
    buffers: &mut WorkerIoBuffers,
    stop_signal: &AtomicBool,
    has_waiting_clients: WaitingCheck,
) where
    WaitingCheck: Fn() -> bool,
{
    // Disable Nagle's algorithm to avoid 40-200ms delayed-ACK stalls on Keep-Alive traffic.
    let _ = stream.set_nodelay(true);

    let poll_timeout = if config.keep_alive_timeout < READ_POLL_SLICE
    {
        config.keep_alive_timeout
    }
    else
    {
        READ_POLL_SLICE
    };
    if stream.set_read_timeout(Some(poll_timeout)).is_err()
    {
        return;
    }
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut read_pos: usize = 0;
    let mut write_pos: usize = 0;
    let mut requests_served: usize = 0;
    let conn_started = Instant::now();
    buffers.write_buf.clear();

    let needs_headers = router.needs_request_headers();

    loop
    {
        if stop_signal.load(Ordering::Relaxed)
        {
            break;
        }

        let parsed = match read_next_request(
            &mut stream,
            buffers,
            &mut read_pos,
            &mut write_pos,
            config.keep_alive_timeout,
            requests_served > 0,
            needs_headers,
            stop_signal,
            &has_waiting_clients,
        )
        {
            ReadStatus::Ready(meta) => meta,
            ReadStatus::Closed => break,
        };

        let response = if needs_headers
        {
            router.handle(&buffers.request)
        }
        else
        {
            let header_slice = &buffers.read_buf[parsed.header_start..parsed.header_end];
            let method = match str::from_utf8(&header_slice[parsed.method_start..parsed.method_end])
            {
                Ok(text) => text,
                Err(_) => break,
            };
            let path = match str::from_utf8(&header_slice[parsed.path_start..parsed.path_end])
            {
                Ok(text) => text,
                Err(_) => break,
            };
            let resp = router.handle_parts_fast(method, path);
            if config.log_requests
            {
                println!("{method} {path} -> {}", resp.status);
            }
            resp
        };

        read_pos = parsed.header_end;

        // Drain any fixed-length request body so the next Keep-Alive request stays aligned.
        if parsed.content_length > 0
        {
            if parsed.content_length > MAX_DRAIN_BODY_BYTES
            {
                break;
            }
            if !drain_body(
                &mut stream,
                buffers,
                &mut read_pos,
                &mut write_pos,
                parsed.content_length,
                config.keep_alive_timeout,
                stop_signal,
            )
            {
                break;
            }
        }

        if read_pos == write_pos
        {
            read_pos = 0;
            write_pos = 0;
        }

        requests_served += 1;

        if needs_headers && config.log_requests
        {
            println!(
                "{} {} -> {}",
                buffers.request.method, buffers.request.path, response.status
            );
        }

        // Under saturation (more clients than worker threads), rotate cleanly via an explicit
        // `Connection: close` response header after a bounded turn so queued clients never starve
        // and active Keep-Alive sockets are never closed unexpectedly mid-request.
        let saturated_turn_complete = (requests_served >= SATURATED_MAX_REQUESTS_PER_TURN
            || conn_started.elapsed() >= SATURATED_MAX_TURN_DURATION)
            && has_waiting_clients();

        let keep_alive = config.keep_alive
            && parsed.client_keep_alive
            && requests_served < config.max_keep_alive_requests
            && !stop_signal.load(Ordering::Relaxed)
            && !saturated_turn_complete;

        append_response(&mut buffers.write_buf, &response, keep_alive);

        let has_more_pipelined = keep_alive
            && read_pos < write_pos
            && buffers.write_buf.len() < MAX_BATCHED_WRITE_BYTES
            && find_header_end(&buffers.read_buf[read_pos..write_pos]).is_some();

        if !has_more_pipelined
        {
            let write_ok = stream.write_all(&buffers.write_buf).is_ok();
            buffers.write_buf.clear();
            if !write_ok
            {
                break;
            }
        }

        if !keep_alive
        {
            let _ = stream.shutdown(Shutdown::Write);
            break;
        }
    }

    if !buffers.write_buf.is_empty()
    {
        let _ = stream.write_all(&buffers.write_buf);
        buffers.write_buf.clear();
    }
}

#[allow(clippy::too_many_arguments)]
fn read_next_request<WaitingCheck>(
    stream: &mut TcpStream,
    buffers: &mut WorkerIoBuffers,
    read_pos: &mut usize,
    write_pos: &mut usize,
    idle_timeout: Duration,
    is_keep_alive_idle: bool,
    store_request: bool,
    stop_signal: &AtomicBool,
    has_waiting_clients: &WaitingCheck,
) -> ReadStatus
where
    WaitingCheck: Fn() -> bool,
{
    let mut wait_started = Instant::now();

    loop
    {
        if let Some(relative_end) = find_header_end(&buffers.read_buf[*read_pos..*write_pos])
        {
            let header_start = *read_pos;
            let header_end = header_start + relative_end;
            let header_bytes = &buffers.read_buf[header_start..header_end];
            match parse_http_headers(
                header_bytes,
                header_start,
                header_end,
                store_request,
                &mut buffers.request,
                &mut buffers.header_pool,
            )
            {
                Some(meta) => return ReadStatus::Ready(meta),
                None => return ReadStatus::Closed,
            }
        }

        // Compact buffered prefix before issuing another socket read.
        if *read_pos > 0
        {
            if *read_pos == *write_pos
            {
                *read_pos = 0;
                *write_pos = 0;
            }
            else if *write_pos == buffers.read_buf.len()
            {
                buffers.read_buf.copy_within(*read_pos..*write_pos, 0);
                *write_pos -= *read_pos;
                *read_pos = 0;
            }
        }

        if *write_pos == buffers.read_buf.len()
        {
            if buffers.read_buf.len() >= MAX_HEADER_BYTES
            {
                return ReadStatus::Closed;
            }
            let next_len = (buffers.read_buf.len() * 2).min(MAX_HEADER_BYTES);
            buffers.read_buf.resize(next_len, 0);
        }

        match stream.read(&mut buffers.read_buf[*write_pos..])
        {
            Ok(0) => return ReadStatus::Closed,
            Ok(bytes_read) =>
            {
                *write_pos += bytes_read;
                wait_started = Instant::now();
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                if stop_signal.load(Ordering::Relaxed)
                {
                    return ReadStatus::Closed;
                }
                if is_keep_alive_idle
                    && *read_pos == *write_pos
                    && wait_started.elapsed() >= SATURATED_IDLE_EVICT_TIMEOUT
                    && has_waiting_clients()
                {
                    return ReadStatus::Closed;
                }
                if wait_started.elapsed() >= idle_timeout
                {
                    return ReadStatus::Closed;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return ReadStatus::Closed,
        }
    }
}

fn drain_body(
    stream: &mut TcpStream,
    buffers: &mut WorkerIoBuffers,
    read_pos: &mut usize,
    write_pos: &mut usize,
    mut remaining_body: usize,
    timeout: Duration,
    stop_signal: &AtomicBool,
) -> bool
{
    let available = *write_pos - *read_pos;
    if available >= remaining_body
    {
        *read_pos += remaining_body;
        return true;
    }

    remaining_body -= available;
    *read_pos = 0;
    *write_pos = 0;

    let started = Instant::now();
    while remaining_body > 0
    {
        let chunk_len = remaining_body.min(buffers.read_buf.len());
        match stream.read(&mut buffers.read_buf[..chunk_len])
        {
            Ok(0) => return false,
            Ok(bytes_read) =>
            {
                remaining_body -= bytes_read;
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                if stop_signal.load(Ordering::Relaxed) || started.elapsed() >= timeout
                {
                    return false;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
    }

    return true;
}

fn find_header_end(bytes: &[u8]) -> Option<usize>
{
    if bytes.len() < 4
    {
        return None;
    }
    let limit = bytes.len() - 3;
    let mut index: usize = 0;
    while index < limit
    {
        if bytes[index] == b'\r'
            && bytes[index + 1] == b'\n'
            && bytes[index + 2] == b'\r'
            && bytes[index + 3] == b'\n'
        {
            return Some(index + 4);
        }
        index += 1;
    }
    return None;
}

fn parse_http_headers(
    header_bytes: &[u8],
    header_start: usize,
    header_end: usize,
    store_request: bool,
    request: &mut Request,
    header_pool: &mut Vec<(String, String)>,
) -> Option<ParsedMeta>
{
    let header_text = str::from_utf8(header_bytes).ok()?;
    let (request_line, rest) = header_text.split_once("\r\n")?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    let version = parts.next().unwrap_or("HTTP/1.1");

    let path = match target.split_once('?')
    {
        Some((path_only, _query)) => path_only,
        None => target,
    };

    let base_ptr = header_text.as_ptr() as usize;
    let method_start = (method.as_ptr() as usize) - base_ptr;
    let method_end = method_start + method.len();
    let path_start = (path.as_ptr() as usize) - base_ptr;
    let path_end = path_start + path.len();

    if store_request
    {
        request.reset_for_reuse(method, path, header_pool);
    }

    let mut client_keep_alive = !version.eq_ignore_ascii_case("HTTP/1.0");
    let mut content_length: usize = 0;

    for raw_line in rest.split("\r\n")
    {
        let line = raw_line.trim();
        if line.is_empty()
        {
            break;
        }
        if let Some((raw_name, raw_value)) = line.split_once(':')
        {
            let name = raw_name.trim();
            let value = raw_value.trim();

            if name.eq_ignore_ascii_case("connection")
            {
                if contains_ascii_token_ignore_case(value, "close")
                {
                    client_keep_alive = false;
                }
                else if contains_ascii_token_ignore_case(value, "keep-alive")
                {
                    client_keep_alive = true;
                }
            }
            else if name.eq_ignore_ascii_case("content-length")
                && let Ok(parsed_length) = value.parse::<usize>()
            {
                content_length = parsed_length;
            }

            if store_request
            {
                request.push_header_reusing(name, value, header_pool);
            }
        }
    }

    return Some(ParsedMeta {
        header_start,
        header_end,
        method_start,
        method_end,
        path_start,
        path_end,
        client_keep_alive,
        content_length,
    });
}

fn contains_ascii_token_ignore_case(header_value: &str, token: &str) -> bool
{
    for part in header_value.split(',')
    {
        if part.trim().eq_ignore_ascii_case(token)
        {
            return true;
        }
    }
    return false;
}

fn append_response(write_buf: &mut Vec<u8>, response: &Response, keep_alive: bool)
{
    let reason = match response.status
    {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        _ => "Internal Server Error",
    };

    write_buf.extend_from_slice(b"HTTP/1.1 ");
    push_usize_decimal(write_buf, usize::from(response.status));
    write_buf.push(b' ');
    write_buf.extend_from_slice(reason.as_bytes());
    write_buf.extend_from_slice(b"\r\nContent-Type: text/plain\r\nContent-Length: ");
    push_usize_decimal(write_buf, response.body.len());
    if keep_alive
    {
        write_buf.extend_from_slice(b"\r\nConnection: keep-alive\r\n\r\n");
    }
    else
    {
        write_buf.extend_from_slice(b"\r\nConnection: close\r\n\r\n");
    }
    write_buf.extend_from_slice(response.body.as_bytes());
}

fn push_usize_decimal(output: &mut Vec<u8>, mut value: usize)
{
    if value == 0
    {
        output.push(b'0');
        return;
    }
    let mut digits = [0u8; 20];
    let mut len: usize = 0;
    while value > 0
    {
        digits[len] = b'0' + (value % 10) as u8;
        value /= 10;
        len += 1;
    }
    let mut index = len;
    while index > 0
    {
        index -= 1;
        output.push(digits[index]);
    }
}
