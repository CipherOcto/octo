//! Second example Rust bridge used by the multi-cdylib interop test.
//!
//! It intentionally reuses the same private helper names and types as the
//! first bridge so the test exercises two Rust shared libraries whose internal
//! Rust symbols overlap; only the `#[unsafe(no_mangle)]` export names differ.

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
pub extern "C" fn rs_mul(a: i64, b: i64) -> i64 {
    a.wrapping_mul(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_second_greet(name: SnakeStr) -> SnakeStr {
    let mut out = Vec::from(&b"second: "[..]);
    out.extend_from_slice(borrowed_bytes(name));
    owned_bytes(&out)
}
