//! Example native Rust bridge for snake's `extern "Rust":` declarations.
//!
//! Build it as a shared library (`cdylib`):
//!
//! ```sh
//! cargo build --release --manifest-path examples/rust_native_bridge/Cargo.toml
//! snake run examples/rust_native_interop.snake \
//!   --link examples/rust_native_bridge/target/release/libsnake_native_bridge.so
//! ```
//!
//! These are ordinary `#[unsafe(no_mangle)] pub fn` items using the Rust
//! calling convention and plain Rust types (`i64`, `bool`, `&str`). There is
//! no `extern "C"` ABI or `#[repr(C)]` shim; the native Rust ABI profile is
//! pinned to Rust 1.96.0 x86-64 Linux for the prototype (D026).

#[unsafe(no_mangle)]
pub fn native_add(a: i64, b: i64) -> i64 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn native_not(flag: bool) -> bool {
    !flag
}

#[unsafe(no_mangle)]
pub fn native_len(text: &str) -> i64 {
    text.len() as i64
}
