//! Second example Rust bridge used by the multi-cdylib interop test.
//!
//! It intentionally reuses the same private helper names and types as the
//! first bridge so the test exercises two Rust shared libraries whose internal
//! Rust symbols overlap; only the `#[unsafe(no_mangle)]` export names differ.

#[repr(C)]
pub struct OctoStr {
    pub ptr: *const u8,
    pub len: usize,
}

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}

fn borrowed_bytes(value: OctoStr) -> &'static [u8] {
    if value.len == 0 {
        return &[];
    }
    // SAFETY: octo guarantees the borrowed view stays alive for the call.
    unsafe { std::slice::from_raw_parts(value.ptr, value.len) }
}

fn owned_bytes(bytes: &[u8]) -> OctoStr {
    // SAFETY: octo_alloc returns a non-null buffer of `bytes.len()` bytes;
    // ownership transfers to octo, which will release it with octo_free.
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        }
    }
    OctoStr {
        ptr,
        len: bytes.len(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mul(a: i64, b: i64) -> i64 {
    a.wrapping_mul(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_second_greet(name: OctoStr) -> OctoStr {
    let mut out = Vec::from(&b"second: "[..]);
    out.extend_from_slice(borrowed_bytes(name));
    owned_bytes(&out)
}
