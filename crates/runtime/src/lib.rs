//! snake runtime: a `#![no_std]` Rust staticlib with a C ABI.
//!
//! Linked by Clang into every native executable produced by `snake`.
//! M1 exposes printing for `Str`/`Int`/`Bool`, string concatenation and
//! equality, and the source-located abort path used by arithmetic traps.
//!
//! String concatenation allocates with libc `malloc` and is intentionally not
//! freed in M1; deterministic ownership/drop of heap values arrives in M2.

#![no_std]

use core::panic::PanicInfo;
use core::ptr;

unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn _exit(status: i32) -> !;
    fn malloc(size: usize) -> *mut u8;
}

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

/// Allocate a new byte buffer containing `a` followed by `b`.
///
/// The returned pointer is non-null for zero-length results. The caller owns
/// the allocation; M1 never frees it (M2 adds deterministic drops).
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
    let alloc = if total == 0 { 1 } else { total };
    // SAFETY: malloc returns either null or a pointer valid for `alloc` bytes.
    let out = unsafe { malloc(alloc) };
    if out.is_null() {
        abort_static(b"snake runtime: out of memory");
    }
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
