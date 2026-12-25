//! Native Rust bridge for `extern "Rust":` declarations.
//!
//! These are ordinary `#[unsafe(no_mangle)] pub fn` items using the Rust
//! calling convention and plain Rust types (`i64`, `bool`, `&str`); there is
//! no `extern "C"` ABI or `#[repr(C)]` shim. Build as a `cdylib` with
//! `panic = "abort"` and pass it to `snake build`/`run` via `--link`.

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
