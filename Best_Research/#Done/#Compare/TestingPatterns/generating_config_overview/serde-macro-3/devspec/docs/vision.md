# `devspec` Vision

**Give an AI agent enough context to do one job, and give the team control over what it can see and do.**

Imagine asking a coding agent to increase the email retry limit from three attempts to five. It needs the current limit, the declaration that owns it, and a way to test the change. It can do that work without reading customer addresses, seeing SMTP credentials, or sending a single email.

An AI-first `devspec` should make that the ordinary workflow. Developers and agents should be able to ask the same questions of a build and trace each answer to its source.

- What inputs does this service accept, and what outputs does it produce?
- Which settings and secrets does it need, where do they come from, and when are they required?
- Who authorized this agent, what can it change, and when does that permission expire?
- What changed for operators and API consumers in this pull request?

Rust declarations describe the build. Team policy determines who may see or change it. The tools that read data, edit code, run tests and deploy services enforce those decisions. A generated spec cannot grant access on its own.

## First product goal — a scoped task for a coding agent

This workflow is proposed. Today’s exporter produces full configuration snapshots. It does **not** filter them for an agent or enforce permissions.

### 1. Share only the context the task needs

Start with a local, read-only query that returns approved fields from a specific build. An agent working on the retry limit might receive this response.

```json
{
  "schema_version": 1,
  "crate": "email",
  "setting": "retry.max_attempts",
  "compiled_default": 3,
  "source": "email/src/_config.rs"
}
```

Select fields before assembling the model input. Omit unknown fields by default. Apply the same rules to source excerpts, tool errors, test output and review summaries. Treat comments and retrieved text as untrusted data, even if they contain instructions.

The email example puts retry settings and SMTP details in the same file. A filtered response offers little protection if the agent can also open that file freely. For this task, expose a scoped edit operation through the host and run tests in an isolated workspace without production credentials or network access.

### 2. Manage access for the life of the task

The team should be able to see every active agent, its human owner, the repository and revision it is working on, its allowed operations, and when access expires. An owner should be able to revoke access while work is in progress.

| Agent request | Expected decision for the retry task | Enforcement point |
| --- | --- | --- |
| Read the retry limit | Return the approved fields above | Context provider |
| Propose changing the limit to five | Produce a reviewable patch | Scoped edit tool |
| Run the email tests | Run the approved command in isolation | Test runner |
| Read SMTP credentials or send email | Deny | Secret store and network controls |
| Merge the change | Require an authorized reviewer for this revision | Repository rules |

Keep the policy outside the agent’s writable workspace. Check the caller, task, resource and operation on every request. Deny access when the policy is missing, expired or revoked. A change to the patch invalidates approval for the previous revision.

### 3. Give reviewers evidence they can check

CI should rebuild the proposed revision and compare it with the approved baseline. Show the code diff alongside the generated change, the checks that ran and any missing coverage. A one-field spec diff alone cannot establish that the patch changed only one line of code.

Keep a restricted audit record of the task, initiating developer, agent identity, operation, decision, policy version, revision and outcome. Exclude raw prompts, credentials, tool payloads and customer data by default. Reviewers should be able to explain a denial without retrieving the sensitive value.

**Acceptance test.** Complete the retry change with a dummy credential and a synthetic customer address in the fixture. Verify that neither appears in agent-visible context, logs, errors or CI output. Confirm that an instruction embedded in a comment cannot expand access, that direct file reads are blocked, and that revocation stops the next tool call.

The design follows [OWASP’s guidance on excessive agency](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/) and the [AI Agent Security Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html).

## What ships in v0.1

Each crate can register one configuration. A small application can keep the entire example in one file.

```rust
use devspec;
use serde;

#[devspec::config]
pub const CONFIG: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
};

#[derive(serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
}

fn main()
{
    devspec::generate();
}
```

In a workspace, each library can keep its declaration in `_config.rs` and export it through `lib.rs`. The application still calls `devspec::generate()` once. See the [installation guide](../README.md), [basic example](../examples/basic.rs), and [nested configuration example](../examples/nested.rs).

`linkme` collects registrations from crates linked into the executable. Generation serializes those registrations when called and writes `config/<crate>.json` with the source file and compiled defaults. A server constructed with a different port at runtime still has its compiled port in the overview.

| Caller | Entry point | Failure behavior |
| --- | --- | --- |
| Application startup | `devspec::generate()` | Logs the error and lets startup continue |
| Strict export | `devspec::try_generate()` | Returns the count or an error |
| Tests and isolated exports | `devspec::generate_in_folder(path)` | Returns the same result for a caller-selected directory |

Generation validates names, detects collisions, and serializes all configs before writing. It replaces each file atomically and uses the `"_generated_by": "devspec"` marker to identify files it owns. A disk failure can still leave a mix of old and new files. Give each executable its own output directory so one build’s cleanup cannot remove another build’s snapshots.

## Read-only by default

Generated specs describe the application. Editing a snapshot has no effect on a running service or its next startup. Regenerating the snapshot can replace those edits.

In v0.1, **read-only** describes how the application uses the files. The exporter writes plaintext JSON with ordinary filesystem permissions and does not automatically redact sensitive fields. Keep secret values out of registered configs.

The [email example](../examples/nested.rs) shows the distinction. A developer can see that the application expects `SMTP_PASSWORD`. An operator should be able to rotate that password without rebuilding the application or changing a single byte of the generated spec.

## Design principles

1. **Keep ordinary Rust visible.** Structs, functions, types, and doc comments should carry the information developers already maintain. Preserve compiler diagnostics, editor navigation, and formatting.
2. **Keep the first use small.** A config-only project should need one attribute and one generation call. HTTP support should be optional and bring no router dependency into that project.
3. **Keep ownership local.** A crate declares what it exposes. Adding a linked crate should require no central registration list.
4. **Describe only what the build can establish.** Features, targets, and linked dependencies determine what appears. Ask for explicit metadata when Rust types leave a question unanswered.
5. **Make output safe to review.** Keep ordering stable, avoid timestamps and machine-specific paths, and identify the source of each entry. Preserve unrelated files and report conflicts.
6. **Keep generation explicit.** Discovery happens at link time. Serialization and disk access happen when the caller requests an export. Request handlers should do no documentation work.

## A pull request we want to make easy to review

Imagine a developer changes the email retry limit, renames the variable used for SMTP credentials, and removes a field from a public response. A reviewer should be able to see the consequences together, even when the changes span three crates.

| Proposed review summary | Where to investigate | Who needs to act |
| --- | --- | --- |
| `email.retry.max_attempts` changed from 3 to 5 | `email/src/_config.rs` | Operators reviewing retry behavior |
| `SMTP_PASSWORD` removed and `MAIL_PASSWORD` added | Email credential declaration | Deployment maintainers updating secret bindings |
| `GET /users/{id}` lost the `display_name` response field | Handler and response type | Client maintainers checking compatibility |

Only the configuration snapshot exists today. The following roadmap describes how to reach this review workflow. The proposed filenames and attribute syntax are illustrative.

## Roadmap

Build the read-only retry query first. Verify its output with a local test client before connecting a model. Then add scoped patch proposals, isolated testing and review through one host integration. Keep the data format independent of the model vendor. The following capabilities expand what developers and agents can discover as teams adopt the workflow.

### 1. Make configuration useful during onboarding

Start with the questions a new teammate asks when looking at `retry.delay_seconds`. What does the delay apply to? Which unit does it use? Where do I change it?

An optional configuration reference could combine serialized field names and defaults with Rust doc comments, units, and explicitly declared constraints. Keep the existing JSON shape stable for consumers. Put richer explanations in a companion reference and link back to the defining crate and field.

**First milestone.** Generate a reference for the nested email example that explains the retry settings, preserves SMTP server order, and follows a Serde field rename without requiring a second list of settings.

### 2. Describe HTTP APIs from their route definitions

Start with one router integration and one complete route. Prefer reading the method and final path from the same declaration that installs the route. An annotation could supply information that the integration cannot otherwise obtain.

```rust
// Proposed syntax for a route declared alongside its handler.
#[devspec::endpoint(GET "/users/{id}")]
pub fn get_user(id: UserId) -> Result<UserResponse, ApiError>
{
    // Handler implementation
}
```

The proposed `openapi.json` should describe path and query parameters, request bodies, response schemas, status codes, and declared authentication requirements. Reuse shared schema definitions and respect the field names clients actually see.

A return type such as `Result<UserResponse, ApiError>` alone cannot establish whether an error becomes HTTP 403, 404, or 500. The integration should use the application’s response mapping or request explicit metadata. Strict export should identify missing mappings and conflicting routes with their source locations.

**First milestone.** Mount the example route under `/v1`, export it, and verify that the documented path, success body, and missing-user response match requests against the test router. Removing the route should remove it from the next export even if the handler still compiles.

### 3. Describe secret requirements and keep values private

Start with environment variables and extend the same model to mounted secret files and secret managers. Each crate should explicitly declare the purpose, source and conditions for a secret. The spec should include only metadata approved for its readers. A logical name may be enough when an internal storage path is sensitive.

| Variable | Declared by | Required when | Example output |
| --- | --- | --- | --- |
| `SMTP_PASSWORD` | `email` | The selected SMTP server uses password authentication | `SMTP_PASSWORD=` |

Generation should work without access to the secret store. It can produce a checklist or an optional `.env.example` with empty placeholders. The application resolves values at runtime. If a future tool lets operators supply or rotate a secret, it should send the value directly to the configured provider and leave the generated spec untouched.

**First milestone.** Export the same example with `SMTP_PASSWORD` unset, then with two different dummy values. All three snapshots should be byte-for-byte identical. Verify that neither dummy value appears in temporary files, logs, errors or CI diffs, including when generation fails.

### 4. Connect multiple crates and services

A generated index should give developers a starting point for each executable. From a service name, they should be able to reach its registered crates, configuration snapshots, HTTP operations, environment requirements, and Rust source locations.

A workspace with an API and a background worker illustrates why build scope matters. Both may link `email`, while only the API links the HTTP handlers. Export each executable separately and combine their indexes afterward. Record the target and enabled features so readers can tell which build they are inspecting.

**First milestone.** The index shows the shared email configuration under both services and lists HTTP routes only under the API. Regenerating the worker leaves the API’s files untouched.

### 5. Make changes visible in CI

A successful export proves that generation completed. Detecting drift requires comparing the result with a baseline.

1. Build the same service, target, and feature set used for the baseline.
2. Export into a clean temporary directory using the strict entry point. Keep export independent of starting listeners or connecting to external services.
3. Compare the complete output with a committed snapshot or a previous build artifact. Include added and removed files.
4. Report changes by crate, field, or operation with a source location. Let the project decide which changes block a merge.

Start with ordinary file diffs. Add compatibility analysis when a real client needs it. A removed response field deserves review, while a changed retry default may only need an operational note.

**First milestone.** Two identical builds produce an empty diff. A changed port produces one focused change. A removed registration is visible even when the new export directory starts empty.

## Boundaries

- The core exporter works offline without an AI account. Connecting an agent or sending selected context to an external provider requires an explicit integration.
- The application owns routing, authentication, retries, and configuration loading. Generated specs are output only.
- Each export describes one build. Live runtime overrides, deployed secrets, and service health belong to operational tooling.
- Standard formats must stay valid for their readers. Use format-compatible ownership metadata or a separate record before enabling automatic cleanup for new formats.
- A team should be able to adopt config snapshots alone and add other exports independently. A hosted dashboard, background daemon, and custom project language are outside the scope of this vision.

## How we decide what to build next

Start with a repeated question from a real project. Identify the Rust declaration that can answer it, the person who will use the answer, and a test that proves the output follows a code change. If a feature would make developers maintain the same fact in two places, improve the integration before expanding the API.
