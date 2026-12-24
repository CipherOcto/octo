//! Build script: compile the `snake-runtime` crate source into a static archive
//! and place it in OUT_DIR so `snake-compiler` can embed it.
//!
//! The runtime is `#![no_std]` with `panic = "abort"`, so it cannot be built
//! as a normal Rust library dependency under `cargo test` (the test profile
//! forces unwinding and links `std`). Compiling it here with `rustc` produces
//! the same staticlib artifact as `cargo build -p snake-runtime` while keeping
//! `cargo test` and `cargo run -p snake-cli` self-contained.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let runtime_src = manifest_dir
        .join("..")
        .join("runtime")
        .join("src")
        .join("lib.rs");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let archive = out_dir.join("libsnake_runtime.a");

    println!("cargo:rerun-if-changed={}", runtime_src.display());
    println!("cargo:rerun-if-env-changed=RUSTC");

    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let status = Command::new(&rustc)
        .args([
            "--edition=2024",
            "--crate-name=snake_runtime",
            "--crate-type=staticlib",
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
        ])
        .arg(&runtime_src)
        .arg("-o")
        .arg(&archive)
        .status()
        .unwrap_or_else(|error| panic!("failed to run rustc `{rustc}`: {error}"));
    if !status.success() {
        panic!("failed to build snake-runtime staticlib");
    }
}
