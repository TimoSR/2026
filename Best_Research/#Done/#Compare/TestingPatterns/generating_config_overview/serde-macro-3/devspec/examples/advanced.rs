// Level 4 (Advanced): Realistic config versioning across environments (`dev`, `staging`, `prod`),
// tuned values, added fields, and a breaking layout change without copying unchanged fields by hand.
// Generates `config/advanced.json` nested as `env -> version`:
// - `dev`: `v1`, `v2`
// - `staging`: `v1.2`, `v2`
// - `prod`: `v1`, `v1.1`, `v1.2`, `v2` (where `v2` replaces single `broker` with multi-region `brokers`
//   carrying every shared field over in one line via `#[serde(flatten)] pub common`)
//
// Also shows runtime overrides (which stay local and do not alter the compiled JSON snapshot)
// and explicit error handling via `devspec::try_generate()`.

use devspec;
use serde;

// -----------------------------------------------------------------------------
// v1, v1.1, v1.2 — Shared `WorkerConfig` layout
// -----------------------------------------------------------------------------

// prod v1: Initial production defaults.
#[devspec::config(env = prod, version = 1)]
pub const CONFIG_V1: WorkerConfig = WorkerConfig {
    common: CommonWorkerConfig {
        service_name: "order-worker",
        queues: &[
            QueueBinding {
                name: "critical",
                priority: QueuePriority::High,
                concurrency: 4,
                visibility_timeout_seconds: 60,
            },
            QueueBinding {
                name: "default",
                priority: QueuePriority::Normal,
                concurrency: 2,
                visibility_timeout_seconds: 120,
            },
        ],
        retry: RetryPolicy {
            max_attempts: 3,
            backoff: BackoffMode::Fixed { delay_seconds: 5 },
        },
        telemetry: TelemetryConfig {
            enable_metrics: true,
            metrics_bind_address: "127.0.0.1:9100",
            log_level: LogLevel::Info,
        },
        circuit_breaker: None,
        dead_letter: None,
    },
    broker: BrokerEndpoint {
        region: "eu-west-1",
        url: "amqps://broker-eu.internal:5671",
        role: BrokerRole::Primary,
        auth_token_environment_variable: "BROKER_EU_TOKEN",
    },
};

// prod v1.1: Same layout, tuned inputs (higher concurrency + exponential backoff).
#[devspec::config(env = prod, version = 1.1)]
pub const CONFIG_V1_1: WorkerConfig = WorkerConfig {
    common: CommonWorkerConfig {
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
        ],
        retry: RetryPolicy {
            max_attempts: 5,
            backoff: BackoffMode::Exponential {
                base_seconds: 2,
                max_seconds: 60,
            },
        },
        ..CONFIG_V1.common
    },
    ..CONFIG_V1
};

// prod v1.2: Same layout, adding optional `circuit_breaker` and `dead_letter` fields.
#[devspec::config(env = prod, version = 1.2)]
pub const CONFIG_V1_2: WorkerConfig = WorkerConfig {
    common: CommonWorkerConfig {
        circuit_breaker: Some(CircuitBreaker {
            failure_threshold: 10,
            open_duration_seconds: 45,
            half_open_probe_count: 3,
        }),
        dead_letter: Some(DeadLetterConfig {
            queue_name: "jobs.dead-letter",
            retention_days: 14,
            alert_webhook_environment_variable: "DLQ_ALERT_WEBHOOK_URL",
        }),
        ..CONFIG_V1_1.common
    },
    ..CONFIG_V1_1
};

// dev v1: Local broker + debug logs reusing `WorkerConfig`.
#[devspec::config(env = dev, version = 1)]
pub const CONFIG_DEV_V1: WorkerConfig = WorkerConfig {
    common: CommonWorkerConfig {
        telemetry: TelemetryConfig {
            log_level: LogLevel::Debug,
            ..CONFIG_V1.common.telemetry
        },
        ..CONFIG_V1.common
    },
    broker: BrokerEndpoint {
        region: "local",
        url: "amqp://127.0.0.1:5672",
        role: BrokerRole::Primary,
        auth_token_environment_variable: "BROKER_LOCAL_TOKEN",
    },
};

// staging v1.2: Mirrors prod v1.2 on the single EU broker.
#[devspec::config(env = staging, version = 1.2)]
pub const CONFIG_STAGING_V1_2: WorkerConfig = WorkerConfig {
    ..CONFIG_V1_2
};

// -----------------------------------------------------------------------------
// v2 (current) — Breaking change: single `broker` becomes multi-region `brokers`,
// with per-environment configs (`dev`, `staging`, `prod`).
// `#[serde(flatten)] pub common` carries all shared fields over in one line
// while keeping the generated JSON flat (no `"common"` wrapper).
// -----------------------------------------------------------------------------

#[devspec::config(env = dev, version = 2)]
pub const CONFIG_DEV: WorkerConfigV2 = WorkerConfigV2 {
    common: CONFIG_DEV_V1.common,
    brokers: &[CONFIG_DEV_V1.broker],
};

#[devspec::config(env = staging, version = 2)]
pub const CONFIG_STAGING: WorkerConfigV2 = WorkerConfigV2 {
    common: CONFIG_STAGING_V1_2.common,
    brokers: &[CONFIG_STAGING_V1_2.broker],
};

#[devspec::config(env = prod, version = 2)]
pub const CONFIG_PROD: WorkerConfigV2 = WorkerConfigV2 {
    common: CONFIG_V1_2.common,
    brokers: &[
        CONFIG_V1_2.broker,
        BrokerEndpoint {
            region: "us-east-1",
            url: "amqps://broker-us.internal:5671",
            role: BrokerRole::Failover,
            auth_token_environment_variable: "BROKER_US_TOKEN",
        },
    ],
};

pub const CONFIG: WorkerConfigV2 = CONFIG_PROD;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WorkerConfig
{
    #[serde(flatten)]
    pub common: CommonWorkerConfig,
    pub broker: BrokerEndpoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WorkerConfigV2
{
    #[serde(flatten)]
    pub common: CommonWorkerConfig,
    pub brokers: &'static [BrokerEndpoint],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CommonWorkerConfig
{
    pub service_name: &'static str,
    pub queues: &'static [QueueBinding],
    pub retry: RetryPolicy,
    pub telemetry: TelemetryConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circuit_breaker: Option<CircuitBreaker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dead_letter: Option<DeadLetterConfig>,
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
    config: WorkerConfigV2,
}

impl WorkerRuntime
{
    pub fn new(config: WorkerConfigV2) -> Self
    {
        return Self { config };
    }

    pub fn describe(&self)
    {
        let mut total_concurrency: u32 = 0;
        for queue in self.config.common.queues
        {
            total_concurrency += queue.concurrency;
        }

        println!(
            "advanced: service={} brokers={} queues={} total_concurrency={} log_level={:?}",
            self.config.common.service_name,
            self.config.brokers.len(),
            self.config.common.queues.len(),
            total_concurrency,
            self.config.common.telemetry.log_level,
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
    // the compiled defaults declared in CONFIG_V1, CONFIG_V1_1, CONFIG_V1_2, and CONFIG.
    let runtime_config = WorkerConfigV2 {
        common: CommonWorkerConfig {
            telemetry: TelemetryConfig {
                log_level: LogLevel::Debug,
                ..CONFIG.common.telemetry
            },
            ..CONFIG.common
        },
        ..CONFIG
    };

    let runtime = WorkerRuntime::new(runtime_config);
    runtime.describe();
}
