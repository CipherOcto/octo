//! snake runtime: a `#![no_std]` Rust staticlib with a C ABI.
//!
//! Linked by Clang into every native executable produced by `snake`.
//! Exposes printing for `Str`/`Int`/`Bool`, string concatenation, equality,
//! cloning, allocation/free with leak tracking, and the source-located abort
//! path used by arithmetic, bounds, and ownership traps.
//!
//! Heap buffers allocated by `snake_alloc`/`snake_str_concat`/`snake_str_clone`
//! are owned by the generated program and released through `snake_free`.
//! `snake_runtime_finish` runs after the user `main` returns and aborts if any
//! allocation is still live.

#![no_std]

use core::panic::PanicInfo;
use core::ptr;
use core::sync::atomic::{AtomicIsize, Ordering};

unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn _exit(status: i32) -> !;
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

/// Number of live heap allocations. Single-threaded generated programs, but
/// atomics keep the runtime sound without `unsafe` mutable statics.
static LIVE_ALLOCATIONS: AtomicIsize = AtomicIsize::new(0);

/// Write `bytes` to `fd`, retrying short writes.
unsafe fn write_all(fd: i32, bytes: *const u8, len: usize) {
    if len == 0 {
        return;
    }
    let mut written = 0usize;
    while written < len {
        // SAFETY: caller guarantees `bytes` is valid for `len` bytes.
        let n = unsafe { write(fd, bytes.add(written), len - written) };
        if n <= 0 {
            break;
        }
        written += n as usize;
    }
}

/// Runtime abort path: write a message to stderr, then exit with status 1.
#[unsafe(no_mangle)]
pub extern "C" fn snake_abort(msg: *const u8, len: usize) -> ! {
    unsafe {
        write_all(2, msg, len);
        let nl: u8 = b'\n';
        write_all(2, &nl, 1);
        _exit(1)
    }
}

fn abort_static(msg: &[u8]) -> ! {
    snake_abort(msg.as_ptr(), msg.len())
}

/// `print` for `Str`: write `len` bytes from `ptr` to stdout, then a newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print(ptr: *const u8, len: usize) {
    unsafe {
        write_all(1, ptr, len);
        let nl: u8 = b'\n';
        write_all(1, &nl, 1);
    }
}

/// `print` for `Int`: format the 64-bit signed value in decimal and write it
/// with a trailing newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print_int(value: i64) {
    let negative = value < 0;
    let mut magnitude = if negative {
        (value as u64).wrapping_neg()
    } else {
        value as u64
    };
    let mut buf = [0u8; 24];
    let mut pos = buf.len();
    pos -= 1;
    buf[pos] = b'\n';
    loop {
        pos -= 1;
        buf[pos] = b'0' + (magnitude % 10) as u8;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    if negative {
        pos -= 1;
        buf[pos] = b'-';
    }
    unsafe {
        write_all(1, buf.as_ptr().add(pos), buf.len() - pos);
    }
}

/// `print` for `Bool`: `flag != 0` prints `true`, otherwise `false`, with a
/// trailing newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print_bool(flag: u8) {
    let bytes: &[u8] = if flag != 0 { b"true\n" } else { b"false\n" };
    unsafe {
        write_all(1, bytes.as_ptr(), bytes.len());
    }
}

/// Allocate `size` bytes (at least one so the returned pointer is non-null)
/// and track the allocation for leak checking.
///
/// # Safety
/// The caller owns the returned buffer and must pass it to [`snake_free`].
#[unsafe(no_mangle)]
pub extern "C" fn snake_alloc(size: i64) -> *mut u8 {
    if size < 0 {
        abort_static(b"snake runtime: negative allocation size");
    }
    let requested = usize::try_from(size).unwrap_or(usize::MAX);
    let alloc = if requested == 0 { 1 } else { requested };
    let out = unsafe { malloc(alloc) };
    if out.is_null() {
        abort_static(b"snake runtime: out of memory");
    }
    LIVE_ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
    out
}

/// Release a buffer previously returned by [`snake_alloc`],
/// [`snake_str_concat`], or [`snake_str_clone`]. A null pointer is ignored.
#[unsafe(no_mangle)]
pub extern "C" fn snake_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        free(ptr);
    }
    let previous = LIVE_ALLOCATIONS.fetch_sub(1, Ordering::Relaxed);
    if previous <= 0 {
        abort_static(b"snake runtime: double free");
    }
}

/// Allocate a new byte buffer containing `a` followed by `b` and track it for
/// leak checking. The caller owns the returned buffer.
#[unsafe(no_mangle)]
pub extern "C" fn snake_str_concat(
    a_ptr: *const u8,
    a_len: usize,
    b_ptr: *const u8,
    b_len: usize,
) -> *mut u8 {
    let Some(total) = a_len.checked_add(b_len) else {
        abort_static(b"snake runtime: string length overflow");
    };
    let total_i64 = i64::try_from(total).unwrap_or(i64::MAX);
    let out = snake_alloc(total_i64);
    if a_len > 0 {
        unsafe {
            ptr::copy_nonoverlapping(a_ptr, out, a_len);
        }
    }
    if b_len > 0 {
        unsafe {
            ptr::copy_nonoverlapping(b_ptr, out.add(a_len), b_len);
        }
    }
    out
}

/// Allocate a copy of `len` bytes from `ptr` and track it for leak checking.
#[unsafe(no_mangle)]
pub extern "C" fn snake_str_clone(ptr: *const u8, len: usize) -> *mut u8 {
    let len_i64 = i64::try_from(len).unwrap_or(i64::MAX);
    let out = snake_alloc(len_i64);
    if len > 0 {
        unsafe {
            ptr::copy_nonoverlapping(ptr, out, len);
        }
    }
    out
}

/// Byte-wise string equality: returns 1 when equal, 0 otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn snake_str_eq(
    a_ptr: *const u8,
    a_len: usize,
    b_ptr: *const u8,
    b_len: usize,
) -> u8 {
    if a_len != b_len {
        return 0;
    }
    let mut index = 0usize;
    while index < a_len {
        let left = unsafe { *a_ptr.add(index) };
        let right = unsafe { *b_ptr.add(index) };
        if left != right {
            return 0;
        }
        index += 1;
    }
    1
}

/// Called by the `@main` wrapper after the user's main body returns normally.
/// Aborts when any tracked allocation is still live.
#[unsafe(no_mangle)]
pub extern "C" fn snake_runtime_finish() {
    if LIVE_ALLOCATIONS.load(Ordering::Relaxed) != 0 {
        abort_static(b"snake runtime: memory leak detected");
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    abort_static(b"snake runtime panic")
}

/// The precompiled `core` library shipped with the toolchain is built for
/// unwinding. When the staticlib pulls in a `core` panic helper (for example
/// a debug overflow check), the `core` object's unwind tables reference
/// `rust_eh_personality` through DWARF even though this runtime is compiled
/// with `panic = "abort"`.
///
/// The runtime never unwinds, so a no-op definition satisfies the linker.
/// This must stay `unsafe(no_mangle)` and C ABI so Clang/ld can resolve it.
#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}
