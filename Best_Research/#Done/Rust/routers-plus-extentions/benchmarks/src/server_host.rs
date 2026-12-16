use std::process;

use router_original;
use router_std_optimized;
use router_tokio_hyper;

struct BenchStore
{
    names: Vec<String>,
}

impl BenchStore
{
    fn sample() -> BenchStore
    {
        return BenchStore {
            names: vec![
                String::from("alice"),
                String::from("bob"),
                String::from("charlie"),
                String::from("diana"),
                String::from("eve"),
                String::from("frank"),
                String::from("grace"),
                String::from("heidi"),
            ],
        };
    }
}

macro_rules! build_and_serve_version {
    ($crate_name:ident, $address:expr, $route_count:expr) => {{
        fn list_users(services: &$crate_name::Services, _params: &[&str]) -> $crate_name::Response
        {
            let Some(store) = services.get::<BenchStore>()
            else
            {
                return $crate_name::Response::internal_error("missing store");
            };
            let mut body = String::with_capacity(96);
            let mut index: usize = 0;
            for name in &store.names
            {
                body.push_str(&index.to_string());
                body.push_str(": ");
                body.push_str(name);
                body.push('\n');
                index += 1;
            }
            return $crate_name::Response::ok(body);
        }

        fn get_resource(services: &$crate_name::Services, params: &[&str])
        -> $crate_name::Response
        {
            let Some(store) = services.get::<BenchStore>()
            else
            {
                return $crate_name::Response::internal_error("missing store");
            };
            let Ok(id) = params[0].parse::<usize>()
            else
            {
                return $crate_name::Response::bad_request("invalid id");
            };
            let Some(name) = store.names.get(id % store.names.len())
            else
            {
                return $crate_name::Response::not_found("no such user");
            };
            return $crate_name::Response::ok(format!("user {name}"));
        }

        let mut server = $crate_name::Router::default()
            .add_service(BenchStore::sample())
            .route_method("GET", "/users", list_users)
            .route_method("GET", "/users/{id}", get_resource);

        for index in 0..$route_count
        {
            let pattern = format!("/api/v1/resource_{index}/{{id}}");
            server = server.route_method("GET", &pattern, get_resource);
        }

        server.serve($address);
    }};
}

/// Runs a dedicated benchmark server subprocess for `version` (`v1`, `v2`, `v3`) on `address`.
pub fn run_server_host(version: &str, address: &str, route_count: usize)
{
    match version
    {
        "v1" | "01-original" =>
        {
            build_and_serve_version!(router_original, address, route_count);
        }
        "v2" | "02-std-optimized" =>
        {
            build_and_serve_version!(router_std_optimized, address, route_count);
        }
        "v3" | "03-tokio-hyper" =>
        {
            build_and_serve_version!(router_tokio_hyper, address, route_count);
        }
        other =>
        {
            eprintln!("unknown server version: {other}");
            process::exit(2);
        }
    }
}
