# `routers-plus-extentions` — Multi-Version Architecture Comparison

Three self-contained versions of the same Rust controller web application, plus a side-by-side benchmark harness.

The application layer (`src/main.rs`, `src/controllers/users/controller.rs`, `src/controllers/users/store.rs`, and `src/tests/`) is **byte-for-byte identical** across all three versions — only the internals of `router` change.

## Project Versions

| Folder | Crate Version | Dependencies | Transport & Internals |
|---|---|---|---|
| [`01-original/`](01-original/) | `0.1.0` | **0** (`std` only) | Untouched original project moved verbatim: single-threaded blocking accept loop, `Connection: close`, `println!` per request, `BufReader` + per-header `String` allocs, linear route scan (`Vec<&str>` per route), `HashMap<TypeId, Box<dyn Any>>` with SipHash. |
| [`02-std-optimized/`](02-std-optimized/) | `0.2.0` | **0** (`std` only) | Fixed multi-core worker thread pool (`std::thread::scope` + bounded queue + `ServerConfig`), HTTP/1.1 Keep-Alive + pipelined response batching + `TCP_NODELAY`, per-worker reusable read/write/`Request` buffers + zero-copy fast dispatch + inline error handling, zero-`format!` response writer, opt-in request logging, `HttpMethod` enum, segment-compressed radix tree + stack-allocated `CapturedParams`, identity `TypeIdHasher` + `Send + Sync` DI container, thin LTO (`codegen-units = 1`). |
| [`03-tokio-hyper/`](03-tokio-hyper/) | `0.3.0` | `tokio`, `hyper`, `hyper-util`, `http-body-util`, `bytes` | Thread-per-core pinned `current_thread` `tokio` + `LocalSet` runtimes (independent IOCP/epoll I/O driver per core, zero cross-core task stealing) + `hyper` 1.x (`auto::Builder` with HTTP/1.1 `pipeline_flush`, flattened writes, HTTP/2 multiplexing, graceful Ctrl+C shutdown + `serve_async` escape hatches) + same `HttpMethod` enum, segment-compressed radix tree, stack `CapturedParams`, zero-copy fast dispatch, inline error handling, identity `TypeIdHasher`, and thin LTO. |
| [`benchmarks/`](benchmarks/) | `0.1.0` | Workspace path deps | Standalone benchmark runner measuring both in-process `Router::handle` scaling (6 / 102 / 502 routes) and live loopback TCP throughput + stalled-client isolation against the unmodified release binaries. A `k6` mode replays the same workloads with k6 to cross-check the harness's own load generator. |

## Measured Results (20-core Windows 11 laptop, `--release`, power mode **Balanced**, AC power)

Unless a table says otherwise, the numbers in this README were measured on 2026-12-17 with the Windows power mode on **Balanced**. Switching the power mode moved every number by 14% to 84%, which is as much as most differences between `02` and `03`: see [Power Mode Changes Every Number](#power-mode-changes-every-number) below.

### Part 1 — In-Process `Router::handle` (DI + typed param + default middlewares)

| Routes | `01-original` | `02-std-optimized` | `03-tokio-hyper` |
|---:|---:|---:|---:|
| **6** | 1,060 ns/req (943k req/s) | **167 ns/req** (5.98M req/s, **6.3x**) | **163 ns/req** (6.13M req/s, **6.5x**) |
| **102** | 18,981 ns/req (53k req/s) | **182 ns/req** (5.50M req/s, **104x**) | **160 ns/req** (6.26M req/s, **119x**) |
| **502** | 95,168 ns/req (10.5k req/s) | **140 ns/req** (7.15M req/s, **681x**) | **143 ns/req** (7.00M req/s, **667x**) |

`02-std-optimized` and `03-tokio-hyper` share the same route tree and DI container source, so differences between them in this table are run-to-run noise.

### Part 2 — Live Loopback HTTP (`127.0.0.1:3000`, unmodified `src/main.rs`)

| Version | 16-client req/s | Speedup | 64-client req/s | Stalled-client latency |
|---|---:|---:|---:|---:|
| `01-original` | 12,752 | 1.0x | n/a (`Connection: close`) | 4,972.23 ms |
| `02-std-optimized` | **301,056** | **23.6x** | **287,885** | **1.71 ms** |
| `03-tokio-hyper` | **273,484** | **21.4x** | **219,115** | **0.61 ms** |

**Takeaway:**
- `02-std-optimized` keeps **zero external dependencies** and ~1–3s clean builds while delivering **24x** higher loopback throughput at moderate concurrency (`<= worker_threads`) because each active client gets a dedicated thread with reusable buffers and zero HTTP/2 sniffing or async scheduling overhead.
- `03-tokio-hyper` trades a bit of single-socket overhead for **full RFC HTTP/1.1 + HTTP/2 multiplexing**, **non-blocking IOCP/epoll I/O** that scales cleanly to thousands of concurrent idle or slow connections on 1 thread per CPU core, and async `serve_async` / `serve_with_config_async` escape hatches.

## Extreme Benchmarks (Known Traffic Graphs & Multi-Million Scale)

See [`benchmarks/README.md`](benchmarks/README.md) for full documentation of all modes, traffic profiles, standalone `--serve` usage, port/Windows `TIME_WAIT` notes, and the exported JSON schema.

Run the extreme suite (~73.7M total requests across 5 known traffic graphs, 1M Keep-Alive, 2M pipelined HTTP/1.1 bursts, and 56M+ in-process dispatch; exports 250ms bucket JSON to `benchmarks/results/extreme_metrics.json`):

```powershell
Set-Location benchmarks; cargo run --release            # Extreme traffic graphs & millions
Set-Location benchmarks; cargo run --release -- standard # Quick dispatch + unmodified main.rs TCP
Set-Location benchmarks; cargo run --release -- all      # Both suites
Set-Location benchmarks; cargo run --release -- k6 3     # Cross-check against k6, median of 3 rounds
```

### Extreme Results Snapshot (`run-007`, 500-Route Zipfian API, power mode Balanced)

Immutable snapshots of every run are preserved under `benchmarks/results/history/` (`run-001-baseline` through `run-007`).

| Benchmark | `01-original` | `02-std-optimized` | `03-tokio-hyper` |
|---|---:|---:|---:|
| **In-Process 502 routes (1 core)** | 10,973 req/s (`91.1 µs`) | 7.40M req/s (`135.1 ns`, 675x) | 7.23M req/s (`138.3 ns`, 659x) |
| **In-Process 1,002 routes (1 core)** | 5,490 req/s (`182.2 µs`) | 5.52M req/s (`181.1 ns`, 1,006x) | 5.98M req/s (`167.2 ns`, 1,090x) |
| **In-Process 20M Zipfian (20 cores)** | n/a (`!Sync`) | 55.61M req/s (0.36s) | 59.98M req/s (0.33s) |
| **Graph 1: Step Ramp-Up (1→256c)** | 5 avg/s (12,928 err) | 193,328 avg/s (p99 326µs, **0 err**) | 208,037 avg/s (peak 289.0k/s, **0 err**) |
| **Graph 2: Flash Crowd (8→128→48→8c)** | 8 avg/s (14,088 err) | 216,541 avg/s (p99 250µs, 3 err) | 226,262 avg/s (peak 286.4k/s, **0 err**) |
| **Graph 3: Diurnal 24h Sine Wave (4→96→4c)** | 60 avg/s (16,886 err) | 237,313 avg/s (2.38M reqs, p99 263µs, 1 err) | 240,348 avg/s (2.41M reqs, **0 err**) |
| **Graph 4: Sawtooth Cron Bursts (4× 96→4c)** | 17 avg/s (13,508 err) | **234,369 avg/s** (p99 226µs, **0 err**) | 193,862 avg/s (peak 280.1k/s, **0 err**) |
| **Graph 5: Slowloris Attack (16c + 32 stalled)** | 2,060 avg/s (3/s during attack) | **251,513 avg/s** (p99 104µs, **0 err**) | 213,707 avg/s (p99 145µs, **0 err**) |
| **1M Live TCP Keep-Alive (64c)** | 6,920 req/s (~145s est) | **269,468 req/s** (3.73s, p99 358µs, **0 err**) | 245,447 req/s (4.09s, peak 288.1k/s, **0 err**) |
| **2M Live TCP Pipelined (depth 16, 64c)** | n/a (`Connection: close`) | **3,378,167 req/s** (0.59s, peak 3.94M/s, p99 **20µs**, **0 err**) | 2,623,617 req/s (0.76s, peak 3.01M/s, p99 120µs, **0 err**) |

Each row is one run. Bold marks a lead between `02-std-optimized` and `03-tokio-hyper` that also holds in the three-round medians of the k6 cross-check below (or, for the Slowloris and pipelined rows that k6 cannot run, in at least six of the seven archived runs); the other rows are too close to call from one run. In this run `03` is ahead on graphs 1–3, while the three-round medians put `02` ahead on graphs 2–4 and the two within 3% of each other on graph 1.

### Power Mode Changes Every Number

The Windows power mode (Settings → System → Power & battery) switched from **Best power efficiency** to **Balanced** between `run-006` and `run-007`. Same code, same machine, both on AC power. (The harness sees only the Windows setting; on this laptop the vendor's own thermal mode may have switched together with it.)

| Measurement | Best power efficiency (`run-006`) | Balanced (`run-007`) |
|---|---:|---:|
| In-process 502 routes, `02-std-optimized` | 233.4 ns | 135.1 ns |
| In-process 20M Zipfian (20 cores), `02-std-optimized` | 38.85M req/s | 55.61M req/s |
| 1M Keep-Alive, `02-std-optimized` | 222,544 req/s | 269,468 req/s |
| 1M Keep-Alive, `03-tokio-hyper` | 198,299 req/s | 245,447 req/s |
| 2M Pipelined, `02-std-optimized` | 2,960,720 req/s | 3,378,167 req/s |
| 2M Pipelined, `03-tokio-hyper` | 2,167,761 req/s | 2,623,617 req/s |
| Part 2, 16 clients, `02-std-optimized` | 212,509 req/s | 301,056 req/s |
| Part 2, 16 clients, `03-tokio-hyper` | 182,515 req/s | 273,484 req/s |
| 1M Keep-Alive sample, `01-original` | 3,761 req/s | 6,920 req/s |

Every run now prints the power mode in its first lines and prints a warning if the mode changes while it is running. Only compare runs made in the same mode.

`run-005` shows a second, larger effect: its window was covered by another window, Windows moved the whole benchmark to the efficiency cores, and every number came out at roughly a third (78,937 req/s Keep-Alive for `02-std-optimized`). Since `run-006` the harness opts out of that throttling; see [`benchmarks/README.md`](benchmarks/README.md#windows-power-throttling-and-power-mode).

### k6 Cross-Check (`cargo run --release -- k6 3`, k6 v2.4.0, median of 3 rounds, power mode Balanced)

The harness's own clients and [k6](https://grafana.com/docs/k6/latest/) replay the same workloads back to back, each against a fresh server process. Ranges are the slowest and fastest of the three rounds. Every single run is in [`benchmarks/results/k6_comparison.json`](benchmarks/results/k6_comparison.json), and [`benchmarks/README.md`](benchmarks/README.md) explains the columns.

| Scenario | Version | Harness req/s | k6 req/s | Load generator CPU per request (harness / k6) | Server CPU per request (harness / k6) |
|---|---|---:|---:|---:|---:|
| Keep-Alive, 64 clients, 1M requests | `02-std-optimized` | 290,563 (225,814–297,295) | 114,060 (88,960–114,996) | 31 µs / 94 µs | 32 µs / 36 µs |
| | `03-tokio-hyper` | 241,773 (154,631–271,578) | 83,628 (61,306–131,183) | 28 µs / 92 µs | 37 µs / 53 µs |
| Graph 3: Diurnal | `02-std-optimized` | 199,196 (197,874–229,834) | 78,749 (51,946–103,515) | 29 µs / 93 µs | 30 µs / 33 µs |
| | `03-tokio-hyper` | 190,747 (168,813–242,337) | 82,698 (75,707–99,692) | 32 µs / 91 µs | 41 µs / 50 µs |
| Graph 4: Sawtooth | `02-std-optimized` | 210,913 (190,833–224,341) | 81,339 (76,531–89,353) | 32 µs / 95 µs | 31 µs / 32 µs |
| | `03-tokio-hyper` | 193,327 (191,291–194,909) | 83,204 (67,186–87,958) | 33 µs / 97 µs | 43 µs / 51 µs |
| Graph 2: Flash Crowd | `02-std-optimized` | 207,464 (201,598–207,687) | 69,153 (63,356–74,719) | 32 µs / 94 µs | 33 µs / 34 µs |
| | `03-tokio-hyper` | 163,867 (156,624–165,754) | 85,433 (59,624–86,330) | 25 µs / 95 µs | 39 µs / 56 µs |
| Graph 1: Step Ramp-Up | `02-std-optimized` | 156,422 (155,340–181,426) | 49,134 (45,283–60,277) | 28 µs / 103 µs | 29 µs / 34 µs |
| | `03-tokio-hyper` | 160,342 (133,833–168,711) | 73,859 (70,582–77,529) | 34 µs / 103 µs | 42 µs / 54 µs |
| Keep-Alive sample, 8 clients, 3,000 requests | `01-original` | 6,386 (4,433–6,771) | 5,295 (1,731–7,244) | 150 µs / 573 µs | 146 µs / 141 µs |

Fixed arrival rate, k6 only (the harness's clients wait for each answer, so they cannot hold a rate). k6's clock on Windows advances in 0.5ms steps, so only its mean and tail latencies are shown:

| Version | Target | Keep-alive clients | Achieved req/s | Mean latency | p99 latency | Server CPU per request |
|---|---:|---:|---:|---:|---:|---:|
| `02-std-optimized` | 20,000/s | 64 | 19,915 (17,985–19,964) | 20 µs | 519 µs | 41 µs |
| `03-tokio-hyper` | 20,000/s | 64 | 19,815 (18,020–19,992) | 34 µs | 428 µs | 57 µs |
| `02-std-optimized` | 20,000/s | 256 | 14,263 (9,077–14,271) | 8,949 µs | 60,860 µs | 47 µs |
| `03-tokio-hyper` | 20,000/s | 256 | 19,905 (19,733–19,997) | 234 µs | 528 µs | 55 µs |
| `01-original` | 1,000/s | 8 | 399 (264–408) | 15,854 µs | 20,625 µs | 209 µs |

What the cross-check shows:

- **Where the server is the limit, the two tools agree.** `01-original`: 6,386 vs 5,295 req/s with overlapping ranges, and 146 vs 141 µs of server CPU per request.
- **Against `02-std-optimized` and `03-tokio-hyper`, k6 is the limit, not the server.** k6 spends 91–103 µs of its own CPU per request against 25–34 µs for the harness's clients, and reaches 31–52% of the harness's req/s. These rows confirm correctness (k6 checked the status of 23.2M answers in this run and found none wrong) but say nothing about peak throughput.
- **`02-std-optimized` cannot hold 256 keep-alive connections.** At a paced 20,000 req/s it kept up over 64 connections; over 256 it served about 71% of the load at 9ms mean latency, while `03-tokio-hyper` served all of it at 0.2ms. `02` ties one worker thread to each connection (80 threads on this machine) and has to keep closing connections to let the others in. The closed-loop graphs, where every connection is busy all the time, do not show this.
- **`03-tokio-hyper` needs more CPU per request**: 57 vs 41 µs at the same paced load over 64 connections, and 37–43 vs 29–33 µs under the harness's closed-loop load.
- **Both refuse connections when many clients connect at the same moment.** With 256 clients k6 had between 137 and 2,840 failed requests per run, and the failures it quoted were refused connections (`connectex: No connection could be made because the target machine actively refused it`). That is consistent with the listen backlog of 128 that `std::net::TcpListener::bind` sets.
- **`01-original` is far slower under paced load than its closed-loop number suggests.** Its accept loop sleeps 20ms whenever no connection is waiting, so at 1,000 req/s each request waits out that sleep (16ms mean) and about 400 req/s get through. In a closed-loop flood a connection is always waiting, and it reaches 5,000–6,000.
- **Ranges are wide** (154,631–271,578 req/s for the same Keep-Alive test of `03-tokio-hyper`). Read the medians, and repeat the run before drawing a conclusion from a small gap.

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
