//! Host-compatible snake runtime object for Rust `std` hosts.
//!
//! This entry point exposes the same `snake_*` C ABI as `lib.rs` but omits the
//! `#[panic_handler]` and `rust_eh_personality` definitions. A Rust host
//! already provides those through `std`/`core`; defining them again in the
//! snake runtime causes duplicate-symbol link errors. Compiled by
//! `crates/compiler/build.rs` to an object archive embedded in the compiler
//! and printed by `snake runtime --host -o <path>` (D022).

#![no_std]
#![allow(dead_code)]

#[path = "runtime_core.rs"]
mod runtime_core;
