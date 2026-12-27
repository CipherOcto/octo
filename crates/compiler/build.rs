//! Build script: compile the `snake-runtime` crate source into two embedded
//! archives placed in OUT_DIR so `snake-compiler` can embed them.
//!
//! - `libsnake_runtime.a`: the full `#![no_std]` staticlib with a panic
//!   handler and `rust_eh_personality` shim, linked by Clang into snake
//!   executables and snake->Rust `cdylib` bridges.
//! - `libsnake_runtime_host.a`: the same `snake_*` C ABI compiled from
//!   `host.rs` without the panic handler/personality shim, for Rust `std`
//!   hosts that link snake static libraries (D022).
//! - `snake_runtime_wasm.o`: the freestanding `wasm32-unknown-unknown`
//!   runtime (D029), requiring the `wasm32-unknown-unknown` rustup target.
//!
//! The runtime is `#![no_std]` with `panic = "abort"`, so it cannot be built
//! as a normal Rust library dependency under `cargo test` (the test profile
//! forces unwinding and links `std`). Compiling it here with `rustc` produces
//! the same artifacts as `cargo build -p snake-runtime` while keeping
//! `cargo test` and `cargo run -p snake-cli` self-contained.

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::process::Command;

/// Same two-pass deterministic digest as `driver::cache_digest`; keep them in
/// sync. Computed here once so the executable cache key can include the
/// embedded runtime identity without hashing the multi-MB archive per run.
fn cache_digest(parts: &[&[u8]]) -> String {
    fn pass(salt: &str, parts: &[&[u8]]) -> u64 {
        let mut hasher = DefaultHasher::new();
        salt.hash(&mut hasher);
        for part in parts {
            (part.len() as u64).hash(&mut hasher);
            hasher.write(part);
        }
        hasher.finish()
    }
    format!(
        "{:016x}{:016x}",
        pass("snake-exe-cache-a", parts),
        pass("snake-exe-cache-b", parts)
    )
}

const RUNTIME_FLAGS: [&str; 11] = [
    "--edition=2024",
    "-C",
    "panic=abort",
    "-C",
    "opt-level=2",
    "-C",
    "debuginfo=0",
    "-C",
    "overflow-checks=off",
    "-C",
    "debug-assertions=off",
];

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let runtime_dir = manifest_dir.join("..").join("runtime").join("src");
    let lib_src = runtime_dir.join("lib.rs");
    let host_src = runtime_dir.join("host.rs");
    let core_src = runtime_dir.join("runtime_core.rs");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let wasm_src = runtime_dir.join("wasm.rs");
    let archive = out_dir.join("libsnake_runtime.a");
    let host_archive = out_dir.join("libsnake_runtime_host.a");
    let host_object = out_dir.join("snake_runtime_host.o");
    let wasm_object = out_dir.join("snake_runtime_wasm.o");

    println!("cargo:rerun-if-changed={}", lib_src.display());
    println!("cargo:rerun-if-changed={}", host_src.display());
    println!("cargo:rerun-if-changed={}", core_src.display());
    println!("cargo:rerun-if-changed={}", wasm_src.display());
    println!("cargo:rerun-if-env-changed=RUSTC");
    println!("cargo:rerun-if-env-changed=AR");

    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());

    let mut full = Command::new(&rustc);
    full.args(RUNTIME_FLAGS)
        .args(["--crate-name=snake_runtime", "--crate-type=staticlib"])
        .arg(&lib_src)
        .arg("-o")
        .arg(&archive);
    run(full, "full snake-runtime staticlib");
    let runtime_bytes = std::fs::read(&archive).expect("read embedded runtime archive");
    let runtime_digest = cache_digest(&[b"embedded-runtime", runtime_bytes.as_slice()]);
    println!("cargo:rustc-env=SNAKE_RUNTIME_DIGEST={runtime_digest}");

    let mut host = Command::new(&rustc);
    host.args(RUNTIME_FLAGS)
        .args([
            "--crate-name=snake_runtime_host",
            "--crate-type=rlib",
            "--emit=obj",
        ])
        .arg(&host_src)
        .arg("-o")
        .arg(&host_object);
    run(host, "host-compatible snake runtime object");

    let ar = env::var("AR").unwrap_or_else(|_| "ar".to_string());
    let mut archive_host = Command::new(&ar);
    archive_host
        .args(["rcs"])
        .arg(&host_archive)
        .arg(&host_object);
    run(archive_host, "host-compatible snake runtime archive");

    // Freestanding `wasm32-unknown-unknown` runtime object (D029). This is an
    // `rlib` object only; the wasm target must be installed (`rustup target
    // add wasm32-unknown-unknown`). A missing target fails the build loudly
    // instead of silently omitting wasm support.
    let mut wasm = Command::new(&rustc);
    wasm.args(RUNTIME_FLAGS)
        .args([
            "--target=wasm32-unknown-unknown",
            "--crate-name=snake_runtime_wasm",
            "--crate-type=rlib",
            "--emit=obj",
        ])
        .arg(&wasm_src)
        .arg("-o")
        .arg(&wasm_object);
    let status = wasm.status().unwrap_or_else(|error| {
        panic!("failed to run `{rustc}` for the freestanding wasm32 snake runtime: {error}")
    });
    if !status.success() {
        panic!(
            "freestanding wasm32 snake runtime failed with status {status}; \
             install the `wasm32-unknown-unknown` rustup target"
        );
    }
    let wasm_bytes = std::fs::read(&wasm_object).expect("read embedded wasm runtime object");
    let wasm_digest = cache_digest(&[b"embedded-wasm-runtime", wasm_bytes.as_slice()]);
    println!("cargo:rustc-env=SNAKE_WASM_RUNTIME_DIGEST={wasm_digest}");
}

fn run(mut command: Command, what: &str) {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command
        .status()
        .unwrap_or_else(|error| panic!("failed to run `{program}` for {what}: {error}"));
    if !status.success() {
        panic!("{what} failed with status {status}");
    }
}
