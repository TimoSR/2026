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

## Ports & Windows `TIME_WAIT` Notes

- **`standard` mode** binds `127.0.0.1:3000` — stop any server already using port `3000` before running.
- **`extreme` mode** binds sequential loopback ports starting at `127.0.0.1:3401` (one fresh port per server run).
- **Back-to-back runs on Windows:** `01-original` runs **last** because its `Connection: close` responses leave thousands of sockets in Windows `TIME_WAIT` (~120s). If you re-run the suite immediately after a run finishes, wait ~2 minutes (or check `(netstat -an | Select-String "TIME_WAIT").Count`) so Windows clears the ephemeral port pool first.

## Output Files & Interactive Web View

Every `extreme` run prints summary tables + ASCII sparklines to the terminal, updates the latest outputs, **and archives an immutable numbered snapshot** so previous benchmark runs are never overwritten:

- `benchmarks/results/extreme_metrics.json` — latest run's complete 250ms bucketed telemetry.
- `benchmarks/results/dashboard.html` — latest run's self-contained, offline-ready interactive HTML dashboard (dark/light toggle, hover crosshairs, all 5 traffic graphs, 1M/2M endurance charts, and route scaling).
- `benchmarks/results/history/run-NNN.json` & `run-NNN.html` — immutable archived JSON + standalone HTML dashboard for every historical run (e.g. `run-001-baseline.{json,html}`, `run-002.{json,html}`).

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
