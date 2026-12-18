use std::f64::consts::PI;

/// A single 250ms sample point along a live traffic graph.
#[derive(Clone)]
pub struct TrafficBucket
{
    pub elapsed_ms: u64,
    pub target_clients: usize,
    pub stalled_clients: usize,
    pub requests: u64,
    pub rps: f64,
    pub errors: u64,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
}

/// Summary metrics for one version running one traffic graph.
#[derive(Clone)]
pub struct GraphRunResult
{
    pub graph_id: String,
    pub graph_name: String,
    pub version: String,
    pub total_requests: u64,
    pub total_errors: u64,
    pub duration_secs: f64,
    pub avg_rps: f64,
    pub peak_rps: f64,
    pub overall_mean_us: u64,
    pub overall_p50_us: u64,
    pub overall_p95_us: u64,
    pub overall_p99_us: u64,
    pub buckets: Vec<TrafficBucket>,
}

/// Describes one step (tick) in a known traffic curve.
#[derive(Clone, Copy)]
pub struct TrafficStep
{
    pub active_clients: usize,
    pub stalled_clients: usize,
}

/// A named known traffic shape composed of discrete time-bucket targets.
pub struct TrafficProfile
{
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub bucket_ms: u64,
    pub max_workers: usize,
    pub steps: Vec<TrafficStep>,
}

/// Builds the 5 classic web traffic graphs used in production capacity testing.
pub fn build_known_traffic_profiles() -> Vec<TrafficProfile>
{
    return vec![
        build_step_ramp_up(),
        build_flash_crowd_spike(),
        build_diurnal_wave(),
        build_sawtooth_cron_bursts(),
        build_slowloris_under_load(),
    ];
}

/// Step staircase: 1 -> 4 -> 16 -> 64 -> 128 -> 256 clients (finds saturation knee).
fn build_step_ramp_up() -> TrafficProfile
{
    let levels: [usize; 6] = [1, 4, 16, 64, 128, 256];
    let mut steps = Vec::new();
    for level in levels
    {
        for _ in 0..6
        {
            steps.push(TrafficStep {
                active_clients: level,
                stalled_clients: 0,
            });
        }
    }
    return TrafficProfile {
        id: "ramp_up",
        name: "Step Ramp-Up (Saturation Knee)",
        description: "Staircase concurrency ramp: 1 -> 4 -> 16 -> 64 -> 128 -> 256 clients",
        bucket_ms: 250,
        max_workers: 256,
        steps,
    };
}

/// Flash Crowd / Viral Spike: steady 8 -> sudden 16x jump to 128 -> aftershock 48 -> recovery 8.
fn build_flash_crowd_spike() -> TrafficProfile
{
    let mut steps = Vec::new();
    // 2.0s baseline
    for _ in 0..8
    {
        steps.push(TrafficStep {
            active_clients: 8,
            stalled_clients: 0,
        });
    }
    // 2.5s sudden 16x flash crowd spike
    for _ in 0..10
    {
        steps.push(TrafficStep {
            active_clients: 128,
            stalled_clients: 0,
        });
    }
    // 1.5s secondary aftershock
    for _ in 0..6
    {
        steps.push(TrafficStep {
            active_clients: 48,
            stalled_clients: 0,
        });
    }
    // 2.0s recovery to baseline
    for _ in 0..8
    {
        steps.push(TrafficStep {
            active_clients: 8,
            stalled_clients: 0,
        });
    }
    return TrafficProfile {
        id: "flash_crowd",
        name: "Flash Crowd / Viral Spike",
        description: "Baseline 8 -> sudden 16x spike (128) -> aftershock (48) -> recovery (8)",
        bucket_ms: 250,
        max_workers: 128,
        steps,
    };
}

/// Diurnal 24h Sine Wave: smooth organic rise from night trough (4) to noon peak (96) and back.
fn build_diurnal_wave() -> TrafficProfile
{
    let total_ticks: usize = 40; // 10 seconds
    let mut steps = Vec::with_capacity(total_ticks);
    for tick in 0..total_ticks
    {
        let phase = (tick as f64) / ((total_ticks - 1) as f64);
        let wave = (PI * phase).sin();
        let clients = 4.0 + 92.0 * wave * wave;
        steps.push(TrafficStep {
            active_clients: clients.round() as usize,
            stalled_clients: 0,
        });
    }
    return TrafficProfile {
        id: "diurnal_wave",
        name: "Diurnal 24h Traffic Wave (Zipfian 500-Route API)",
        description: "Smooth sin^2(t) daily curve from 4 -> 96 -> 4 clients over 500 routes",
        bucket_ms: 250,
        max_workers: 96,
        steps,
    };
}

/// Sawtooth Cron / Webhook Bursts: 4 sharp periodic micro-bursts with linear decay.
fn build_sawtooth_cron_bursts() -> TrafficProfile
{
    let cycle: [usize; 8] = [96, 80, 64, 48, 32, 16, 8, 4];
    let mut steps = Vec::new();
    for _wave in 0..4
    {
        for level in cycle
        {
            steps.push(TrafficStep {
                active_clients: level,
                stalled_clients: 0,
            });
        }
    }
    return TrafficProfile {
        id: "sawtooth_cron",
        name: "Sawtooth Cron / Webhook Bursts",
        description: "4 periodic sharp jumps to 96 clients decaying back to 4 every 2s",
        bucket_ms: 250,
        max_workers: 96,
        steps,
    };
}

/// Slowloris Under Load: 16 active clients throughout; 32 stalled sockets attack mid-run.
fn build_slowloris_under_load() -> TrafficProfile
{
    let mut steps = Vec::new();
    // 1.5s clean baseline
    for _ in 0..6
    {
        steps.push(TrafficStep {
            active_clients: 16,
            stalled_clients: 0,
        });
    }
    // 3.0s slowloris attack wave (32 stalled sockets)
    for _ in 0..12
    {
        steps.push(TrafficStep {
            active_clients: 16,
            stalled_clients: 32,
        });
    }
    // 1.5s recovery
    for _ in 0..6
    {
        steps.push(TrafficStep {
            active_clients: 16,
            stalled_clients: 0,
        });
    }
    return TrafficProfile {
        id: "slowloris_attack",
        name: "Slowloris Attack Mid-Traffic",
        description: "16 active clients while 32 stalled partial-header sockets hit at t=1.5s..4.5s",
        bucket_ms: 250,
        max_workers: 16,
        steps,
    };
}

/// Safe capped profile for `01-original` (avoids OS port exhaustion on `Connection: close`).
pub fn capped_profile_for_original(profile: &TrafficProfile) -> TrafficProfile
{
    let mut steps = Vec::with_capacity(profile.steps.len());
    let mut max_workers: usize = 1;
    for step in &profile.steps
    {
        let capped_active = if step.active_clients > 8
        {
            8
        }
        else
        {
            step.active_clients
        };
        let capped_stalled = if step.stalled_clients > 4
        {
            4
        }
        else
        {
            step.stalled_clients
        };
        if capped_active > max_workers
        {
            max_workers = capped_active;
        }
        steps.push(TrafficStep {
            active_clients: capped_active,
            stalled_clients: capped_stalled,
        });
    }
    return TrafficProfile {
        id: profile.id,
        name: profile.name,
        description: profile.description,
        bucket_ms: profile.bucket_ms,
        max_workers,
        steps,
    };
}

/// Pre-encoded realistic Zipfian HTTP/1.1 request table across a 500-route server:
/// 55% hot parameterized routes, 20% warm routes, 15% long-tail cold routes,
/// 5% `/health`, and 5% 404 misses.
pub fn build_zipfian_request_table(host_header: &str, route_count: usize) -> Vec<Vec<u8>>
{
    let paths = build_zipfian_path_table(route_count);
    let mut table: Vec<Vec<u8>> = Vec::with_capacity(paths.len());

    for path in &paths
    {
        let raw = format!("GET {path} HTTP/1.1\r\nHost: {host_header}\r\n\r\n");
        table.push(raw.into_bytes());
    }

    return table;
}

/// The 100 request paths of the Zipfian traffic cycle, in cycle order. Every load generator
/// (the harness's own clients and external tools such as k6) replays this one table.
pub fn build_zipfian_path_table(route_count: usize) -> Vec<String>
{
    let mut table: Vec<String> = Vec::with_capacity(100);
    let safe_routes = if route_count == 0 { 1 } else { route_count };

    for slot in 0..100
    {
        let path = if slot < 55
        {
            // Hot top-5 routes with rotating user IDs.
            let route_id = slot % 5.min(safe_routes);
            let user_id = slot % 8;
            format!("/api/v1/resource_{route_id}/{user_id}")
        }
        else if slot < 75
        {
            // Warm tier (routes 5..50).
            let span = 45.min(safe_routes);
            let route_id = (5 + (slot * 7)) % span;
            let user_id = slot % 8;
            format!("/api/v1/resource_{route_id}/{user_id}")
        }
        else if slot < 90
        {
            // Long-tail cold tier (across all 500 routes).
            let route_id = (slot * 31) % safe_routes;
            let user_id = slot % 8;
            format!("/api/v1/resource_{route_id}/{user_id}")
        }
        else if slot < 95
        {
            String::from("/health")
        }
        else
        {
            format!("{ZIPFIAN_MISS_PREFIX}{slot}")
        };

        table.push(path);
    }

    return table;
}

/// Path prefix of the deliberate 404 misses in the Zipfian traffic cycle.
const ZIPFIAN_MISS_PREFIX: &str = "/not-found/";

/// The HTTP status a correct server gives for a path of the Zipfian traffic cycle.
pub fn expected_status_for_zipfian_path(path: &str) -> u16
{
    if path.starts_with(ZIPFIAN_MISS_PREFIX)
    {
        return 404;
    }
    return 200;
}

/// Compact log-linear latency histogram in microseconds (0..=10s) for lock-free per-bucket stats.
/// Buckets 0..1024 have 1us precision (0..1023us); buckets 1024..2048 have 16us precision (1..17ms);
/// buckets 2048..3072 have 256us precision (17..279ms); buckets 3072..4096 have 8192us precision (up to ~8.6s).
pub struct LatencyHistogram
{
    counts: Vec<u64>,
    total: u64,
    sum_us: u64,
    max_us: u64,
}

impl LatencyHistogram
{
    pub fn new() -> LatencyHistogram
    {
        return LatencyHistogram {
            counts: vec![0; 4096],
            total: 0,
            sum_us: 0,
            max_us: 0,
        };
    }

    pub fn record(&mut self, latency_us: u64)
    {
        let bucket = us_to_bucket(latency_us);
        self.counts[bucket] += 1;
        self.total += 1;
        self.sum_us += latency_us;
        if latency_us > self.max_us
        {
            self.max_us = latency_us;
        }
    }

    pub fn merge_from(&mut self, other: &LatencyHistogram)
    {
        for index in 0..self.counts.len()
        {
            self.counts[index] += other.counts[index];
        }
        self.total += other.total;
        self.sum_us += other.sum_us;
        if other.max_us > self.max_us
        {
            self.max_us = other.max_us;
        }
    }

    pub fn reset(&mut self)
    {
        self.counts.fill(0);
        self.total = 0;
        self.sum_us = 0;
        self.max_us = 0;
    }

    pub fn max_us(&self) -> u64
    {
        return self.max_us;
    }

    /// Exact arithmetic mean of every recorded latency (not derived from the buckets).
    pub fn mean_us(&self) -> u64
    {
        if self.total == 0
        {
            return 0;
        }
        return self.sum_us / self.total;
    }

    pub fn percentile_us(&self, percentile: f64) -> u64
    {
        if self.total == 0
        {
            return 0;
        }
        let target = ((self.total as f64) * percentile).ceil() as u64;
        let mut cumulative: u64 = 0;
        for index in 0..self.counts.len()
        {
            cumulative += self.counts[index];
            if cumulative >= target
            {
                return bucket_to_us(index);
            }
        }
        return self.max_us;
    }
}

fn us_to_bucket(us: u64) -> usize
{
    if us < 1024
    {
        return us as usize;
    }
    let shifted_1 = (us - 1024) >> 4;
    if shifted_1 < 1024
    {
        return 1024 + (shifted_1 as usize);
    }
    let shifted_2 = (us - 1024 - (1024 << 4)) >> 8;
    if shifted_2 < 1024
    {
        return 2048 + (shifted_2 as usize);
    }
    let base_3 = 1024 + (1024 << 4) + (1024 << 8);
    let shifted_3 = (us.saturating_sub(base_3)) >> 13;
    if shifted_3 < 1024
    {
        return 3072 + (shifted_3 as usize);
    }
    return 4095;
}

fn bucket_to_us(bucket: usize) -> u64
{
    if bucket < 1024
    {
        return bucket as u64;
    }
    if bucket < 2048
    {
        return 1024 + (((bucket - 1024) as u64) << 4);
    }
    if bucket < 3072
    {
        return 1024 + (1024 << 4) + (((bucket - 2048) as u64) << 8);
    }
    return 1024 + (1024 << 4) + (1024 << 8) + (((bucket - 3072) as u64) << 13);
}
