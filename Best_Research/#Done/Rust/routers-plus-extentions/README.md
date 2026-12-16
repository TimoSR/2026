# `routers-plus-extentions` — Multi-Version Architecture Comparison

Three self-contained versions of the same Rust controller web application, plus a side-by-side benchmark harness.

The application layer (`src/main.rs`, `src/controllers/users/controller.rs`, `src/controllers/users/store.rs`, and `src/tests/`) is **byte-for-byte identical** across all three versions — only the internals of `router` change.

## Project Versions

| Folder | Crate Version | Dependencies | Transport & Internals |
|---|---|---|---|
| [`01-original/`](01-original/) | `0.1.0` | **0** (`std` only) | Untouched original project moved verbatim: single-threaded blocking accept loop, `Connection: close`, `println!` per request, `BufReader` + per-header `String` allocs, linear route scan (`Vec<&str>` per route), `HashMap<TypeId, Box<dyn Any>>` with SipHash. |
| [`02-std-optimized/`](02-std-optimized/) | `0.2.0` | **0** (`std` only) | Fixed multi-core worker thread pool (`std::thread::scope` + bounded queue + `ServerConfig`), HTTP/1.1 Keep-Alive + pipelined response batching + `TCP_NODELAY`, per-worker reusable read/write/`Request` buffers + zero-copy fast dispatch + inline error handling, zero-`format!` response writer, opt-in request logging, `HttpMethod` enum, segment-compressed radix tree + stack-allocated `CapturedParams`, identity `TypeIdHasher` + `Send + Sync` DI container, thin LTO (`codegen-units = 1`). |
| [`03-tokio-hyper/`](03-tokio-hyper/) | `0.3.0` | `tokio`, `hyper`, `hyper-util`, `http-body-util`, `bytes` | Thread-per-core pinned `current_thread` `tokio` + `LocalSet` runtimes (independent IOCP/epoll I/O driver per core, zero cross-core task stealing) + `hyper` 1.x (`auto::Builder` with HTTP/1.1 `pipeline_flush`, flattened writes, HTTP/2 multiplexing, graceful Ctrl+C shutdown + `serve_async` escape hatches) + same `HttpMethod` enum, segment-compressed radix tree, stack `CapturedParams`, zero-copy fast dispatch, inline error handling, identity `TypeIdHasher`, and thin LTO. |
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

### Extreme Results Snapshot (`run-004`, 500-Route Zipfian API, 20-core Windows, `--release`)

Immutable snapshots of every run are preserved under `benchmarks/results/history/` (`run-001-baseline` through `run-004`).

| Benchmark | `01-original` | `02-std-optimized` | `03-tokio-hyper` |
|---|---:|---:|---:|
| **In-Process 502 routes (1 core)** | 6,913 req/s (`144.7 µs`) | **4.59M req/s (`217.7 ns`, 665x)** | 4.36M req/s (`229.3 ns`, 631x) |
| **In-Process 1,002 routes (1 core)** | 3,498 req/s (`285.9 µs`) | **3.71M req/s (`269.2 ns`, 1,062x)** | 2.81M req/s (`355.3 ns`, 805x) |
| **In-Process 20M Zipfian (20 cores)** | n/a (`!Sync`) | 38.30M req/s (0.52s) | **39.21M req/s (0.51s)** |
| **Graph 1: Step Ramp-Up (1→256c)** | 879 avg/s (6,184 err) | **152,830 avg/s** (p99 394µs, **0 err**) | 142,578 avg/s (peak 198.5k/s, **0 err**) |
| **Graph 2: Flash Crowd (8→128→48→8c)** | 6 avg/s (10,905 err) | **172,299 avg/s** (p99 307µs, **0 err**) | 153,620 avg/s (peak 192.5k/s, **0 err**) |
| **Graph 3: Diurnal 24h Sine Wave (4→96→4c)** | 82 avg/s (12,923 err) | **193,553 avg/s** (1.94M reqs, p99 339µs) | 169,965 avg/s (1.70M reqs, **0 err**) |
| **Graph 4: Sawtooth Cron Bursts (4× 96→4c)** | 24 avg/s (9,984 err) | **191,416 avg/s** (p99 312µs, **0 err**) | 162,950 avg/s (peak 201.2k/s, **0 err**) |
| **Graph 5: Slowloris Attack (16c + 32 stalled)** | 1,790 avg/s (0/s during attack) | 110,063 avg/s (peak 210.6k/s, **0 err**) | **183,662 avg/s** (p99 **164µs**, **0 err**) |
| **1M Live TCP Keep-Alive (64c)** | 4,346 req/s (~230s est) | **217,777 req/s** (4.60s, p99 379µs, **0 err**) | 190,717 req/s (5.26s, peak 197.8k/s, **0 err**) |
| **2M Live TCP Pipelined (depth 16, 64c)** | n/a (`Connection: close`) | **2,830,280 req/s** (0.71s, peak 2.91M/s, p99 **28µs**, **0 err**) | **1,965,985 req/s** (1.02s, peak 2.00M/s, p99 157µs, **0 err**) |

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
