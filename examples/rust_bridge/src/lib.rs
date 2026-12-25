//! Example Rust bridge for snake's `extern "C"` declarations.
//!
//! Build it as a shared library (`cdylib`):
//!
//! ```sh
//! cargo build --release --manifest-path examples/rust_bridge/Cargo.toml
//! snake run examples/rust_interop.snake \
//!   --link examples/rust_bridge/target/release/libsnake_bridge.so
//! ```
//!
//! Only a stable C ABI crosses the boundary. `Int` is `int64_t`, `Bool` is
//! `bool`, and `Str` is a borrowed `{ptr, len}` view in parameters or an owned
//! `{ptr, len}` buffer allocated by `snake_alloc` in return position.
//! Do not unwind across these functions; snake links with `panic = "abort"`.

#[repr(C)]
pub struct SnakeStr {
    pub ptr: *const u8,
    pub len: usize,
}

unsafe extern "C" {
    fn snake_alloc(size: i64) -> *mut u8;
}

fn borrowed_bytes(value: SnakeStr) -> &'static [u8] {
    if value.len == 0 {
        return &[];
    }
    // SAFETY: snake guarantees the borrowed view stays alive for the call.
    unsafe { std::slice::from_raw_parts(value.ptr, value.len) }
}

fn owned_bytes(bytes: &[u8]) -> SnakeStr {
    // SAFETY: snake_alloc returns a non-null buffer of `bytes.len()` bytes;
    // ownership transfers to snake, which will release it with snake_free.
    let ptr = unsafe { snake_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        }
    }
    SnakeStr {
        ptr,
        len: bytes.len(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_add(a: i64, b: i64) -> i64 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_is_even(n: i64) -> bool {
    n % 2 == 0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_not(flag: bool) -> bool {
    !flag
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_greet(name: SnakeStr) -> SnakeStr {
    let mut out = Vec::from(&b"hello, "[..]);
    out.extend_from_slice(borrowed_bytes(name));
    out.push(b'!');
    owned_bytes(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_len(text: SnakeStr) -> i64 {
    borrowed_bytes(text).len() as i64
}
