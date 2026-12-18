use std::env;
use std::process;

use bench_suite;

fn main()
{
    let args: Vec<String> = env::args().collect();

    // Every mode measures or serves: none of them should be slowed down by the state of the
    // window the benchmark was started from, and all of them should say which power mode the
    // machine was in.
    bench_suite::prepare_benchmark_process();

    if args.len() >= 5 && args[1] == "--serve"
    {
        let version = &args[2];
        let address = &args[3];
        let route_count = args[4].parse::<usize>().unwrap_or(500);
        bench_suite::run_server_host(version, address, route_count);
        return;
    }

    if args.len() >= 3 && args[1] == "--ab"
    {
        bench_suite::run_ab_scorecard(&args[2]);
        return;
    }

    if args.len() >= 2 && args[1] == "--dashboard"
    {
        match bench_suite::generate_dashboard_from_saved_json()
        {
            Ok(path) => println!("Generated dashboard at {}", path.display()),
            Err(error) => eprintln!("could not generate dashboard: {error}"),
        }
        return;
    }

    if args.len() >= 2 && args[1] == "k6"
    {
        let outcome = match bench_suite::K6ComparisonOptions::from_arguments(&args[2..])
        {
            Ok(options) => bench_suite::run_k6_comparison(options),
            Err(message) => Err(message),
        };
        if let Err(message) = outcome
        {
            eprintln!("{message}");
            process::exit(1);
        }
        return;
    }

    if args.len() >= 2 && args[1] == "standard"
    {
        bench_suite::run_dispatch_benchmarks();
        bench_suite::run_live_http_benchmarks();
        return;
    }

    if args.len() >= 2 && args[1] == "all"
    {
        bench_suite::run_dispatch_benchmarks();
        bench_suite::run_live_http_benchmarks();
        bench_suite::run_extreme_suite();
        return;
    }

    // Default to the extreme traffic-graph & multi-million benchmark suite.
    bench_suite::run_extreme_suite();
}
