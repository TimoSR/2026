// Replays one benchmark-harness workload with k6, so the harness's own load generator can be
// checked against an independent tool.
//
// The harness (`cargo run --release -- k6`) writes a plan file per run and starts k6 with:
//
//   k6 run --quiet --no-usage-report
//          -e BENCH_PLAN_FILE=<plan.json> -e BENCH_RESULT_FILE=<result.txt> harness_workload.js
//
// The plan carries the server address, the harness's 100-request traffic cycle and the load
// shape, so the request mix and the client curve are defined in one place (`src/traffic.rs`).
//
// k6 requires three export names in this file: `options`, the default function (one iteration
// of one virtual user) and `handleSummary`. Everything else is private to the file.

import * as http from 'k6/http'
import * as metrics from 'k6/metrics'

// ---------------------------------------------------------------------------------------------
// Static configuration
// ---------------------------------------------------------------------------------------------

// `open` is k6's init-time file reader; the plan is loaded once per virtual user.
const plan = JSON.parse(open(__ENV.BENCH_PLAN_FILE))

const resultFilePath = __ENV.BENCH_RESULT_FILE

// Latency statistics k6 computes for every trend metric in the end-of-test summary.
const summaryTrendStatistics = ['avg', 'min', 'med', 'p(95)', 'p(99)', 'p(99.9)', 'max']

// Tags k6 attaches to every sample. `url` and `name` are left out on purpose: they would give
// every distinct URL of the traffic cycle its own time series, which this comparison never reads.
const sampleTags = ['status', 'expected_response', 'error_code', 'scenario']

// The traffic cycle contains deliberate misses, so 404 is an expected answer and must not be
// counted by k6 as a failed request.
const expectedStatusCodes = http.expectedStatuses(200, 404)

// Each virtual user starts at a different offset in the traffic cycle, as harness workers do.
const cursorStridePerVirtualUser = 13

// ---------------------------------------------------------------------------------------------
// Load shape
// ---------------------------------------------------------------------------------------------

/// A staircase of concurrent clients, one value per fixed-length step (the harness's traffic
/// graphs). A zero-length stage makes k6 jump to the next level instead of ramping linearly.
function buildClientStepsScenario(workload)
{
    const stages = []
    let heldClients = workload.clientsPerStep[0]
    let heldSteps = 0

    for (const clients of workload.clientsPerStep)
    {
        if (clients === heldClients)
        {
            heldSteps += 1
            continue
        }
        stages.push({ duration: `${heldSteps * workload.stepMilliseconds}ms`, target: heldClients })
        stages.push({ duration: '0s', target: clients })
        heldClients = clients
        heldSteps = 1
    }
    stages.push({ duration: `${heldSteps * workload.stepMilliseconds}ms`, target: heldClients })

    const scenario = {
        executor: 'ramping-vus',
        startVUs: workload.clientsPerStep[0],
        stages: stages,
        gracefulRampDown: '0s',
        gracefulStop: '2s',
    }
    return scenario
}

/// A fixed number of clients sharing a fixed request budget (the harness's endurance tests).
function buildRequestBudgetScenario(workload)
{
    const scenario = {
        executor: 'shared-iterations',
        vus: workload.clients,
        iterations: workload.totalRequests,
        maxDuration: `${workload.maxSeconds}s`,
        gracefulStop: '2s',
    }
    return scenario
}

/// Requests started on a fixed schedule whether or not earlier ones have finished. The harness
/// has no equivalent: its clients send the next request only after the previous answer.
function buildArrivalRateScenario(workload)
{
    const scenario = {
        executor: 'constant-arrival-rate',
        rate: workload.requestsPerSecond,
        timeUnit: '1s',
        duration: `${workload.durationSeconds}s`,
        preAllocatedVUs: workload.maxClients,
        maxVUs: workload.maxClients,
        gracefulStop: '2s',
    }
    return scenario
}

function buildScenario(workload)
{
    if (workload.kind === 'client_steps')
    {
        return buildClientStepsScenario(workload)
    }
    if (workload.kind === 'request_budget')
    {
        return buildRequestBudgetScenario(workload)
    }
    if (workload.kind === 'arrival_rate')
    {
        return buildArrivalRateScenario(workload)
    }
    throw new Error(`unknown workload kind in plan file: ${workload.kind}`)
}

export const options = {
    discardResponseBodies: true,
    summaryTrendStats: summaryTrendStatistics,
    systemTags: sampleTags,
    scenarios: {
        harness_workload: buildScenario(plan.workload),
    },
}

http.setResponseCallback(expectedStatusCodes)

// ---------------------------------------------------------------------------------------------
// Per-virtual-user state
// ---------------------------------------------------------------------------------------------

const unexpectedStatusCount = new metrics.Counter('unexpected_status')

// `__VU` is the number k6 gives each virtual user; every virtual user has its own copy of this.
let requestCursor = (__VU * cursorStridePerVirtualUser) % plan.requests.length

/// One iteration: send the next request of the traffic cycle on this user's keep-alive
/// connection and check that the server answered with the status the route should give.
export default function ()
{
    const request = plan.requests[requestCursor]
    requestCursor += 1
    if (requestCursor === plan.requests.length)
    {
        requestCursor = 0
    }

    const response = http.get(plan.baseUrl + request.path)
    // Status 0 means no answer arrived at all; k6 already counts that as a failed request.
    const answerArrived = response.status !== 0
    if (answerArrived && response.status !== request.expectedStatus)
    {
        unexpectedStatusCount.add(1)
    }
}

// ---------------------------------------------------------------------------------------------
// Result file
// ---------------------------------------------------------------------------------------------

function metricValue(data, metricName, valueName)
{
    const metric = data.metrics[metricName]
    if (metric === undefined)
    {
        return 0
    }
    const value = metric.values[valueName]
    if (value === undefined)
    {
        return 0
    }
    return value
}

function millisecondsToMicroseconds(milliseconds)
{
    return Math.round(milliseconds * 1000)
}

/// Writes the numbers the harness compares as `name=value` lines, a format it can read without
/// a JSON parser. k6 reports times in milliseconds; the harness works in microseconds.
export function handleSummary(data)
{
    const runSeconds = data.state.testRunDurationMs / 1000
    const requests = metricValue(data, 'http_reqs', 'count')
    const requestsPerSecond = runSeconds > 0 ? requests / runSeconds : 0

    const results = {
        requests: requests,
        // For a k6 rate metric `passes` counts the samples that were true, here: failed.
        failed_requests: metricValue(data, 'http_req_failed', 'passes'),
        unexpected_statuses: metricValue(data, 'unexpected_status', 'count'),
        dropped_iterations: metricValue(data, 'dropped_iterations', 'count'),
        peak_clients: metricValue(data, 'vus_max', 'max'),
        run_seconds: runSeconds.toFixed(3),
        requests_per_second: requestsPerSecond.toFixed(1),
        latency_mean_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'avg')),
        latency_p50_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'med')),
        latency_p95_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'p(95)')),
        latency_p99_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'p(99)')),
        latency_p999_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'p(99.9)')),
        latency_max_us: millisecondsToMicroseconds(metricValue(data, 'http_req_duration', 'max')),
        iteration_mean_us: millisecondsToMicroseconds(metricValue(data, 'iteration_duration', 'avg')),
    }

    let resultText = ''
    for (const name of Object.keys(results))
    {
        resultText += `${name}=${results[name]}\n`
    }

    const outputs = {}
    outputs[resultFilePath] = resultText
    return outputs
}
