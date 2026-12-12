# `devspec` Vision

**A developer should be able to open a service’s generated specs, see what the build exposes, and follow any entry back to the Rust code that defines it.**

Today that starts with compiled configuration defaults. Over time, the same workflow should answer three more questions.

- What does this service accept and return over HTTP?
- Which environment variables does it expect, and under what conditions?
- What changed for operators and API consumers in this pull request?

The Rust declarations should remain the source of truth. When a developer changes a default, moves a route, or renames an environment variable, the next export should reflect that change without a second edit to a README table or YAML file.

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

### 3. Show deployment requirements without collecting secrets

An environment inventory should distinguish required, optional, and conditional variables. Let the crate declare the purpose of a variable where it references the name. An arbitrary string that looks like an environment variable is insufficient evidence.

| Variable | Declared by | Required when | Example output |
| --- | --- | --- | --- |
| `SMTP_PASSWORD` | `email` | The selected SMTP server uses password authentication | `SMTP_PASSWORD=` |

Generate a checklist or an optional `.env.example` with empty placeholders. Never read the process environment to populate it. The existing config exporter serializes values supplied by the application, so credentials must stay out of registered defaults.

**First milestone.** Export the same example with the variable unset and with a dummy value set. Both outputs should be byte-for-byte identical and contain no credential value.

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

- The application owns routing, authentication, retries, and configuration loading. Generated specs are output only.
- Each export describes one build. Live runtime overrides, deployed secrets, and service health belong to operational tooling.
- Standard formats must stay valid for their readers. Use format-compatible ownership metadata or a separate record before enabling automatic cleanup for new formats.
- A team should be able to adopt config snapshots alone and add other exports independently. A hosted dashboard, background daemon, and custom project language are outside the scope of this vision.

## How we decide what to build next

Start with a repeated question from a real project. Identify the Rust declaration that can answer it, the person who will use the answer, and a test that proves the output follows a code change. If a feature would make developers maintain the same fact in two places, improve the integration before expanding the API.
