use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::request::Request;
use crate::response::Response;

// Reads "GET /users/0 HTTP/1.1" plus headers from the socket.
pub(crate) fn read_request(stream: &TcpStream) -> Option<Request>
{
    // Give up on clients that connect but send nothing, so they cannot block the server.
    if stream.set_read_timeout(Some(Duration::from_secs(5))).is_err()
    {
        return None;
    }
    let mut reader = BufReader::new(stream);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err()
    {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    let path = match target.split_once('?')
    {
        Some((path, _query)) => path,
        None => target,
    };

    let mut request = Request::with_method(method, path);

    // Read headers up to the blank line that terminates them.
    loop
    {
        let mut header_line = String::new();
        match reader.read_line(&mut header_line)
        {
            Ok(0) => break,
            Ok(_) =>
            {
                let trimmed = header_line.trim();
                if trimmed.is_empty()
                {
                    break;
                }
                if let Some((name, value)) = trimmed.split_once(':')
                {
                    request = request.with_header(name.trim(), value.trim());
                }
            }
            Err(_) => return None,
        }
    }

    return Some(request);
}

pub(crate) fn write_response(stream: &mut TcpStream, response: &Response)
{
    let reason = match response.status
    {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        _ => "Internal Server Error",
    };
    let http_text = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        response.status,
        reason,
        response.body.len(),
        response.body,
    );
    if let Err(error) = stream.write_all(http_text.as_bytes())
    {
        eprintln!("could not write the response: {error}");
    }
}
