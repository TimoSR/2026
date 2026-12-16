# `routers-plus-extentions` — Multi-Version Architecture Comparison

Three self-contained versions of the same Rust controller web application, plus a side-by-side benchmark harness.

The application layer (`src/main.rs`, `src/controllers/users/controller.rs`, `src/controllers/users/store.rs`, and `src/tests/`) is **byte-for-byte identical** across all three versions — only the internals of `router` change.

## Project Versions

| Folder | Crate Version | Dependencies | Transport & Internals |
|---|---|---|---|
| [`01-original/`](01-original/) | `0.1.0` | **0** (`std` only) | Untouched original project moved verbatim: single-threaded blocking accept loop, `Connection: close`, `println!` per request, `BufReader` + per-header `String` allocs, linear route scan (`Vec<&str>` per route), `HashMap<TypeId, Box<dyn Any>>` with SipHash. |
| [`02-std-optimized/`](02-std-optimized/) | `0.2.0` | **0** (`std` only) | Fixed multi-core worker thread pool (`std::thread::scope` + bounded queue + `ServerConfig`), HTTP/1.1 Keep-Alive + `TCP_NODELAY`, per-worker reusable read/write/`Request` buffers (zero steady-state HTTP I/O allocs), zero-`format!` response writer, opt-in request logging, `HttpMethod` enum, segment-compressed radix tree + stack-allocated `CapturedParams`, identity `TypeIdHasher` + `Send + Sync` DI container. |
| [`03-tokio-hyper/`](03-tokio-hyper/) | `0.3.0` | `tokio`, `hyper`, `hyper-util`, `http-body-util`, `bytes` | Multi-core async `tokio` runtime + `hyper` 1.x (`auto::Builder` supporting HTTP/1.1 Keep-Alive and HTTP/2 multiplexing + graceful Ctrl+C shutdown + `serve_async` escape hatches) combined with the same `HttpMethod` enum, segment-compressed radix tree, stack `CapturedParams`, identity `TypeIdHasher`, and thread-local `Request` buffer reuse. |
| [`benchmarks/`](benchmarks/) | `0.1.0` | Workspace path deps | Standalone benchmark runner measuring both in-process `Router::handle` scaling (6 / 102 / 502 routes) and live loopback TCP throughput + stalled-client isolation against the unmodified release binaries. |

## Measured Results (20-core Windows, `--release`)

### Part 1 — In-Process `Router::handle` (DI + typed param + default middlewares)

| Routes | `01-original` | `02-std-optimized` | `03-tokio-hyper` |
|---:|---:|---:|---:|
| **6** | 3,241 ns/req (309k req/s) | **285 ns/req** (3.51M req/s, **11.4x**) | **303 ns/req** (3.30M req/s, **10.7x**) |
| **102** | 55,178 ns/req (18k req/s) | **326 ns/req** (3.07M req/s, **169x**) | **333 ns/req** (3.00M req/s, **166x**) |
| **502** | 274,464 ns/req (3.6k req/s) | **340 ns/req** (2.94M req/s, **807x**) | **373 ns/req** (2.68M req/s, **735x**) |

### Part 2 — Live Loopback HTTP (`127.0.0.1:3000`, unmodified `src/main.rs`)

| Version | 16-client req/s | Speedup | 64-client req/s | Stalled-client latency |
|---|---:|---:|---:|---:|
| `01-original` | 10,229 | 1.0x | n/a (`Connection: close`) | 4,972.85 ms |
| `02-std-optimized` | **214,809** | **21.0x** | **217,661** | **1.17 ms** |
| `03-tokio-hyper` | **89,106** | **8.7x** | **110,981** | **0.58 ms** |

**Takeaway:**
- `02-std-optimized` keeps **zero external dependencies** and ~1–3s clean builds while delivering **21x** higher loopback throughput at moderate concurrency (`<= worker_threads`) because each active client gets a dedicated thread with reusable buffers and zero HTTP/2 sniffing or async scheduling overhead.
- `03-tokio-hyper` trades a bit of single-socket overhead for **full RFC HTTP/1.1 + HTTP/2 multiplexing**, **non-blocking IOCP/epoll I/O** that scales cleanly to thousands of concurrent idle or slow connections on 1 thread per CPU core, and async `serve_async` / `serve_with_config_async` escape hatches.

## Extreme Benchmarks (Known Traffic Graphs & Multi-Million Scale)

See [`benchmarks/README.md`](benchmarks/README.md) for full documentation of all modes, traffic profiles, standalone `--serve` usage, port/Windows `TIME_WAIT` notes, and the exported JSON schema.

Run the extreme suite (~73.7M total requests across 5 known traffic graphs, 1M Keep-Alive, 2M pipelined HTTP/1.1 bursts, and 56M+ in-process dispatch; exports 250ms bucket JSON to `benchmarks/results/extreme_metrics.json`):

```powershell
Set-Location benchmarks; cargo run --release            # Extreme traffic graphs & millions
Set-Location benchmarks; cargo run --release -- standard # Quick dispatch + unmodified main.rs TCP
Set-Location benchmarks; cargo run --release -- all      # Both suites
```

### Extreme Results Snapshot (500-Route Zipfian API, 20-core Windows, `--release`)

| Benchmark | `01-original` | `02-std-optimized` | `03-tokio-hyper` |
|---|---:|---:|---:|
| **In-Process 1,002 routes (1 core)** | 3,489 req/s (`286.6 µs`) | 3.28M req/s (**941x**) | **3.65M req/s (1,045x)** |
| **In-Process 20M Zipfian (20 cores)** | n/a (`!Sync`) | **39.12M req/s (0.51s)** | 38.10M req/s (0.52s) |
| **Graph 1: Step Ramp-Up (1→256c)** | 874 avg/s (4,252 err) | **149,943 avg/s** (p99 370µs) | 82,410 avg/s (**0 err**) |
| **Graph 2: Flash Crowd (8→128→48→8c)** | 70 avg/s (10,135 err) | **173,935 avg/s** (p99 384µs, **0 err**) | 95,785 avg/s (**0 err**) |
| **Graph 3: Diurnal 24h Sine Wave (4→96→4c)** | 49 avg/s (12,686 err) | **192,204 avg/s** (1.92M reqs) | 100,931 avg/s (1.01M reqs, **0 err**) |
| **Graph 4: Sawtooth Cron Bursts (4× 96→4c)** | 94 avg/s (9,818 err) | **185,077 avg/s** (**0 err**) | 98,905 avg/s (**0 err**) |
| **Graph 5: Slowloris Attack (16c + 32 stalled)** | 1,892 avg/s (0/s during attack) | **209,287 avg/s** (p99 125µs, **0 err**) | 92,480 avg/s (p99 331µs, **0 err**) |
| **1M Live TCP Keep-Alive (64c)** | 4,021 req/s (~249s est) | **221,406 req/s** (4.53s, **0 err**) | 113,854 req/s (8.82s, **0 err**) |
| **2M Live TCP Pipelined (depth 16, 64c)** | n/a (`Connection: close`) | **436,070 req/s** (4.60s, peak 444.8k/s, **0 err**) | 343,491 req/s (5.83s, **p99 423µs**, **0 err**) |

## Commands

Run tests in any version:

```powershell
Set-Location 01-original; cargo test --workspace
Set-Location 02-std-optimized; cargo test --workspace; cargo clippy --workspace --all-targets
Set-Location 03-tokio-hyper; cargo test --workspace; cargo clippy --workspace --all-targets
```

Format only a specific workspace (avoid running `cargo fmt --all` inside `benchmarks/` so `01-original/` stays untouched):

```powershell
Set-Location 02-std-optimized; cargo +nightly fmt --all
Set-Location 03-tokio-hyper; cargo +nightly fmt --all
Set-Location benchmarks; cargo +nightly fmt -p router-benchmarks
```
