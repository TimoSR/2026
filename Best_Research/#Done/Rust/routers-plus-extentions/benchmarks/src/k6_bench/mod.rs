//! Cross-check of the harness's own load generator against k6 (`cargo run --release -- k6`).
//!
//! The harness measures the servers with clients it wrote itself. This module replays the same
//! workloads with k6, an independent load generator, so the two sets of numbers can be compared
//! and a mistake in either one shows up as a disagreement.

/// The run itself: which scenarios, in which order, measured by which generator.
mod comparison;
/// The plan file the k6 script reads (server address, request cycle, load shape).
mod plan;
/// Tables on the console and the JSON results file.
mod report;
/// Finding k6, running it once and reading its numbers back.
mod runner;

#[cfg(test)]
mod tests;

pub use comparison::K6ComparisonOptions;
pub use comparison::run_k6_comparison;
