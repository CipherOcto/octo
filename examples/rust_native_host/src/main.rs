//! Example Rust `std` host consuming a generated snake crate directly.
//!
//! Generate the dependency crate, then run this host:
//!
//! ```sh
//! cargo run -q -p snake-cli -- build examples/rust_native_library.snake \
//!   --rust-crate examples/rust_native_crate
//! cargo run --manifest-path examples/rust_native_host/Cargo.toml
//! ```
//!
//! The generated crate calls snake through `extern "Rust"` declarations; no
//! `extern "C"` or `#[repr(C)]` shim appears on either side.

fn main() {
    assert_eq!(snake_rust_native_library::native_add(20, 22), 62);
    assert!(snake_rust_native_library::native_not(false));
    assert_eq!(snake_rust_native_library::native_len("native rust"), 11);
    println!("native rust host: ok");
}
