//! snake runtime: a `#![no_std]` Rust staticlib with a C ABI.
//!
//! Linked by Clang into every native executable produced by `snake`.
//! M0 exposes only the primitives the walking skeleton needs: writing bytes
//! to stdout, writing an abort message to stderr and exiting nonzero.
//!
//! The runtime relies on the C library (`write`, `_exit`) provided by the
//! Clang link step; it does not link `std` and uses no allocator yet.

#![no_std]

use core::panic::PanicInfo;

unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn _exit(status: i32) -> !;
}

/// Write `bytes` to `fd`, retrying short writes but not `EINTR` loops.
unsafe fn write_all(fd: i32, bytes: *const u8, len: usize) {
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

/// The runtime's abort path: write a message to stderr, then exit with
/// status 1. Source-located compiler failures (bounds, overflow, contracts)
/// route through this function in later milestones.
#[unsafe(no_mangle)]
pub extern "C" fn snake_abort(msg: *const u8, len: usize) -> ! {
    unsafe {
        write_all(2, msg, len);
        let nl: u8 = b'\n';
        write_all(2, &nl, 1);
        _exit(1)
    }
}

/// `print` builtin: write `len` bytes from `ptr` to stdout, then a newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print(ptr: *const u8, len: usize) {
    unsafe {
        write_all(1, ptr, len);
        let nl: u8 = b'\n';
        write_all(1, &nl, 1);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    const MSG: &[u8] = b"snake runtime panic";
    snake_abort(MSG.as_ptr(), MSG.len())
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
