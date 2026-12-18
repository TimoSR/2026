# `benchmarks` — Multi-Version Router Benchmark Suite

Side-by-side benchmark harness comparing all three versions in this repository:

- [`../01-original/`](../01-original/) (`router v0.1.0`, untouched)
- [`../02-std-optimized/`](../02-std-optimized/) (`router v0.2.0`, zero external dependencies)
- [`../03-tokio-hyper/`](../03-tokio-hyper/) (`router v0.3.0`, Tokio + Hyper 1.x)

## Quick Start

Always run with **`--release`** so all versions are compiled with `opt-level = 3`.

```powershell
Set-Location benchmarks

# Default: Extreme suite (~73.7M requests, 5 known traffic graphs, 1M Keep-Alive, 2M pipelined, ~3 min)
cargo run --release

# Quick standard suite (~30s): in-process dispatch + unmodified `src/main.rs` binaries on port 3000
cargo run --release -- standard

# Run both standard + extreme suites back-to-back
cargo run --release -- all

# Cross-check the harness's own clients against k6 (~4 min; needs k6 installed)
cargo run --release -- k6

# Same, three rounds with medians (~11 min)
cargo run --release -- k6 3
```

### Using External Load Generators (`wrk`, `oha`, `hey`, `bombardier`)

You can also launch any version directly as a standalone 500-route server on any address/port using the built-in `--serve` mode:

```powershell
# Syntax: cargo run --release -- --serve <v1|v2|v3> <address:port> <route_count>
cargo run --release -- --serve v1 127.0.0.1:3501 500
cargo run --release -- --serve v2 127.0.0.1:3502 500
cargo run --release -- --serve v3 127.0.0.1:3503 500
```

Available endpoints on `--serve` servers:
- `GET /health` — static liveness check
- `GET /users` — DI list endpoint
- `GET /users/{id}` — parameterized DI lookup
- `GET /api/v1/resource_{0..route_count-1}/{id}` — parameterized DI lookups across the full route table

## What Each Mode Measures

### 1. Extreme Mode (`cargo run --release`)

| Suite | What It Runs | Scale |
|---|---|---|
| **Suite 1 — In-Process Dispatch** | Single-core `Router::handle` at `10`, `102`, `502`, `1,002` routes + all-core Zipfian 500-route flood (`cores × 1,000,000` requests) | **56M+ requests** |
| **Suite 2 — 5 Known Traffic Graphs (Live TCP)** | 500-route Zipfian API (55% hot routes, 20% warm, 15% cold long-tail, 5% `/health`, 5% 404 misses), 250ms wall-clock buckets + p50/p95/p99 latency histograms | **~11.4M live TCP requests** |
| **Suite 3A — 1M Keep-Alive Endurance** | 64 concurrent Keep-Alive clients (1 req/RTT) to `1,000,000` live HTTP requests (`01-original` runs a safe 3,000-request sample + extrapolation) | **2M+ live TCP requests** |
| **Suite 3B — 2M Pipelined Burst** | 64 concurrent clients, HTTP/1.1 pipeline depth `16`, to `2,000,000` live HTTP requests per optimized version | **4M live TCP requests** |

**The 5 Traffic Graphs in Suite 2:**
1. **Step Ramp-Up (`ramp_up`)**: `1 → 4 → 16 → 64 → 128 → 256` clients (1.5s per step) to locate the saturation knee.
2. **Flash Crowd / Viral Spike (`flash_crowd`)**: `8` baseline → sudden 16× jump to `128` → `48` aftershock → `8` recovery.
3. **Diurnal 24h Wave (`diurnal_wave`)**: smooth `4 + 92 * sin²(πt/T)` daily curve from `4 → 96 → 4` clients over 10s.
4. **Sawtooth Cron Bursts (`sawtooth_cron`)**: 4 periodic sharp bursts jumping to `96` clients and decaying linearly to `4` every 2s.
5. **Slowloris Attack Mid-Traffic (`slowloris_attack`)**: `16` active clients while `32` stalled partial-header sockets (`"GET /hea"`) hold open from `t = 1.5s` to `t = 4.5s`.

### 2. Standard Mode (`cargo run --release -- standard`)

- **Part 1:** Quick in-process `Router::handle` comparison at `6`, `102`, and `502` routes.
- **Part 2:** Compiles and spawns each version's unmodified `src/main.rs` release binary on `127.0.0.1:3000`, measuring 16-client req/s, 64-client req/s, and stalled-client head-of-line latency.

### 3. k6 Cross-Check (`cargo run --release -- k6 [rounds]`)

The harness measures the servers with clients it wrote itself. This mode replays the same workloads with [k6](https://grafana.com/docs/k6/latest/), an independent load generator, and prints both side by side, so a mistake in either one shows up as a disagreement.

Every scenario runs back to back with the harness's clients and with k6, each time against a fresh server process:

| Scenario | Harness equivalent | k6 executor | Versions |
|---|---|---|---|
| Keep-Alive, 64 clients, 1,000,000 requests | Suite 3A | `shared-iterations` | `02`, `03` |
| Traffic graphs 1-4 (ramp-up, flash crowd, diurnal, sawtooth) | Suite 2 | `ramping-vus`, one stage per 250ms step | `02`, `03` |
| Keep-Alive sample, 8 clients, 3,000 requests | Suite 3A sample | `shared-iterations` | `01` |
| Fixed rate: 20,000 req/s spread over 64 and over 256 keep-alive clients | none | `constant-arrival-rate` | `02`, `03` |
| Fixed rate: 1,000 req/s over 8 clients | none | `constant-arrival-rate` | `01` |

**How it works.** For each k6 run the harness writes a plan file (server address, the 100-request traffic cycle, the load shape) and starts `k6 run k6/harness_workload.js`. The script replays the plan and writes its numbers back as `name=value` lines. The request mix and the client curves therefore exist in one place, `src/traffic.rs`; the k6 script contains no workload of its own. With more than one round, a round is one pass over every scenario, and the tables show the median of the rounds with the slowest and fastest round next to it.

**Installing k6.** `winget install GrafanaLabs.k6` (Windows), `brew install k6` (macOS), or see the [k6 install guide](https://grafana.com/docs/k6/latest/set-up/install-k6/). The harness looks for `k6` on `PATH`, then in the default Windows install folders; set `K6_BIN` to use a specific executable.

**Reading the tables.**

- `vs harness` is k6's req/s divided by the harness's req/s for the same scenario.
- `client us/req` is the CPU time the load generator itself spent per request. When k6 reports fewer req/s and spends several times more CPU per request, k6 was the limit of that run, not the server.
- `server us/req` is the CPU time the server process spent per request. It depends far less on the load generator than req/s does, so it is the number to compare between versions when the generators cannot push them to their limit. (CPU columns are measured on Windows only and print `n/a` elsewhere.)
- `Errors` counts requests that got no usable answer (refused or broken connections, timeouts). k6 also checks the status of every answer, which the harness's clients do not; the outcome of that check is printed under each table, together with the first failed request in k6's own words.
- The fixed-rate table has no harness rows. The harness's clients send the next request only after the previous answer, so they slow down together with the server; k6's fixed-rate runs keep starting requests on schedule and report the ones it could not start as `Dropped`.

**What k6 cannot tell you here.**

- k6 needs roughly three times the CPU per request of the harness's clients, so against `02-std-optimized` and `03-tokio-hyper` its closed-loop req/s is k6's own ceiling on the machine. The harness's higher numbers are not contradicted by it; the `01-original` rows, where the server is the limit, are where the two tools should agree.
- On Windows, k6 reads a clock that advances in steps of about 0.5ms. Its `p50` and other sub-millisecond percentiles come out as `0` or `0.5ms`; compare the mean and the tail (`p99`, `max`) instead.
- k6 cannot pipeline requests or hold a half-sent request open, so Suite 3B (pipelined burst) and the Slowloris graph have no k6 counterpart.
- `01-original` is only given bounded runs. It closes every connection, and its traffic graphs would measure the operating system's port pool rather than the server.
- When k6 scales clients down it keeps their idle connections open; the harness's clients close theirs. After a spike, `02-std-optimized` therefore still has worker threads tied to idle k6 connections.

## Windows Power Throttling and Power Mode

Two Windows power features change benchmark results by more than most code changes do. The harness removes the first and reports the second; every run starts with two lines such as:

```text
Power throttling: this process is exempt (Windows HighQoS), so results do not depend on window focus.
Power mode: Balanced, on AC power. Runs made in different power modes are not comparable.
```

**Power throttling.** On Windows every process of the benchmark (the harness, the servers it starts, and k6) is opted out of power throttling at start-up (`SetProcessInformation` with `ProcessPowerThrottling`, i.e. an explicit HighQoS level).

Without it, Windows lowers the scheduling level of a process when the window it was started from (the terminal or editor) is covered by another window or minimized. On a hybrid CPU with the Windows power mode set to **Best power efficiency**, that confines every benchmark thread to the efficiency cores, even on AC power. On the reference laptop (6 P-cores + 8 E-cores) the same binary then measured roughly a third of its normal throughput (`run-005`: 78,937 req/s Keep-Alive and 12.6M req/s all-core dispatch for `02-std-optimized`, against 222,544 and 38.8M in `run-006`), and results flipped between the two levels depending on which window was in front.

The opt-out is applied to the benchmark's own processes only; the `router` crates do not change the scheduling of an application that uses them.

**Power mode.** The Windows power mode (Settings → System → Power & battery: Best power efficiency, Balanced, Best performance) cannot be opted out of, so it is printed instead, and a `WARNING` line is printed at the point where it changes during a run. On the reference laptop, going from Best power efficiency (`run-006`) to Balanced (`run-007`) made in-process dispatch 1.7x faster (233.4 ns to 135.1 ns at 502 routes) and raised live Keep-Alive throughput by 21% for `02-std-optimized` and 24% for `03-tokio-hyper`. Only compare runs made in the same mode.

Both live in `src/os_process/`.

## Ports & Windows `TIME_WAIT` Notes

- **`standard` mode** binds `127.0.0.1:3000` — stop any server already using port `3000` before running.
- **`extreme` mode** binds sequential loopback ports starting at `127.0.0.1:3401` (one fresh port per server run).
- **`k6` mode** binds sequential loopback ports starting at `127.0.0.1:3701` (one fresh port per server run).
- **Back-to-back runs on Windows:** `01-original` runs **last** because its `Connection: close` responses leave thousands of sockets in Windows `TIME_WAIT` (~120s). If you re-run the suite immediately after a run finishes, wait ~2 minutes (or check `(netstat -an | Select-String "TIME_WAIT").Count`) so Windows clears the ephemeral port pool first.

## Output Files & Interactive Web View

Every `extreme` run prints summary tables + ASCII sparklines to the terminal, updates the latest outputs, **and archives an immutable numbered snapshot** so previous benchmark runs are never overwritten:

- `benchmarks/results/extreme_metrics.json` — latest run's complete 250ms bucketed telemetry.
- `benchmarks/results/dashboard.html` — latest run's self-contained, offline-ready interactive HTML dashboard (dark/light toggle, hover crosshairs, all 5 traffic graphs, 1M/2M endurance charts, and route scaling).
- `benchmarks/results/history/run-NNN.json` & `run-NNN.html` — immutable archived JSON + standalone HTML dashboard for every historical run (e.g. `run-001-baseline.{json,html}`, `run-002.{json,html}`).

The `k6` mode writes `benchmarks/results/k6_comparison.json`: one entry per single run (`scenario`, `version`, `generator` = `harness` or `k6`, `round`, `requests`, `errors`, `dropped_requests`, `duration_secs`, `req_per_sec`, `mean_us`, `p50_us`, `p95_us`, `p99_us`, `max_us`, `generator_cpu_secs`, `server_cpu_secs`).

Open the latest web view (or any archived run) in your default browser:

```powershell
Start-Process benchmarks\results\dashboard.html
Start-Process benchmarks\results\history\run-001-baseline.html
```

Or regenerate `dashboard.html` from an existing `extreme_metrics.json` without re-running benchmarks:

```powershell
Set-Location benchmarks
cargo run --release -- --dashboard
```

Top-level JSON keys:
- `"dispatch"` — single-core scaling & all-core flood metrics (`version`, `mode`, `threads`, `routes`, `total_requests`, `nanos_per_req`, `req_per_sec`).
- `"graphs"` — per-version results for each of the 5 traffic graphs, including `"buckets"` (`t` ms, `c` active clients, `s` stalled sockets, `n` requests, `rps`, `err`, `p50`/`p95`/`p99`/`max` in µs).
- `"endurance"` — 1M Keep-Alive & 2M Pipelined live TCP results with 250ms buckets and `extrapolated_1m_secs`.

## Linting & Formatting

Format **only** the `router-benchmarks` crate (do not pass `--all`, which would also format path dependencies including `01-original`):

```powershell
Set-Location benchmarks
cargo +nightly fmt -p router-benchmarks
cargo clippy --all-targets -- -D warnings
```
