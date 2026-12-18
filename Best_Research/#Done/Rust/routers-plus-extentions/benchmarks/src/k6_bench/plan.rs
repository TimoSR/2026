//! The plan file handed to `k6/harness_workload.js`: where the server is, which requests to
//! replay and what load shape to drive. Written as JSON because k6 scripts read JSON natively.

use std::fs;
use std::path;

use crate::traffic;

/// The load shape of one run, in the harness's own terms. The k6 script maps each kind to the
/// matching k6 executor.
pub(crate) enum Workload
{
    /// A staircase of concurrent keep-alive clients, one value per fixed-length step.
    ClientSteps
    {
        step_milliseconds: u64,
        clients_per_step: Vec<usize>,
    },
    /// A fixed number of keep-alive clients sharing a fixed request budget.
    RequestBudget
    {
        clients: usize,
        total_requests: u64,
        max_seconds: u64,
    },
    /// Requests started on a fixed schedule, spread over a fixed pool of keep-alive clients.
    ArrivalRate
    {
        requests_per_second: u64,
        duration_seconds: u64,
        max_clients: usize,
    },
}

/// One request of the traffic cycle and the status a correct server answers it with.
pub(crate) struct PlannedRequest
{
    pub path: String,
    pub expected_status: u16,
}

pub(crate) struct WorkloadPlan
{
    pub base_url: String,
    pub workload: Workload,
    pub requests: Vec<PlannedRequest>,
}

/// The harness's Zipfian traffic cycle as plan requests.
pub(crate) fn zipfian_requests(route_count: usize) -> Vec<PlannedRequest>
{
    let paths = traffic::build_zipfian_path_table(route_count);
    let mut requests: Vec<PlannedRequest> = Vec::with_capacity(paths.len());
    for path in paths
    {
        let expected_status = traffic::expected_status_for_zipfian_path(&path);
        let request = PlannedRequest {
            path,
            expected_status,
        };
        requests.push(request);
    }
    return requests;
}

/// The client staircase of a harness traffic profile. Stalled (Slowloris) sockets are not part
/// of the plan: k6 cannot hold a half-sent request open.
pub(crate) fn client_steps_from_profile(profile: &traffic::TrafficProfile) -> Workload
{
    let mut clients_per_step: Vec<usize> = Vec::with_capacity(profile.steps.len());
    for step in &profile.steps
    {
        clients_per_step.push(step.active_clients);
    }
    let workload = Workload::ClientSteps {
        step_milliseconds: profile.bucket_ms,
        clients_per_step,
    };
    return workload;
}

pub(crate) fn write_plan_file(plan_path: &path::Path, plan: &WorkloadPlan) -> Result<(), String>
{
    let plan_json = render_plan_json(plan);
    if let Err(error) = fs::write(plan_path, plan_json)
    {
        let shown_path = plan_path.display();
        let message = format!("could not write k6 plan file {shown_path}: {error}");
        return Err(message);
    }
    return Ok(());
}

// Macro suggestion: a derive (procedural) macro such as serde's `Serialize` would generate this
// rendering; it is written by hand to keep the benchmark crate free of external dependencies.
pub(crate) fn render_plan_json(plan: &WorkloadPlan) -> String
{
    let base_url = escape_json_text(&plan.base_url);
    let workload_json = render_workload_json(&plan.workload);

    let mut json = String::with_capacity(8 * 1024);
    json.push_str("{\n");

    let base_url_line = format!("  \"baseUrl\": \"{base_url}\",\n");
    json.push_str(&base_url_line);

    let workload_line = format!("  \"workload\": {workload_json},\n");
    json.push_str(&workload_line);

    json.push_str("  \"requests\": [\n");
    for index in 0..plan.requests.len()
    {
        let request = &plan.requests[index];
        let path = escape_json_text(&request.path);
        let expected_status = request.expected_status;
        let separator = if index + 1 < plan.requests.len()
        {
            ","
        }
        else
        {
            ""
        };
        let request_line = format!(
            "    {{ \"path\": \"{path}\", \"expectedStatus\": {expected_status} }}{separator}\n"
        );
        json.push_str(&request_line);
    }
    json.push_str("  ]\n");
    json.push_str("}\n");
    return json;
}

fn render_workload_json(workload: &Workload) -> String
{
    match workload
    {
        Workload::ClientSteps {
            step_milliseconds,
            clients_per_step,
        } =>
        {
            let mut clients_json = String::with_capacity(clients_per_step.len() * 4);
            for index in 0..clients_per_step.len()
            {
                if index > 0
                {
                    clients_json.push_str(", ");
                }
                let clients_text = clients_per_step[index].to_string();
                clients_json.push_str(&clients_text);
            }
            let workload_json = format!(
                "{{ \"kind\": \"client_steps\", \"stepMilliseconds\": {step_milliseconds}, \"clientsPerStep\": [{clients_json}] }}"
            );
            return workload_json;
        }
        Workload::RequestBudget {
            clients,
            total_requests,
            max_seconds,
        } =>
        {
            let workload_json = format!(
                "{{ \"kind\": \"request_budget\", \"clients\": {clients}, \"totalRequests\": {total_requests}, \"maxSeconds\": {max_seconds} }}"
            );
            return workload_json;
        }
        Workload::ArrivalRate {
            requests_per_second,
            duration_seconds,
            max_clients,
        } =>
        {
            let workload_json = format!(
                "{{ \"kind\": \"arrival_rate\", \"requestsPerSecond\": {requests_per_second}, \"durationSeconds\": {duration_seconds}, \"maxClients\": {max_clients} }}"
            );
            return workload_json;
        }
    }
}

/// Escapes the characters JSON does not allow inside a string literal.
pub(crate) fn escape_json_text(text: &str) -> String
{
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars()
    {
        match character
        {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if (control as u32) < 0x20 =>
            {
                let code_point = control as u32;
                let escape_sequence = format!("\\u{code_point:04x}");
                escaped.push_str(&escape_sequence);
            }
            other => escaped.push(other),
        }
    }
    return escaped;
}
