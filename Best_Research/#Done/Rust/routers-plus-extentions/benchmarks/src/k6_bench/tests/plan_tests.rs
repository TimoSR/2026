//! How a harness workload becomes the plan file `k6/harness_workload.js` reads.
//!
//! The plan is the only thing the two load generators share, so these tests pin down what is in
//! it: the same request cycle the harness's own clients send, and the load shape in the
//! harness's own terms.

use crate::k6_bench::plan;
use crate::traffic;

/// Describe the run, then render it. The k6 script gets the server address, the load shape and
/// the request cycle as one JSON document.
#[test]
fn render_a_plan_for_a_fixed_request_budget()
{
    let workload_plan = plan::WorkloadPlan {
        base_url: String::from("http://127.0.0.1:3701"),
        workload: plan::Workload::RequestBudget {
            clients: 64,
            total_requests: 1_000_000,
            max_seconds: 180,
        },
        requests: vec![
            plan::PlannedRequest {
                path: String::from("/health"),
                expected_status: 200,
            },
            plan::PlannedRequest {
                path: String::from("/not-found/95"),
                expected_status: 404,
            },
        ],
    };

    let plan_json = plan::render_plan_json(&workload_plan);

    #[rustfmt::skip]
    let expected_json = concat!(
        "{\n",
        "  \"baseUrl\": \"http://127.0.0.1:3701\",\n",
        "  \"workload\": { \"kind\": \"request_budget\", \"clients\": 64, \"totalRequests\": 1000000, \"maxSeconds\": 180 },\n",
        "  \"requests\": [\n",
        "    { \"path\": \"/health\", \"expectedStatus\": 200 },\n",
        "    { \"path\": \"/not-found/95\", \"expectedStatus\": 404 }\n",
        "  ]\n",
        "}\n",
    );
    assert_eq!(plan_json, expected_json);
}

/// A harness traffic graph is replayed step for step: one client count per 250 ms bucket.
#[test]
fn replay_a_traffic_graph_as_a_client_staircase()
{
    let profiles = traffic::build_known_traffic_profiles();
    let flash_crowd = &profiles[1];

    let workload = plan::client_steps_from_profile(flash_crowd);

    let plan::Workload::ClientSteps {
        step_milliseconds,
        clients_per_step,
    } = workload
    else
    {
        panic!("a traffic graph must become a client staircase");
    };
    assert_eq!(step_milliseconds, 250);
    assert_eq!(clients_per_step.len(), flash_crowd.steps.len());
    assert_eq!(clients_per_step[0], 8, "baseline");
    assert_eq!(clients_per_step[8], 128, "spike");
    assert_eq!(clients_per_step[18], 48, "aftershock");
    assert_eq!(clients_per_step[24], 8, "recovery");
}

/// Matrix: every load shape and the `workload` object the k6 script switches on.
#[test]
fn matrix_workload_kinds()
{
    struct WorkloadCase
    {
        scenario: &'static str,
        workload: plan::Workload,
        expected_workload_json: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        WorkloadCase { scenario: "client staircase", workload: plan::Workload::ClientSteps { step_milliseconds: 250, clients_per_step: vec![1, 1, 4] },                       expected_workload_json: "{ \"kind\": \"client_steps\", \"stepMilliseconds\": 250, \"clientsPerStep\": [1, 1, 4] }" },
        WorkloadCase { scenario: "request budget",   workload: plan::Workload::RequestBudget { clients: 8, total_requests: 3_000, max_seconds: 180 },                         expected_workload_json: "{ \"kind\": \"request_budget\", \"clients\": 8, \"totalRequests\": 3000, \"maxSeconds\": 180 }" },
        WorkloadCase { scenario: "arrival rate",     workload: plan::Workload::ArrivalRate { requests_per_second: 20_000, duration_seconds: 5, max_clients: 256 },            expected_workload_json: "{ \"kind\": \"arrival_rate\", \"requestsPerSecond\": 20000, \"durationSeconds\": 5, \"maxClients\": 256 }" },
    ];

    for case in matrix
    {
        let workload_plan = plan::WorkloadPlan {
            base_url: String::from("http://127.0.0.1:3701"),
            workload: case.workload,
            requests: Vec::new(),
        };

        let plan_json = plan::render_plan_json(&workload_plan);

        let expected_line = format!("  \"workload\": {},\n", case.expected_workload_json);
        assert!(
            plan_json.contains(&expected_line),
            "{}: {plan_json}",
            case.scenario
        );
    }
}

/// Matrix: the tiers of the 100-request traffic cycle, by the slot each tier starts and ends on.
/// These rows also guard the cycle itself: a changed formula changes what every run measures.
#[test]
fn matrix_traffic_cycle_tiers()
{
    struct CycleCase
    {
        tier: &'static str,
        slot: usize,
        expected_path: &'static str,
        expected_status: u16,
    }

    #[rustfmt::skip]
    let matrix = [
        CycleCase { tier: "hot, first",        slot: 0,  expected_path: "/api/v1/resource_0/0",   expected_status: 200 },
        CycleCase { tier: "hot, last",         slot: 54, expected_path: "/api/v1/resource_4/6",   expected_status: 200 },
        CycleCase { tier: "warm, first",       slot: 55, expected_path: "/api/v1/resource_30/7",  expected_status: 200 },
        CycleCase { tier: "warm, last",        slot: 74, expected_path: "/api/v1/resource_28/2",  expected_status: 200 },
        CycleCase { tier: "cold, first",       slot: 75, expected_path: "/api/v1/resource_325/3", expected_status: 200 },
        CycleCase { tier: "cold, last",        slot: 89, expected_path: "/api/v1/resource_259/1", expected_status: 200 },
        CycleCase { tier: "health, first",     slot: 90, expected_path: "/health",                expected_status: 200 },
        CycleCase { tier: "health, last",      slot: 94, expected_path: "/health",                expected_status: 200 },
        CycleCase { tier: "404 miss, first",   slot: 95, expected_path: "/not-found/95",          expected_status: 404 },
        CycleCase { tier: "404 miss, last",    slot: 99, expected_path: "/not-found/99",          expected_status: 404 },
    ];

    let requests = plan::zipfian_requests(500);
    assert_eq!(requests.len(), 100);

    for case in matrix
    {
        let request = &requests[case.slot];
        assert_eq!(request.path, case.expected_path, "{}", case.tier);
        assert_eq!(
            request.expected_status, case.expected_status,
            "{}",
            case.tier
        );
    }
}

/// Both load generators send the same cycle: every request the harness's own clients put on the
/// wire is the plan's path for that slot.
#[test]
fn harness_clients_and_k6_replay_the_same_cycle()
{
    let host = "127.0.0.1:3701";
    let harness_requests = traffic::build_zipfian_request_table(host, 500);
    let planned_requests = plan::zipfian_requests(500);

    assert_eq!(harness_requests.len(), planned_requests.len());
    for slot in 0..planned_requests.len()
    {
        let planned_path = &planned_requests[slot].path;
        let expected_bytes = format!("GET {planned_path} HTTP/1.1\r\nHost: {host}\r\n\r\n");
        assert_eq!(
            harness_requests[slot],
            expected_bytes.as_bytes(),
            "slot {slot}"
        );
    }
}

/// Matrix: text that needs escaping before it can sit inside a JSON string.
#[test]
fn matrix_json_escaping()
{
    struct EscapeCase
    {
        scenario: &'static str,
        text: &'static str,
        expected: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        EscapeCase { scenario: "plain path",       text: "/api/v1/resource_0/0", expected: "/api/v1/resource_0/0" },
        EscapeCase { scenario: "double quote",     text: "say \"hi\"",           expected: "say \\\"hi\\\"" },
        EscapeCase { scenario: "Windows path",     text: "C:\\Temp\\plan.json",  expected: "C:\\\\Temp\\\\plan.json" },
        EscapeCase { scenario: "line break",       text: "one\ntwo",             expected: "one\\ntwo" },
        EscapeCase { scenario: "control character", text: "bell\u{7}",           expected: "bell\\u0007" },
    ];

    for case in matrix
    {
        let escaped = plan::escape_json_text(case.text);
        assert_eq!(escaped, case.expected, "{}", case.scenario);
    }
}
