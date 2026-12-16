use crate::traffic::GraphRunResult;

/// Prints a compact side-by-side ASCII time-series sparkline & stats table for one traffic graph.
pub fn print_graph_comparison(runs: &[GraphRunResult])
{
    if runs.is_empty()
    {
        return;
    }

    println!();
    println!("=== Traffic Graph: {} ===", runs[0].graph_name);
    println!(
        "{:<18} {:>12} {:>12} {:>12} {:>10} {:>10} {:>10} {:>8}",
        "Version", "Total Reqs", "Avg req/s", "Peak req/s", "p50 us", "p95 us", "p99 us", "Errors"
    );
    println!("{}", "-".repeat(98));

    let mut global_peak_rps: f64 = 1.0;
    for run in runs
    {
        if run.peak_rps > global_peak_rps
        {
            global_peak_rps = run.peak_rps;
        }
        println!(
            "{:<18} {:>12} {:>12.0} {:>12.0} {:>10} {:>10} {:>10} {:>8}",
            run.version,
            run.total_requests,
            run.avg_rps,
            run.peak_rps,
            run.overall_p50_us,
            run.overall_p95_us,
            run.overall_p99_us,
            run.total_errors
        );
    }

    println!();
    println!(
        "Throughput curve over time (scaled to peak {:.0} req/s):",
        global_peak_rps
    );
    let bars: [char; 8] = ['_', '.', '-', '=', '+', '*', '#', '@'];

    // Target concurrency profile bar (from the highest-concurrency run).
    if let Some(reference) = runs.last()
    {
        let mut max_clients: usize = 1;
        for bucket in &reference.buckets
        {
            if bucket.target_clients > max_clients
            {
                max_clients = bucket.target_clients;
            }
        }
        let mut shape = String::with_capacity(reference.buckets.len());
        for bucket in &reference.buckets
        {
            let ratio = (bucket.target_clients as f64) / (max_clients as f64);
            let level = ((ratio * 7.0).round() as usize).min(7);
            shape.push(bars[level]);
        }
        println!("  {:<18} |{}| (target load shape)", "LOAD SHAPE", shape);
    }

    for run in runs
    {
        let mut line = String::with_capacity(run.buckets.len());
        for bucket in &run.buckets
        {
            if bucket.rps <= 0.5
            {
                line.push(' ');
            }
            else
            {
                let ratio = (bucket.rps / global_peak_rps).clamp(0.0, 1.0);
                let level = ((ratio * 7.0).round() as usize).min(7);
                line.push(bars[level]);
            }
        }
        println!(
            "  {:<18} |{}| (peak {:>7.0} req/s)",
            run.version, line, run.peak_rps
        );
    }
}
