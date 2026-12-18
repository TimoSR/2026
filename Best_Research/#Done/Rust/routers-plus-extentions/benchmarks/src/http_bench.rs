use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::os_process;

type SharedStopFlag = Arc<AtomicBool>;
type SharedCounter = Arc<AtomicUsize>;

const SERVER_ADDR: &str = "127.0.0.1:3000";
const REQUEST_USERS_0: &[u8] = b"GET /users/0 HTTP/1.1\r\nHost: 127.0.0.1:3000\r\n\r\n";
const REQUEST_HEALTH: &[u8] = b"GET /health HTTP/1.1\r\nHost: 127.0.0.1:3000\r\n\r\n";

struct VersionSpec
{
    name: &'static str,
    folder: &'static str,
    run_64_clients: bool,
    run_duration: Duration,
}

struct LiveBenchReport
{
    name: &'static str,
    rps_16: f64,
    rps_64: Option<f64>,
    stalled_latency_ms: f64,
}

struct RunningServer
{
    child: Child,
}

impl Drop for RunningServer
{
    fn drop(&mut self)
    {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn run_live_http_benchmarks()
{
    println!("=========================================================================");
    println!("PART 2: Live HTTP over Loopback TCP (unmodified src/main.rs binaries)");
    println!("=========================================================================");

    let root_dir = workspace_root();
    // Run Keep-Alive versions first so `01-original`'s `Connection: close` does not
    // exhaust OS ephemeral ports in `TIME_WAIT` before the optimized versions run.
    let versions = [
        VersionSpec {
            name: "03-tokio-hyper",
            folder: "03-tokio-hyper",
            run_64_clients: true,
            run_duration: Duration::from_secs(2),
        },
        VersionSpec {
            name: "02-std-optimized",
            folder: "02-std-optimized",
            run_64_clients: true,
            run_duration: Duration::from_secs(2),
        },
        VersionSpec {
            name: "01-original",
            folder: "01-original",
            run_64_clients: false,
            run_duration: Duration::from_secs(1),
        },
    ];

    println!("Building release binaries for all versions...");
    for version in &versions
    {
        let dir = root_dir.join(version.folder);
        if !build_release_binary(&dir)
        {
            eprintln!("failed to build release binary for {}", version.name);
            return;
        }
    }

    let mut reports: Vec<LiveBenchReport> = Vec::new();
    for version in &versions
    {
        let binary_path = release_binary_path(&root_dir.join(version.folder));
        let Some(server) = start_server(&binary_path)
        else
        {
            eprintln!("failed to start {}", version.name);
            return;
        };

        let rps_16 = measure_http_throughput(16, version.run_duration);
        let rps_64 = if version.run_64_clients
        {
            Some(measure_http_throughput(64, version.run_duration))
        }
        else
        {
            None
        };
        let stalled_latency_ms = measure_stalled_client_impact();

        drop(server);
        wait_until_port_closed();

        reports.push(LiveBenchReport {
            name: version.name,
            rps_16,
            rps_64,
            stalled_latency_ms,
        });
    }

    // Print in version order (`01-original`, `02-std-optimized`, `03-tokio-hyper`).
    reports.reverse();

    println!();
    println!(
        "{:<18} {:>16} {:>10} {:>16} {:>18}",
        "Version", "16-client req/s", "Speedup", "64-client req/s", "Stalled-client ms"
    );
    println!("{}", "-".repeat(82));

    let baseline_rps = if reports.is_empty()
    {
        1.0
    }
    else
    {
        reports[0].rps_16.max(1.0)
    };

    for report in &reports
    {
        let speedup = report.rps_16 / baseline_rps;
        let col_64 = match report.rps_64
        {
            Some(value) => format!("{value:.0}"),
            None => String::from("n/a (close)"),
        };
        println!(
            "{:<18} {:>16.0} {:>9.1}x {:>16} {:>17.2}",
            report.name, report.rps_16, speedup, col_64, report.stalled_latency_ms
        );
    }
    println!("{}", "-".repeat(82));
}

fn workspace_root() -> PathBuf
{
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    match manifest_dir.parent()
    {
        Some(parent) => return parent.to_path_buf(),
        None => return manifest_dir,
    }
}

fn build_release_binary(project_dir: &Path) -> bool
{
    let status = Command::new("cargo")
        .args(["build", "--release", "--quiet"])
        .current_dir(project_dir)
        .status();
    match status
    {
        Ok(exit) => return exit.success(),
        Err(_) => return false,
    }
}

fn release_binary_path(project_dir: &Path) -> PathBuf
{
    let binary_name = if cfg!(windows)
    {
        "routers-plus-extentions.exe"
    }
    else
    {
        "routers-plus-extentions"
    };
    return project_dir.join("target").join("release").join(binary_name);
}

fn start_server(binary_path: &Path) -> Option<RunningServer>
{
    let child = Command::new(binary_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // The version's own binary does not opt out of power throttling itself, and the setting is
    // not inherited, so the harness applies it. A refusal only means the server may be throttled.
    let _ = os_process::exempt_child_from_power_throttling(&child);
    let server = RunningServer { child };

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline
    {
        if let Ok(mut stream) = TcpStream::connect(SERVER_ADDR)
        {
            let _ = stream.set_nodelay(true);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            if stream.write_all(REQUEST_HEALTH).is_ok()
                && read_http_response(&mut stream, &mut Vec::with_capacity(512)).is_some()
            {
                return Some(server);
            }
        }
        thread::sleep(Duration::from_millis(20));
    }

    return None;
}

fn wait_until_port_closed()
{
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline
    {
        if TcpStream::connect(SERVER_ADDR).is_err()
        {
            thread::sleep(Duration::from_millis(50));
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn measure_http_throughput(concurrency: usize, duration: Duration) -> f64
{
    let stop_flag: SharedStopFlag = Arc::new(AtomicBool::new(false));
    let completed: SharedCounter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(concurrency);

    let started = Instant::now();
    for _ in 0..concurrency
    {
        let worker_stop = Arc::clone(&stop_flag);
        let worker_count = Arc::clone(&completed);
        handles.push(thread::spawn(move || {
            run_client_worker(&worker_stop, &worker_count);
        }));
    }

    thread::sleep(duration);
    stop_flag.store(true, Ordering::Relaxed);

    for handle in handles
    {
        let _ = handle.join();
    }

    let elapsed = started.elapsed().as_secs_f64();
    let total = completed.load(Ordering::Relaxed) as f64;
    return total / elapsed;
}

fn run_client_worker(stop_flag: &AtomicBool, completed: &AtomicUsize)
{
    let mut read_buf = Vec::with_capacity(1024);
    let mut connection: Option<TcpStream> = None;
    let mut local_count: usize = 0;

    while !stop_flag.load(Ordering::Relaxed)
    {
        let stream = match &mut connection
        {
            Some(existing) => existing,
            None =>
            {
                let Ok(new_stream) = TcpStream::connect(SERVER_ADDR)
                else
                {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                };
                let _ = new_stream.set_nodelay(true);
                let _ = new_stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = new_stream.set_write_timeout(Some(Duration::from_secs(2)));
                connection = Some(new_stream);
                match &mut connection
                {
                    Some(created) => created,
                    None => continue,
                }
            }
        };

        if stream.write_all(REQUEST_USERS_0).is_err()
        {
            connection = None;
            continue;
        }

        match read_http_response(stream, &mut read_buf)
        {
            Some(keep_alive) =>
            {
                local_count += 1;
                if !keep_alive
                {
                    connection = None;
                }
            }
            None =>
            {
                connection = None;
            }
        }
    }

    completed.fetch_add(local_count, Ordering::Relaxed);
}

fn measure_stalled_client_impact() -> f64
{
    let stalled = match TcpStream::connect(SERVER_ADDR)
    {
        Ok(stream) => stream,
        Err(_) => return -1.0,
    };

    // Give the server's accept loop a moment to pick up the stalled socket first.
    thread::sleep(Duration::from_millis(50));

    let started = Instant::now();
    let Ok(mut fast) = TcpStream::connect(SERVER_ADDR)
    else
    {
        drop(stalled);
        return -1.0;
    };
    let _ = fast.set_nodelay(true);
    let _ = fast.set_read_timeout(Some(Duration::from_secs(8)));

    let mut read_buf = Vec::with_capacity(512);
    if fast.write_all(REQUEST_HEALTH).is_err()
        || read_http_response(&mut fast, &mut read_buf).is_none()
    {
        drop(stalled);
        return -1.0;
    }

    let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;
    drop(stalled);
    return elapsed_ms;
}

/// Reads one HTTP/1.x response and returns `Some(keep_alive)` on success.
fn read_http_response(stream: &mut TcpStream, buffer: &mut Vec<u8>) -> Option<bool>
{
    buffer.clear();
    let mut chunk = [0u8; 1024];
    let header_end: usize;

    loop
    {
        let bytes_read = match stream.read(&mut chunk)
        {
            Ok(0) => return None,
            Ok(count) => count,
            Err(_) => return None,
        };
        buffer.extend_from_slice(&chunk[..bytes_read]);
        if let Some(pos) = find_crlf_crlf(buffer)
        {
            header_end = pos;
            break;
        }
        if buffer.len() > 64 * 1024
        {
            return None;
        }
    }

    let headers_text = std::str::from_utf8(&buffer[..header_end]).ok()?;
    let mut content_length: usize = 0;
    let mut keep_alive = true;

    for line in headers_text.split("\r\n")
    {
        if let Some((name, value)) = line.split_once(':')
        {
            let trimmed_name = name.trim();
            let trimmed_value = value.trim();
            if trimmed_name.eq_ignore_ascii_case("content-length")
                && let Ok(parsed) = trimmed_value.parse::<usize>()
            {
                content_length = parsed;
            }
            else if trimmed_name.eq_ignore_ascii_case("connection")
                && trimmed_value.eq_ignore_ascii_case("close")
            {
                keep_alive = false;
            }
        }
    }

    let total_needed = header_end + content_length;
    while buffer.len() < total_needed
    {
        let bytes_read = match stream.read(&mut chunk)
        {
            Ok(0) => return None,
            Ok(count) => count,
            Err(_) => return None,
        };
        buffer.extend_from_slice(&chunk[..bytes_read]);
    }

    return Some(keep_alive);
}

fn find_crlf_crlf(bytes: &[u8]) -> Option<usize>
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
