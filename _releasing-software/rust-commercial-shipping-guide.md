# Shipping Rust Commercially — A Practical Field Guide

*Extended from a short technical summary. Scope: calling C from Rust, distributing Rust as binaries, and
protecting/licensing the result. Written for a working engineer who has to make decisions, not a survey.*

> Not legal advice. Licensing and export-control questions vary by jurisdiction; get a lawyer for anything
> revenue-critical.

---

## 0. TL;DR — the decision matrix

| You are shipping… | What you actually ship | Protection that matters | Skip |
|---|---|---|---|
| A desktop app with ordinary logic | Signed executable | strip + LTO, license activation, watermark | Packer, VM protector |
| An app whose *algorithm* is the product | Signed executable + server checks | obfstr, OLLVM/Hikari on hot functions, VM protection on 1–2 functions, online activation | Nothing — but budget weeks, not hours |
| A library/SDK to other developers | `cdylib`/`staticlib` + `.h` (or PyO3/napi/UniFFI package) | Stable C ABI, versioned header, signed releases, per-seat license, contract | Aggressive obfuscation (breaks AV, annoys customers) |
| A secret that must never leak | Nothing local | Move it to a server / TEE; ship a thin client | Everything else |

**One sentence:** obfuscation raises the cost of reverse engineering from hours to weeks; it never makes it
impossible. The only durable protection is a secret that never leaves your infrastructure, plus a license
that is cheap to obey and annoying to break.

---

## 1. Using C header files from Rust

Rust has no headers of its own. C headers are a description of a binary interface, and you consume them one
of three ways.

### 1.1 The `-sys` crate convention (do this first)

Ecosystem convention: a crate named `foo-sys` contains *only* raw bindings, no logic. Every higher-level
wrapper depends on it. This isolates `unsafe`, makes the generated bindings auditable, and lets you swap the
generator later without touching your code.

```text
foo-sys/
├── Cargo.toml
├── build.rs
├── wrapper.h          # the single header bindgen sees
├── src/lib.rs         # include!(concat!(env!("OUT_DIR"), "/bindings.rs"))
└── vendor/foo/        # upstream C sources + headers, pinned
```

### 1.2 bindgen, end to end

`Cargo.toml`:

```toml
[package]
name = "foo-sys"
version = "0.1.0"
edition = "2021"
links = "foo"                 # exactly one crate in the graph may link "foo"

[build-dependencies]
bindgen = "0.7"               # pin the current 0.7x; check docs.rs
cc      = "1"

[dependencies]
libc = "0.2"
```

`wrapper.h` — never point bindgen at a raw upstream header if it includes system headers with macros,
attributes, or C++:

```c
#ifndef FOO_WRAPPER_H
#define FOO_WRAPPER_H

#define FOO_STATIC 1
#include <stdint.h>
#include <stddef.h>

/* upstream API */
#include "foo/foo.h"

#endif
```

`build.rs`:

```rust
use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=vendor/foo");

    // 1. Compile the C sources (skip if the user links a system libfoo).
    cc::Build::new()
        .file("vendor/foo/src/foo.c")
        .file("vendor/foo/src/util.c")
        .include("vendor/foo/include")
        .define("FOO_STATIC", "1")
        .warnings(false)          // third-party warnings are not your problem
        .compile("foo");          // emits cargo:rustc-link-lib=static=foo

    // 2. Generate bindings against the *same* headers and defines.
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg("-Ivendor/foo/include")
        .clang_arg("-DFOO_STATIC=1")
        .allowlist_function("foo_.*")
        .allowlist_type("foo_.*")
        .allowlist_var("FOO_.*")
        .allowlist_file(".*/vendor/foo/include/.*")   // hard boundary
        .default_enum_style(bindgen::EnumVariation::Rust { non_exhaustive: false })
        .derive_default(true)
        .layout_tests(true)                            // asserts C layout == Rust layout
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed");

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).expect("write bindings");
}
```

`src/lib.rs`:

```rust
#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, dead_code)]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
```

Notes that save days:

- **`allowlist_*` is not optional.** Without it you get every transitive libc declaration, thousands of lines
  of unmaintainable output.
- **`allowlist_file` + `blocklist_item`** give you an enforceable boundary; a reviewable diff when upstream
  changes.
- **Same flags in both places.** If `cc` defines `FOO_STATIC` and bindgen doesn't, structs silently change
  layout and you get memory corruption, not a compile error.
- **`layout_tests`** generates `#[test]` functions asserting `size_of`/`align_of`/offsets. Run them in CI on
  every target triple you ship. This is your early-warning system for ABI drift.
- **Do commit the generated `bindings.rs`** if you want builds that don't require libclang (e.g. CI images,
  distributors, `cargo install`). Provide a `--features regenerate` path or a `xtask`. This is the standard
  escape hatch for the libclang dependency.
- **C++ is only partially supported** by bindgen: classes, templates, overloads, and STL containers degrade or
  fail. For non-trivial C++ use [`cxx`](https://cxx.rs) (safe bridge, generates both sides, supports `std::string`,
  `std::vector`, `UniquePtr`), or a hand-written thin `extern "C"` shim — often the cheapest option.

### 1.3 libclang / LLVM dependency

bindgen needs `libclang` **at build time only**; it is not a runtime dependency of your binary.

| OS | Install | Point bindgen at it |
|---|---|---|
| Windows | `winget install LLVM.LLVM` (or Chocolatey `llvm`) | `LIBCLANG_PATH=C:\Program Files\LLVM\bin` |
| macOS | `brew install llvm` | `LIBCLANG_PATH=$(brew --prefix llvm)/lib` |
| Debian/Ubuntu | `apt install libclang-dev clang` | usually auto-detected |
| Fedora | `dnf install clang-devel` | auto-detected |
| Alpine/CI containers | `apk add clang-dev llvm-dev` | auto-detected |

If dynamic linking to libclang is a problem, enable `clang-sys`'s `runtime` feature — bindgen then dlopens it.
This is a common fix for "works on my machine, fails in Docker".

### 1.4 Alternatives to bindgen

- **Hand-written declarations.** For 20 functions, writing `extern "C" { fn foo_open(...) -> *mut Foo; }`
  yourself is faster, produces no build dependency, and is trivially auditable. bindgen pays off above ~50
  items or when headers change often.
- **`pkg-config` crate** for system libraries (Linux/macOS): `.probe("foo")` gives include paths and link flags.
- **`vcpkg` crate** on Windows for MSVC-built dependencies.
- **`cmake` crate** when the C/C++ project has its own build system.
- **`cxx`** for C++ (see above), **`autocxx`** if you want bindgen-like automation over C++ with `cxx` as the
  backend (heavyweight, good for big existing C++ trees).

### 1.5 Reverse direction: Rust → C

Use **`cbindgen`** to emit a `.h` from your Rust API. It understands `#[repr(C)]` structs/enums, opaque types
(anything not `repr(C)`), and `extern "C"` functions. Typedefs, include guards, and prefixing are configurable.

```toml
# cbindgen.toml
language = "C"
include_guard = "FOO_H"
pragma_once = true
cpp_compat = true
documentation = true
style = "both"

[export]
prefix = "foo_"
include = ["FooConfig", "FooStatus"]

[defines]
"target_os = windows" = "FOO_WINDOWS"
"feature = async"     = "FOO_HAS_ASYNC"
```

Wire it into `build.rs` so the header can never drift from the code:

```rust
let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
cbindgen::Builder::new()
    .with_crate(crate_dir)
    .with_language(cbindgen::Language::C)
    .generate()
    .expect("cbindgen failed")
    .write_to_file("include/foo.h");
```

Ship the generated header as a build artifact and check it into the release tarball; regenerate in CI and fail
the build on diff.

**Headers are not modules.** Inside Rust, split code with `mod`/`pub`/`pub(crate)` and `use` — never mimic header
files. One file per module, re-exports at the crate root, `pub use` for the public API. Visibility is the
equivalent of a header's declarations, and it costs nothing at runtime.

### 1.6 The FFI boundary contract (checklist)

Most "FFI bugs" are contract bugs. Pin this down before writing code:

| Concern | Rule |
|---|---|
| Layout | `#[repr(C)]` on every struct/enum crossing the boundary. `repr(Rust)` is unspecified and may reorder fields. |
| Types | Only C-compatible types: integers, floats, raw pointers, `#[repr(C)]` structs/enums, fixed-size arrays, `Option<extern "C" fn>`. `String`/`Vec`/`&str`/`char`/generics are **not** C types. |
| `bool` | 1 byte, but only `0`/`1` are valid. A C caller passing `2` is UB. Prefer `u8` in public headers. |
| Nullability | `*mut T` = maybe null. Use `Option<NonNull<T>>` internally, or document "must not be NULL" and assert at the entry point. |
| Ownership | Decide for every pointer: who allocates, who frees, with which allocator. Never let C `free()` what Rust allocated. |
| Errors | Return a status `i32` (0 = OK) and write results through out-params; or return a `#[repr(C)]` struct `{ code, message }`. Do not use `errno` or panic. |
| Panics | Must not cross the boundary. Either `panic = "abort"` (process dies) or `catch_unwind` inside every entry point. Modern rustc aborts on unwind out of `extern "C"` rather than corrupting C. |
| Threads | `Send`/`Sync` are not enforced. Document thread-safety per function; a `*mut T` can be touched from two threads by a C caller. |
| Callbacks | `extern "C" fn` pointers only; no closures with captures, no Rust trait objects. Provide a `void *user_data` slot. |
| Lifetimes | C has none. Every returned reference must have a documented owner and a documented invalidation event. |

A minimal, correct pattern:

```rust
use std::ffi::{c_char, CStr, CString};

#[repr(C)]
pub struct FooConfig {
    pub threshold: u32,
    pub flags: u64,
}

#[repr(C)]
pub enum FooStatus { Ok = 0, InvalidArg = 1, Internal = 2 }

/// Returns 0 on success. `out_value` must be a valid pointer.
///
/// # Safety
/// `cfg` and `out_value` must be valid, non-null, and properly aligned.
#[unsafe(no_mangle)]                      // edition 2024; `#[no_mangle]` before that
pub unsafe extern "C" fn foo_run(
    cfg: *const FooConfig,
    out_value: *mut u64,
) -> FooStatus {
    let result = std::panic::catch_unwind(|| {
        let cfg = unsafe { &*cfg };
        unsafe { *out_value = compute(cfg) };
    });
    match result {
        Ok(()) => FooStatus::Ok,
        Err(_) => FooStatus::Internal,
    }
}

/// Frees a string previously returned by this library. Never use `free()` on it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn foo_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}
```

> **Edition 2024:** `no_mangle`, `export_name`, and `link_section` are now "unsafe attributes" and must be
> written `#[unsafe(no_mangle)]`. `extern "C"` blocks must be `unsafe extern "C" { ... }`. See the
> [Rust 2024 edition guide](https://doc.rust-lang.org/1.84.1/edition-guide/rust-2024/unsafe-attributes.html).

### 1.7 Testing the boundary

- **Layout asserts** from bindgen, plus your own `const _: () = assert!(size_of::<FooConfig>() == 16);`.
- **A tiny C test program** that calls every exported function — it is the only test that sees your library with
  C eyes. Compile it in CI with `cc`.
- **Sanitizers / Valgrind.** `-Zsanitizer=address` (nightly) for Rust, ASan/Valgrind on the C test harness. A
  double-free across the boundary is invisible to `cargo test`.
- **Miri cannot see FFI.** It stops at the boundary; don't expect it to validate your C.
- **Fuzz the entry points** (`cargo-fuzz`) for crash-on-garbage-input, especially anything that parses.

---

## 2. Selling Rust code without shipping source

Two products, two answers.

### 2.1 An application

`cargo build --release` and sell the executable. There is no source in the artifact (only debug info/symbols
if you don't strip them). The commercial questions are code signing, updates, licensing, and support — not
compilation.

### 2.2 A library

Rust has **no stable ABI**. A `.rlib` is only usable by the exact rustc version, with the same flags and the
same dependency graph. So you cannot ship a Rust library to third parties as a binary in any reliable way.
Expose a **C ABI** instead:

```toml
[lib]
name = "foo"
crate-type = ["cdylib"]     # .dll / .so / .dylib  — dynamic, loadable
# crate-type = ["staticlib"]  # .lib / .a          — linked in, one artifact per platform
# crate-type = ["cdylib", "staticlib", "rlib"]    # ship C ABI, also usable from Rust
```

```rust
#[unsafe(no_mangle)]
pub extern "C" fn foo_version() -> u32 { 0x0001_0000 }   // 1.0
```

Then `cbindgen` for `foo.h`, and sell `libfoo.{dll,so,dylib}` + `foo.h` + docs.

Constraints to design around:

- **One build per OS/arch.** `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu` (glibc floor!), musl for static
  Linux, `aarch64-apple-darwin`, plus Apple universal via `lipo -create`. Each is a separate artifact and a
  separate test matrix.
- **glibc symbol versions** make Linux binaries forward-only. If you must run on old distros, build against
  musl, or build in a container with an old glibc (manylinux-style), or ship the `.so` with a documented
  minimum.
- **Only C-compatible types at the boundary.** No `String`, no `Vec`, no generics, no trait objects. Strings are
  `*const c_char` (NUL-terminated UTF-8) with explicit free functions; buffers are `(ptr, len)` pairs.
- **Static libs need whole-archive.** If the consumer's linker discards your object files because nothing
  references them (e.g. a registration function), nothing runs. On the Rust side use
  `#[link(name = "foo", kind = "static", modifiers = "+whole-archive")]`; on MSVC consumers it's
  `/WHOLEARCHIVE:foo.lib`.
- **Static libs and the C runtime.** A Rust `staticlib` still needs the platform's unwinder/CRT. Document the
  extra link flags (`-lgcc_s -lpthread -ldl -lm` on GNU, `crt-static` options on MSVC) and ship a working
  `CMakeLists.txt`/`.pc` file. Consumers will otherwise spend an afternoon on undefined symbols.
- **Symbol visibility.** `cdylib` exports only your `#[no_mangle]` items plus a few runtime symbols. On Linux you
  can go further with a linker version script (`-Wl,--version-script=foo.map`) to export a whitelist; on Windows a
  `.def` file does the same. This also stops accidental ABI leakage.
- **ABI versioning.** Put the version in the soname (`libfoo.so.1`), bump on any layout/signature change, and add
  a `foo_version()` call the consumer can assert on. Treat the C header as a public API with the same care as a
  REST schema.

### 2.3 Verdict on `.rlib` distribution

Technically possible: ship the `.rlib` plus the exact toolchain. Practically: any rustc update breaks it, and
the consumer needs the same dependency versions. Do not do this. Ship a C ABI, or ship source under contract.

---

## 3. Other ways to share code without sharing source

| Channel | What ships | Pros | Cons |
|---|---|---|---|
| **Hosted API (SaaS)** | Nothing | Secret never leaves; instant updates; usage metering | Latency, hosting cost, privacy/compliance, uptime obligation |
| **WebAssembly** | `.wasm` | One artifact, sandboxed, cross-platform | Easy to decompile to near-source (`wasm2wat`, `wasm-decompile`); no native threads/SIMD guarantees |
| **Native package — Python** | Wheel (PyO3 + maturin) | `pip install`, `abi3` wheels work across Python 3.x | Per-platform wheels; GIL; packaging ci matrix |
| **Native package — Node** | `.node` (napi-rs) | N-API is ABI-stable across Node versions | Per-platform prebuilds |
| **Native package — JVM/.NET** | JNI / P/Invoke | Familiar to enterprises | JNI boilerplate; P/Invoke needs a C ABI anyway |
| **Multi-language bindings** | UniFFI (Kotlin/Swift/Python/Ruby), flutter_rust_bridge | One Rust core, generated bindings | Generator constraints on the API surface |
| **Separate program** | Executable + protocol | Process isolation, crash containment, language-agnostic | IPC design, packaging, startup cost |
| **Source under contract** | Source + license | Zero ABI work; customer can debug | Leak risk; needs NDA/escrow/audit rights |

The **separate program** option is underrated for commercial software: ship a CLI/daemon and talk to it over
stdin/stdout (JSON-RPC), a local socket, or gRPC (`tonic`). It gives you process isolation and lets you replace
the core without ABI compatibility. If you go the local-socket route, authenticate the client (a per-install
token) — any local process can connect otherwise.

### 3.1 WebAssembly specifics

`wasm32-unknown-unknown` + `wasm-bindgen`, or WASI for non-browser. Harden with `wasm-opt -O3 --strip-debug`
and `wasm-strip`. Remember: names section, debug info, and the structured control flow make Wasm *much* easier
to read than native code. It is a distribution convenience, not a protection.

### 3.2 Python specifics (PyO3/maturin)

- Build `abi3` wheels (`pyo3 = { features = ["abi3-py38"] }`) so one wheel per OS/arch covers all Python ≥ 3.8.
- Use `maturin build --release --strip` and `maturin publish` (or upload to a private index).
- Wheels are zip files: the `.so` inside is still inspectable. Same rules as native.
- `pyo3` + `panic = "abort"` is fine; PyO3 converts panics into Python exceptions only if unwinding is enabled
  — check which you want before shipping.

### 3.3 Node specifics (napi-rs)

- N-API is ABI-stable, so prebuilds work across Node versions. Ship per-platform optional dependency packages
  (`@scope/foo-win32-x64-msvc`), which is the standard pattern.
- `napi build --release --strip`; sign the `.node` on Windows/macOS like any binary.

---

## 4. Making compiled code harder to read

Framing first: a Rust release binary is already fairly opaque — no source, no type names, no generics at
runtime, inlined everything. Obfuscation raises effort; it never makes code unreadable. Plan your spend
accordingly.

### 4.1 What is still in the binary after `--release`

Before adding anything, know what you're leaking:

- **String literals** — plainly visible with `strings`. URLs, API keys(!), error messages, feature names.
- **`panic!` messages and `file!()`/`line!()` paths** — they embed source paths like
  `/home/alice/work/secret-project/src/license.rs`.
- **Debug info** — DWARF/PDB contains types, struct layouts, and line tables if not stripped.
- **`std` internals** — recognisable code and symbol names; helps an analyst find `main`.
- **`.comment` / note sections** — rustc version, linker version.
- **Format strings and trait names** — `Debug` impls, `type_name`, serde field names (JSON keys are strings).
- **Rust symbol mangling** — v0 mangling encodes full module paths; demanglers exist. Stripping removes them.
- **Allocations of constants** — a base64 blob of your "encrypted" data still looks like a blob.

### 4.2 The cheap, high-value baseline (do this on day one)

```toml
[profile.release]
opt-level = 3
lto = "fat"            # cross-crate inlining: fewer symbols, less structure
codegen-units = 1      # better optimisation, slower builds
panic = "abort"        # drops unwinding tables and panic metadata
strip = "symbols"      # "none" | "debuginfo" | "symbols"
debug = false
incremental = false
overflow-checks = false
```

```toml
# optional, smaller still
[profile.release]
opt-level = "s"        # when size matters more than speed
```

Extra moves:

- `-C target-feature=+crt-static` (Windows GNU / musl) for a self-contained binary.
- `-Z build-std=std,panic_abort` (nightly) with `panic_immediate_abort` for much smaller binaries — but it removes
  panic messages *and* your ability to catch panics; test carefully.
- `--remap-path-prefix=$PWD=/build` (stable rustc flag) to keep your home directory and project name out of
  panic messages and debug info.
- Verify: `strings -n 8 binary | grep -iE 'license|secret|http'`, `objdump -p`, `dumpbin /headers`.

### 4.3 String protection

- **[`obfstr`](https://crates.io/crates/obfstr)** — compile-time obfuscation; the literal never appears; the macro
  deobfuscates into a temporary at the use site. Use `obfstr::obfstr!` (or `s!`) and `obfstr::wide!` for UTF-16.
  Cheapest meaningful win: license URLs, API endpoints, error text that reveals behaviour.
- **`litcrypt`** — AES-based, per-build key via an environment variable (`LITCRYPT_ENCRYPT_KEY`); good when you
  want to rotate the key per release and keep decryptors uniform.
- **DIY**: store XOR/AES-encrypted bytes, decrypt into a `Zeroizing<Vec<u8>>` at startup. Do not keep the plaintext
  in a `static`; zero it after use.

Reality check: an attacker who can run your binary can breakpoint the decryption routine and dump the plaintext.
String obfuscation stops `strings`, grep, and automated scanners — not a debugger. It is worth hours, not weeks.

**Never ship secrets.** API keys, signing keys, and license-verification private keys must live on a server.
A public key in the binary is fine; a private key is a total loss the day someone runs `strings`.

### 4.4 Macro-level code obfuscation

- **[`goldberg`](https://crates.io/crates/goldberg)** — proc-macro library that applies control-flow obfuscation
  that survives optimisation (`#[goldberg::obfuscate]`, `goldberg_stmts!`). Per-function opt-in, so you can
  protect only the parts that matter and keep the rest debuggable.
- **`obfuscate`** — attribute-macro based control-flow/string obfuscation, similar niche.
- These are compile-time transforms over Rust AST. Their output is still Rust code, then LLVM IR — expect modest
  resistance, not a wall. They also can hurt performance in hot loops and occasionally trip optimiser bugs;
  benchmark after applying.

### 4.5 LLVM-IR obfuscators

The heavy machinery: control-flow flattening, bogus control flow, instruction substitution, indirect branches.

- **Obfuscator-LLVM (OLLVM)** and forks (Hikari, Pluto, and others). Typical passes: `-fla` (flattening),
  `-bcf` (bogus control flow), `-sub` (instruction substitution), `-split` (basic-block splitting).
- Rust integration requires an LLVM pass plugin built against the **exact LLVM version your rustc links**. That
  means: pin a nightly toolchain, build the plugin against its LLVM, then
  `RUSTFLAGS="-Z llvm-plugins=/path/to/libObfuscator.so -C llvm-args=-fla"`. Toolchain upgrades become a
  project of their own.
- Commercial alternatives (VMProtect, Themida) bundle this, which is why people pay for them.

What it buys: weeks of analyst time against a determined reverse engineer, plus noise that defeats automated
similarity scanners. What it costs: build complexity, slower code, occasional miscompiles, and no protection
against dynamic analysis (dump memory at runtime and the de-obfuscated code is right there).

### 4.6 What actually limits an analyst

| Technique | Defeats | Defeated by |
|---|---|---|
| strip + LTO + `panic=abort` | casual `strings`, symbol navigation | any debugger, Ghidra with Rust helper scripts |
| String encryption | `strings`, grep-based scanning | breakpoint on the decryptor |
| Control-flow flattening | manual reading, decompiler output quality | dynamic tracing, symbolic execution |
| Anti-debug checks | scripted analysis, hobbyists | patching the check, kernel debugger |
| Packers/UPX | static analysis of the packed file | `upx -d`, or dump at the OEP |
| VM protection | almost everything static | recording execution, or attacking the licence check around it |
| Server-side secret | nothing to read | a network-interception proxy — but the secret still isn't there |

---

## 5. Additional protection techniques

### 5.1 Anti-analysis

**Anti-debugging** — call it in several places, not once, and make the result feed into something that matters
(a key derivation, not just a `return 1`):

```rust
// Windows: plain check
#[cfg(windows)]
fn debugger_present() -> bool {
    // windows crate: `IsDebuggerPresent`, `CheckRemoteDebuggerPresent`
    unsafe { windows::Win32::System::Diagnostics::Debug::IsDebuggerPresent().as_bool() }
}

// Linux: a tracer can't attach twice
#[cfg(target_os = "linux")]
fn debugger_present() -> bool {
    unsafe { libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0) == -1 }
}

// macOS: refuse to be traced at all
#[cfg(target_os = "macos")]
fn refuse_debugger() {
    unsafe { libc::ptrace(libc::PT_DENY_ATTACH, 0, std::ptr::null_mut(), 0); }
}
```

Beyond the basics: PEB `BeingDebugged` on Windows, `NtQueryInformationProcess(ProcessDebugPort)`,
`/proc/self/status` `TracerPid`, hardware breakpoint registers (DR0–DR7), timing checks (`rdtsc` deltas),
`NtGlobalFlag` heap flags. Each of these has a known bypass; the value is in layering and in making the checks
non-obvious (inline them, vary them per build, derive constants from the check).

**Anti-disassembly** — junk bytes, overlapping instructions, opaque predicates. `core::arch::asm!` makes this
possible in Rust, but it is x86-specific, fragile, and can crash on CPUs that validate instruction boundaries.
Rarely worth it outside a VM protector.

**Self-integrity** — hash the loaded image's code pages at runtime and compare against a hash baked in at build
time. Better: use the hash to derive a decryption key for a critical string/table, so patching the check
requires re-deriving the key. Caveats: ASLR means you hash on-disk bytes (via module base + PE/ELF headers) or
use relocation-aware hashing; sign the hash; check in several functions.

### 5.2 Packers and protectors

| Tool | What it does | Reality |
|---|---|---|
| **UPX** | Compresses the binary, unpacks at startup | `upx -d` restores the original in seconds; the UPX stub is a giant AV heuristic magnet. Use only for size, never for protection. |
| **Commercial packers** (Enigma, Obsidium, etc.) | Encryption + anti-debug + licensing | Better than UPX, still defeated by dumping at runtime |
| **VM protectors** (VMProtect, Themida/WinLicense, Code Virtualizer) | Compile selected functions to bytecode for a custom VM | Strongest shipped-code option; expensive, per-platform (VMProtect: PE/ELF/Mach-O; Themida: Windows-only), runtime cost, and can break with Rust's unwinding/exception paths |

VM protectors take **function ranges**, so they work well with a `cdylib` whose exports you keep stable: protect
the two or three functions that contain the algorithm, leave the rest native. Test the protected build on every
OS version you support — VM stubs and CFG/CFI (Windows Control Flow Guard) sometimes disagree.

### 5.3 Licensing and enforcement

The enforcement ladder, cheapest first:

1. **Licence text + copyright + EULA.** Necessary, nearly unenforceable alone, but it defines the terms you
   enforce later and is required for DMCA/takedown actions.
2. **Licence key validation.** Signed licence file (Ed25519) verified offline against an embedded public key.
   Stops casual sharing if keys are per-customer and traceable.
3. **Node-locking.** Bind to a hardware fingerprint (machine GUID, volume serial, CPU ID, DMI UUID). Handle
   hardware changes gracefully (re-activation, N-of-M match) or support will hate you.
4. **Online activation.** Server issues a signed activation token; client verifies it offline for a grace period.
   Enables seat counting, revocation, trials, and telemetry on piracy.
5. **Time-limited trials & subscriptions.** Server-side time is authoritative; client-side clock checks only
   catch the lazy. Sign the expiry into the token and re-check on every server contact.
6. **Watermarking.** Per-customer constant (see below) so a leaked binary is traceable to the buyer.
7. **Server-side feature gating.** Premium features require a live server call; the client never contains the
   code path.

Every client-side check is patchable in an afternoon by someone competent. Design so that **one** patch isn't
enough: checks distributed across functions, results feeding into real computations, and at least one check that
only the server can satisfy.

### 5.4 Splitting the secret out

The only technique that does not eventually yield:

- **Server callback.** The client sends inputs, the server returns outputs. Latency- and cost-bound; great for
  licence checks, key derivation, and "is this allowed" decisions.
- **TEE / enclave.** Intel SGX is largely deprecated on consumer hardware; AMD SEV-SNP, ARM TrustZone/CCA, and
  Apple's Secure Enclave are the practical options — and all require platform-specific work and attestation
  infrastructure.
- **Remote attestation** if you need to prove the client is running your unmodified code (anti-cheat, DRM).
- **Homomorphic / MPC** for narrow computations where the server must not see the inputs. Expensive, rarely
  worth it for licensing.

For a licence check, the right split is: **public key in the client, private key on the server, and the server
decides entitlement.** The client verifies signatures; it never holds a secret that matters.

---

## 6. Designing the licensing system

### 6.1 The activation flow

```text
  Client                          Server
    |  POST /activate               |
    |  { key, fingerprint, nonce }  |
    |------------------------------>|
    |                              | validate key, count seats,
    |                              | bind fingerprint, sign token
    |  { token, sig, expires }     |
    |<------------------------------|
    |  verify sig with embedded pubkey
    |  store token (encrypted at rest)
    |  run offline until `expires`
```

Design rules:

- **The client never sends a secret.** It sends a licence key (already in the customer's hands) and a
  fingerprint. The server's response is signed, so the client can verify it offline.
- **Grace period.** 7–30 days offline, then require revalidation. Short grace = angry customers on planes;
  long grace = more piracy. 14 days is a common compromise.
- **Revocation.** Keep a small revocation list (or short token lifetimes) so refunds/chargebacks can be enforced
  at the next check. Do not make revocation depend on a file the user controls.
- **Seat counting.** Bind to distinct fingerprints, not to a counter the client reports. Allow self-service
  deactivation, or support gets flooded.
- **Clock rollback.** Store the last-seen timestamp in two places (encrypted file + registry/Keychain) and
  compare against `GetTickCount64`/`CLOCK_MONOTONIC`. Better: make every server response carry the server time and
  treat it as authoritative.

### 6.2 Signed licence file (offline activation)

```rust
use ed25519_dalek::{Signature, VerifyingKey};

#[derive(serde::Serialize, serde::Deserialize)]
struct License {
    product: String,
    customer_id: String,
    seats: u32,
    features: Vec<String>,
    issued_at: i64,
    expires_at: Option<i64>,
    fingerprint: String,
}

fn verify(payload: &str, sig_hex: &str, key_hex: &str) -> Result<License, Error> {
    let vk = VerifyingKey::from_bytes(&hex::decode(key_hex)?.try_into()?)?;
    let sig = Signature::from_slice(&hex::decode(sig_hex)?)?;
    vk.verify_strict(payload.as_bytes(), &sig)?;   // verify the *raw bytes*
    let lic: License = serde_json::from_str(payload)?;
    if let Some(exp) = lic.expires_at {
        if now() > exp { return Err(Error::Expired); }
    }
    Ok(lic)
}
```

Gotchas: verify the exact bytes you received (canonicalise JSON before signing and before verifying, or sign a
compact binary format); use a key id so you can rotate keys; keep old public keys for old licences; and never
build the verification message with string concatenation that an attacker can reorder.

### 6.3 Hardware fingerprint

Combine several weak signals so one change doesn't break activation:

| Signal | Source | Notes |
|---|---|---|
| Machine GUID | `HKLM\SOFTWARE\Microsoft\Cryptography\MachineGuid` | Stable, regenerated on some clones |
| Volume serial | `GetVolumeInformation` | Changes on reformat |
| CPU brand/ID | `__cpuid` | Stable, identical across VMs |
| DMI/SMBIOS UUID | firmware table | Stable on real HW, meaningless in VMs |
| MAC address | first non-virtual adapter | Changes with adapters; VMs randomise |
| TPM EK public key | TPM 2.0 | Strongest, not always present |

Hash `signal || product_salt` per signal, store all, and accept if **at least 2 of 4** match. Document the
behaviour for VMs, containers, and OS reinstalls — enterprise customers will hit all three.

GDPR note: a hardware fingerprint is personal data in the EU. Pseudonymise it (hash with a product salt), say what
you collect, and don't keep raw MACs.

### 6.4 Trials

- **Build-time trial** (a separate binary with an expiry baked in) cannot be reset by clock changes, but doubles
  your build matrix and leaks the trial binary as a "free" version.
- **Runtime trial** (a signed trial token) is easier to extend, but the clock is the attacker's. Combine with a
  server check at first run and monotonic counters.
- **Feature-limited trial** converts better than time-limited and is harder to reset.

### 6.5 Watermarking

Goal: given a leaked binary, identify the customer. Practical approaches, cheapest first:

1. **Per-customer string constant** (encrypted with obfstr) containing an order ID, used in a code path that
   runs (e.g. included in a crash-report payload). Survives `strings`; doesn't survive a determined attacker.
2. **Per-customer resource metadata** — VERSIONINFO `CompanyName`/`Comments` on Windows, `LC_NOTE` on Mach-O, a
   `.note.owner` section on ELF. Trivially visible, which is fine: it's a deterrent and a trace, not a secret.
3. **Per-customer build variation** — different constant tables, different key schedules, different NOP padding,
   different symbol/function ordering. Defeats binary-diff comparison across customers.
4. **Store `sha256(binary)` per order** at delivery time. When a leak appears, you can at least identify which
   build it was even if the watermark was removed.

Watermarking only works if you keep records: order ID ↔ build hash ↔ customer, in a system you control.

---

## 7. Legal and commercial layer

The technical measures exist to support the legal ones, not replace them.

- **Copyright** covers the binary. Register it where that matters (e.g. US registration before suing).
- **EULA / commercial licence** sets the terms: seats, machines, reverse-engineering prohibition, support scope,
  liability limits. A permissive OSS licence (MIT/Apache-2.0) is the opposite of a commercial licence — pick one
  deliberately.
- **Open-source contamination.** If you link GPL code into your binary, you must ship source under the GPL.
  LGPL allows dynamic linking with relink rights. AGPL's network clause covers SaaS. Audit your dependency tree:
  `cargo deny check licenses`, `cargo about`, `cargo bundle-licenses`. Also ship the licence texts for your
  MIT/Apache dependencies — required by their terms and easy to forget.
- **Trade secret** is the strongest card for algorithms: it requires actual secrecy measures (NDA, access
  control, no public repo), which is exactly what the obfuscation and server-side split are evidence of.
- **Anti-circumvention** (DMCA §1201 in the US, similar in the EU) can make defeating a technical protection
  measure separately actionable — but the EU Software Directive gives limited decompilation rights for
  interoperability, so don't over-promise to yourself. Talk to a lawyer.
- **Export control.** Cryptography can be dual-use (US EAR, EU dual-use list). Publicly available/open-source
  exemptions are narrow; shipping a product with strong crypto to sanctioned countries is a real compliance item.
- **EU Cyber Resilience Act.** Products with digital elements sold in the EU get vulnerability-handling and SBOM
  obligations, with the main duties phasing in from December 2027. Start keeping an SBOM (`cargo sbom`,
  `cargo-cyclonedx`) and a security-contact process now.
- **Privacy.** Activation telemetry, fingerprints, and crash reports are personal data under GDPR. Minimise,
  pseudonymise, document in a privacy policy.

Enforcement, in order of realism: takedown of cracked builds (DMCA/host abuse), licence-key revocation, support
refusal, watermark evidence for legal action, and — most effective — pricing that makes buying easier than
cracking (site licences, academic discounts, easy activation, no dongles).

---

## 8. Effort and cost, honestly

Rough effort for a solo developer, excluding the product itself:

| Measure | Effort | Ongoing cost |
|---|---|---|
| Release profile (strip, LTO, panic=abort) | 1 hour | none |
| String encryption of sensitive literals | 1 day | none |
| C ABI + cbindgen header + CI matrix | 3–10 days | per-release builds |
| Signed licence file, offline verify | 3–5 days | key management |
| Online activation + seat counting + revocation | 2–4 weeks | server + ops |
| Hardware fingerprint + support for edge cases | 1 week | support load |
| Anti-debug + integrity checks | 1–2 weeks | false positives, debugging pain |
| OLLVM/Hikari pipeline | 1–3 weeks + ongoing toolchain maintenance | nightly pinning |
| VMProtect on selected functions | 2–5 days + regression testing | licence fee, perf |
| Watermarking + order records | 3–5 days | process discipline |
| Server-side secret split | 1–3 months | hosting, latency |

Two asymmetries worth internalising:

1. **Protection cost grows super-linearly; attacker cost grows linearly.** Going from "hours to break" to "weeks
   to break" costs you weeks. Going from "weeks" to "months" costs you months and a maintenance burden.
2. **Your customers pay for the friction.** Antivirus false positives, dongles, and aggressive anti-debug cost
   you more in support and lost sales than they save in piracy. Enterprise buyers will ask "why is this flagged
   by CrowdStrike?" — have an answer or don't ship it.

---

## 9. Release engineering for commercial binaries

- **Pin the toolchain.** `rust-toolchain.toml` with an explicit version; commit `Cargo.lock`; build with
  `--locked`. Nightly features (build-std, LLVM plugins) mean pinning a *nightly date*, and a plan for upgrading.
- **Reproducible builds.** Same inputs → same hash: `--locked`, pinned toolchain, `--remap-path-prefix`, and for
  PE timestamps `-C link-arg=/Brepro` (MSVC). Verify by building twice and diffing hashes; it also makes "is this
  binary ours?" answerable.
- **Sign everything.** Windows: Authenticode (`signtool`, EV cert or Azure Trusted Signing). macOS: Developer ID +
  hardened runtime + notarisation (`notarytool`) — unnotarised apps are blocked by Gatekeeper on modern macOS.
  Linux: sign your packages/checksums (GPG); the OS won't enforce it.
- **SBOM + vulnerability handling.** Generate a CycloneDX SBOM per release; watch `cargo audit`/`cargo deny`.
- **Checksums and a signed update manifest.** Auto-update without a signature check is a remote code execution
  feature for attackers. Tauri's updater and `self_update` both support signed manifests; use that.
- **Support builds.** Ship a `--debug-info` artifact separately (or a symbol server) for crash triage; don't put
  debug info in the customer build.
- **Licence the tooling question, not the tool.** Your releases should be buildable by a second engineer following
  the README — otherwise the "protection" is job security for one person.

---

## 10. Recommended stacks

**Indie desktop app, low budget, ordinary logic**
`strip` + LTO + `panic=abort` → signed licence file with Ed25519 → per-customer watermark string → code signing →
`cargo audit` in CI. Skip packers and anti-debug entirely.

**Commercial desktop app where the algorithm is the product**
The above, plus `obfstr` for endpoints/keys, OLLVM/Hikari or VMProtect on the 2–3 functions that matter, online
activation with seat counting and revocation, and a symbol-server workflow so you can still debug crashes. Budget
a maintenance quarter per year for the obfuscation pipeline.

**SDK / library sold to developers**
C ABI + `cbindgen` header, versioned sonames, per-platform CI, signed releases, SBOM, `pkg-config`/CMake files,
and a **per-seat commercial licence with a real contract**. No obfuscation — it breaks their builds, trips their
AV/EDR, and signals distrust. Compete on support and stability. Offer source escrow for enterprise.

**Highest-value secret**
Thin client + server. The client holds a public key and a UI; the server holds the algorithm. Everything else in
this document becomes optional.

---

## 11. Myths and quick answers

- **"Stripping hides my strings."** No. `strings` reads `.rodata` regardless; symbols are a separate thing.
- **"UPX protects my binary."** No. `upx -d` restores it; the stub mostly attracts antivirus heuristics.
- **"Rust can't be decompiled, so I'm safe."** There is no source-level decompiler, but Ghidra/IDA plus Rust
  demanglers and `std` signatures get an analyst most of the way. Rust is harder to read than C, not opaque.
- **"I'll sell my crate on crates.io."** crates.io always ships source. Private registries also ship source.
  Sell binaries/headers or source-under-contract instead.
- **"`cargo build --release` is fully optimised."** It uses 16 codegen units and no LTO by default. Set the
  profile explicitly.
- **"My licence check needs to be unhackable."** It can't be. It needs to be *annoying* and *traceable*, with the
  real value enforced server-side.
- **"Anti-debug will stop crackers."** It stops scripts and the lazy; a competent analyst patches it in minutes.
  Layer it, and don't let a failed check be a single `if`.
- **"I'll put the API key in the binary and obfuscate it."** The key is gone the first time someone dumps memory
  at the decrypt site. Rotate to a server proxy.

---

## 12. Pre-release checklist

- [ ] `[profile.release]` sets `lto`, `codegen-units = 1`, `strip`, `panic = "abort"`
- [ ] `strings` / `grep` sweep for paths, keys, internal hostnames, TODO comments
- [ ] No secrets, private keys, or signing material in the binary or repo
- [ ] C ABI: `#[repr(C)]` everywhere, layout tests pass on every target, header regenerated and diffed
- [ ] Panics cannot cross the boundary; error codes documented
- [ ] Licence verification uses the public key only; private key lives on the server
- [ ] Watermark and order record created for this build
- [ ] Binaries signed (and notarised on macOS); update manifest signed
- [ ] SBOM generated; `cargo audit`/`cargo deny` clean; third-party licence notices included
- [ ] Tested on the oldest supported OS and on a VM with a different fingerprint
- [ ] Crash reporting works without leaking customer data
- [ ] A second engineer can reproduce the build from the README

---

## 13. Further reading

- Rust 2024 unsafe attributes — <https://doc.rust-lang.org/1.84.1/edition-guide/rust-2024/unsafe-attributes.html>
- The Rust FFI Omnibus — <http://jakegoulding.com/rust-ffi-omnibus/>
- `bindgen` user guide — <https://rust-lang.github.io/rust-bindgen/>
- `cxx` — <https://cxx.rs>
- `cbindgen` — <https://github.com/mozilla/cbindgen>
- Cargo profiles reference — <https://doc.rust-lang.org/cargo/reference/profiles.html>
- `obfstr` — <https://crates.io/crates/obfstr>
- `goldberg` — <https://crates.io/crates/goldberg>
- Obfuscator-LLVM / Hikari — <https://github.com/obfuscator-llvm/obfuscator>
- VMProtect — <https://vmpsoft.com>
- PyO3 — <https://pyo3.rs>; maturin — <https://maturin.rs>
- napi-rs — <https://napi.rs>
- UniFFI — <https://mozilla.github.io/uniffi-rs/>
