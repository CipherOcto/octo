//! Example Rust `std` host calling exported snake functions.
//!
//! Build the snake library and the host-compatible runtime archive first:
//!
//! ```sh
//! mkdir -p /tmp/snake_example
//! cargo run -q -p snake-cli -- build examples/rust_library.snake --library \
//!   -o /tmp/snake_example/libsnake_example.a
//! cargo run -q -p snake-cli -- runtime --host \
//!   -o /tmp/snake_example/libsnake_runtime_host.a
//! rustc --edition=2024 examples/rust_host.rs \
//!   -L native=/tmp/snake_example \
//!   -l static=snake_example -l static=snake_runtime_host \
//!   -o /tmp/snake_example/host
//! /tmp/snake_example/host
//! ```
//!
//! Only the C ABI crosses the boundary. `Str` parameters are borrowed views
//! valid for the call; `Str` returns are owned buffers allocated through
//! `snake_alloc` and must be released with `snake_free`. Call
//! `snake_runtime_finish` after freeing all returned strings to check for
//! snake leaks. Do not unwind across the boundary.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStr {
    pub ptr: *const u8,
    pub len: usize,
}

unsafe extern "C" {
    fn example_add(a: i64, b: i64) -> i64;
    fn example_not(flag: bool) -> bool;
    fn example_greet(name: SnakeStr) -> SnakeStr;
    fn example_literal() -> SnakeStr;
    fn snake_free(ptr: *mut u8);
    fn snake_runtime_finish();
}

fn borrowed(value: SnakeStr) -> &'static [u8] {
    if value.len == 0 {
        return &[];
    }
    // SAFETY: snake guarantees the borrowed view stays alive for the call.
    unsafe { std::slice::from_raw_parts(value.ptr, value.len) }
}

/// Copy an owned snake string to a Rust `String` and release the snake buffer.
fn take_owned(value: SnakeStr) -> String {
    let text = String::from_utf8(borrowed(value).to_vec()).expect("snake returned UTF-8");
    // SAFETY: snake returns `Str` values allocated through `snake_alloc`.
    unsafe { snake_free(value.ptr as *mut u8) };
    text
}

fn main() {
    assert_eq!(unsafe { example_add(20, 2) }, 42);
    assert!(unsafe { example_not(true) } == false);
    assert!(unsafe { example_not(false) } == true);

    let name = b"rust";
    let greeting = take_owned(unsafe {
        example_greet(SnakeStr {
            ptr: name.as_ptr(),
            len: name.len(),
        })
    });
    assert_eq!(greeting, "hello, rust");
    assert_eq!(take_owned(unsafe { example_literal() }), "snake-literal");

    // SAFETY: all snake allocations returned to the host were freed above.
    unsafe { snake_runtime_finish() };
    println!("rust host: ok");
}
