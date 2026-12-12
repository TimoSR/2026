// Level 4 (Advanced): Three evolving config versions (`v1`, `v2`, `v2.1.0`) in the same crate
// with nested structs, tagged enum payloads, slices, optional sub-configs, secret env-var refs,
// runtime overrides (which do not affect compiled JSON snapshots), and strict `try_generate()`.
// Generates `config/advanced.json` with `"v1"`, `"v2"`, and `"v2.1.0"` in numeric version order.

use devspec;
use serde;

// -----------------------------------------------------------------------------
// v1 — Single background worker pool with one queue
// -----------------------------------------------------------------------------

#[devspec::config(version = 1)]
pub const CONFIG_V1: WorkerConfigV1 = WorkerConfigV1 {
    queue_name: "jobs",
    concurrency: 4,
    poll_interval_milliseconds: 500,
    max_retries: 3,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WorkerConfigV1
{
    pub queue_name: &'static str,
    pub concurrency: u32,
    pub poll_interval_milliseconds: u64,
    pub max_retries: u32,
}

// -----------------------------------------------------------------------------
// v2 — Prioritized queues, retry backoff policy, and structured telemetry
// -----------------------------------------------------------------------------

#[devspec::config(version = 2)]
pub const CONFIG_V2: WorkerConfigV2 = WorkerConfigV2 {
    queues: &[
        QueueBinding {
            name: "critical",
            priority: QueuePriority::High,
            concurrency: 8,
            visibility_timeout_seconds: 60,
        },
        QueueBinding {
            name: "default",
            priority: QueuePriority::Normal,
            concurrency: 4,
            visibility_timeout_seconds: 120,
        },
        QueueBinding {
            name: "reports",
            priority: QueuePriority::Low,
            concurrency: 2,
            visibility_timeout_seconds: 300,
        },
    ],
    retry: RetryPolicy {
        max_attempts: 5,
        backoff: BackoffMode::Exponential {
            base_seconds: 2,
            max_seconds: 60,
        },
    },
    telemetry: TelemetryConfig {
        enable_metrics: true,
        metrics_bind_address: "127.0.0.1:9100",
        log_level: LogLevel::Info,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WorkerConfigV2
{
    pub queues: &'static [QueueBinding],
    pub retry: RetryPolicy,
    pub telemetry: TelemetryConfig,
}

// -----------------------------------------------------------------------------
// v2.1.0 (current) — Multi-region brokers, circuit breaker, dead-letter queue, secrets
// -----------------------------------------------------------------------------

#[devspec::config(version = 2.1.0)]
pub const CONFIG: WorkerConfig = WorkerConfig {
    service_name: "order-worker",
    brokers: &[
        BrokerEndpoint {
            region: "eu-west-1",
            url: "amqps://broker-eu.internal:5671",
            role: BrokerRole::Primary,
            auth_token_environment_variable: "BROKER_EU_TOKEN",
        },
        BrokerEndpoint {
            region: "us-east-1",
            url: "amqps://broker-us.internal:5671",
            role: BrokerRole::Failover,
            auth_token_environment_variable: "BROKER_US_TOKEN",
        },
    ],
    queues: &[
        QueueBinding {
            name: "critical",
            priority: QueuePriority::High,
            concurrency: 12,
            visibility_timeout_seconds: 60,
        },
        QueueBinding {
            name: "default",
            priority: QueuePriority::Normal,
            concurrency: 6,
            visibility_timeout_seconds: 120,
        },
        QueueBinding {
            name: "reports",
            priority: QueuePriority::Low,
            concurrency: 2,
            visibility_timeout_seconds: 300,
        },
    ],
    retry: RetryPolicy {
        max_attempts: 6,
        backoff: BackoffMode::Exponential {
            base_seconds: 2,
            max_seconds: 180,
        },
    },
    circuit_breaker: CircuitBreaker {
        failure_threshold: 10,
        open_duration_seconds: 45,
        half_open_probe_count: 3,
    },
    dead_letter: Some(DeadLetterConfig {
        queue_name: "jobs.dead-letter",
        retention_days: 14,
        alert_webhook_environment_variable: "DLQ_ALERT_WEBHOOK_URL",
    }),
    telemetry: TelemetryConfig {
        enable_metrics: true,
        metrics_bind_address: "127.0.0.1:9100",
        log_level: LogLevel::Info,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WorkerConfig
{
    pub service_name: &'static str,
    pub brokers: &'static [BrokerEndpoint],
    pub queues: &'static [QueueBinding],
    pub retry: RetryPolicy,
    pub circuit_breaker: CircuitBreaker,
    pub dead_letter: Option<DeadLetterConfig>,
    pub telemetry: TelemetryConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct BrokerEndpoint
{
    pub region: &'static str,
    pub url: &'static str,
    pub role: BrokerRole,
    // Store only the environment variable name so tokens never appear in generated JSON.
    pub auth_token_environment_variable: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum BrokerRole
{
    Primary,
    Failover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct QueueBinding
{
    pub name: &'static str,
    pub priority: QueuePriority,
    pub concurrency: u32,
    pub visibility_timeout_seconds: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum QueuePriority
{
    Low,
    Normal,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RetryPolicy
{
    pub max_attempts: u32,
    pub backoff: BackoffMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum BackoffMode
{
    Fixed
    {
        delay_seconds: u64,
    },
    Exponential
    {
        base_seconds: u64,
        max_seconds: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CircuitBreaker
{
    pub failure_threshold: u32,
    pub open_duration_seconds: u64,
    pub half_open_probe_count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct DeadLetterConfig
{
    pub queue_name: &'static str,
    pub retention_days: u32,
    pub alert_webhook_environment_variable: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TelemetryConfig
{
    pub enable_metrics: bool,
    pub metrics_bind_address: &'static str,
    pub log_level: LogLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum LogLevel
{
    Error,
    Warn,
    Info,
    Debug,
}

pub struct WorkerRuntime
{
    config: WorkerConfig,
}

impl WorkerRuntime
{
    pub fn new(config: WorkerConfig) -> Self
    {
        return Self { config };
    }

    pub fn describe(&self)
    {
        let mut total_concurrency: u32 = 0;
        for queue in self.config.queues
        {
            total_concurrency += queue.concurrency;
        }

        println!(
            "advanced: service={} brokers={} queues={} total_concurrency={} log_level={:?}",
            self.config.service_name,
            self.config.brokers.len(),
            self.config.queues.len(),
            total_concurrency,
            self.config.telemetry.log_level,
        );
    }
}

fn main()
{
    // Strict entry point: handle export errors explicitly instead of only logging them.
    match devspec::try_generate()
    {
        Ok(count) => println!("advanced: exported {count} module overview(s) to config/"),
        Err(error) => eprintln!("advanced: failed to export config overview: {error}"),
    }

    // Runtime overrides stay local to the instance; config/advanced.json still reflects
    // the compiled defaults declared in CONFIG_V1, CONFIG_V2, and CONFIG.
    let runtime_config = WorkerConfig {
        telemetry: TelemetryConfig {
            log_level: LogLevel::Debug,
            ..CONFIG.telemetry
        },
        ..CONFIG
    };

    let runtime = WorkerRuntime::new(runtime_config);
    runtime.describe();
}
