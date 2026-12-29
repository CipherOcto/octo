//! Freestanding `wasm32-unknown-unknown` octo runtime (D029).
//!
//! Compiled by `crates/compiler/build.rs` with
//! `rustc --target=wasm32-unknown-unknown -C panic=abort` and linked by
//! Clang/wasm-ld into every `octo build --library --target
//! wasm32-unknown-unknown` module. The module has zero imports:
//! - allocation is a bump heap starting at `@__heap_base` and grown with
//!   `memory.grow` (64 KiB pages);
//! - `octo_free` only updates the live-allocation counter (no reuse), and
//!   `octo_runtime_finish` traps if any allocation is still live;
//! - traps use the WebAssembly `unreachable` instruction (no message can be
//!   printed in a freestanding module); `octo_print*` also traps, because
//!   there is no stdout.
//!
//! The exported C ABI uses `i64` lengths to match the compiler's LLVM IR
//! declarations exactly (`declare ptr @octo_str_concat(ptr, i64, ptr, i64)`
//! etc.). On wasm32 Rust `usize` is 32-bit, so using `usize` in the exported
//! signatures would make wasm-ld report a function signature mismatch.

#![no_std]
#![allow(dead_code)]

use core::ptr;
use core::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

unsafe extern "C" {
    /// Linker-defined start of the heap; the wasm stack lives below it.
    static __heap_base: u8;
}

/// Number of live heap allocations tracked for leak detection.
static LIVE_ALLOCATIONS: AtomicIsize = AtomicIsize::new(0);
/// Next free byte (0 until the heap is initialized from `@__heap_base`).
static HEAP_PTR: AtomicUsize = AtomicUsize::new(0);
/// End of the currently committed linear-memory pages.
static HEAP_END: AtomicUsize = AtomicUsize::new(0);

const HEAP_ALIGN: usize = 8;
/// Keep heap addresses below 2 GiB so 32-bit size/page arithmetic cannot
/// overflow and `i64` lengths remain representable.
const MAX_HEAP_END: usize = i32::MAX as usize;

fn trap() -> ! {
    core::arch::wasm32::unreachable()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    trap()
}

/// Convert a non-negative `i64` length from the compiler's C ABI into a
/// wasm32 `usize`, trapping on negative or out-of-range values.
fn length_to_usize(len: i64, what: &'static str) -> usize {
    let _ = what;
    if len < 0 {
        trap();
    }
    match usize::try_from(len) {
        Ok(value) if value <= MAX_HEAP_END => value,
        _ => trap(),
    }
}

/// Allocate `size` bytes (at least one) from the bump heap and track the
/// allocation. The caller owns the returned buffer and must pass it to
/// [`octo_free`].
#[unsafe(no_mangle)]
pub extern "C" fn octo_alloc(size: i64) -> *mut u8 {
    if size < 0 {
        trap();
    }
    let requested = if size == 0 {
        1
    } else {
        length_to_usize(size, "allocation size")
    };
    let mut end = HEAP_END.load(Ordering::Relaxed);
    let mut ptr = HEAP_PTR.load(Ordering::Relaxed);
    if ptr == 0 {
        let base = unsafe { (&__heap_base as *const u8) as usize };
        ptr = base;
        end = base;
    }
    let Some(aligned) = ptr.checked_add(HEAP_ALIGN - 1).map(|v| v & !(HEAP_ALIGN - 1)) else {
        trap();
    };
    let Some(new_end) = aligned.checked_add(requested) else {
        trap();
    };
    if new_end > MAX_HEAP_END {
        trap();
    }
    if new_end > end {
        let needed = new_end - end;
        let pages = needed.div_ceil(65536);
        let previous = core::arch::wasm32::memory_grow(0, pages);
        if previous == usize::MAX {
            trap();
        }
        let Some(grown) = end.checked_add(pages * 65536) else {
            trap();
        };
        end = grown;
    }
    HEAP_PTR.store(new_end, Ordering::Relaxed);
    HEAP_END.store(end, Ordering::Relaxed);
    LIVE_ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
    aligned as *mut u8
}

/// Retire a buffer returned by [`octo_alloc`], [`octo_str_concat`], or
/// [`octo_str_clone`]. A null pointer is ignored. Memory is not reused;
/// decrementing the live counter detects double frees and leaks.
#[unsafe(no_mangle)]
pub extern "C" fn octo_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let previous = LIVE_ALLOCATIONS.fetch_sub(1, Ordering::Relaxed);
    if previous <= 0 {
        trap();
    }
}

/// Allocate a new buffer containing `a` followed by `b`.
#[unsafe(no_mangle)]
pub extern "C" fn octo_str_concat(
    a_ptr: *const u8,
    a_len: i64,
    b_ptr: *const u8,
    b_len: i64,
) -> *mut u8 {
    let a_len = length_to_usize(a_len, "string length");
    let b_len = length_to_usize(b_len, "string length");
    let Some(total) = a_len.checked_add(b_len) else {
        trap();
    };
    let out = octo_alloc(total as i64);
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

/// Allocate a copy of `len` bytes from `ptr`.
#[unsafe(no_mangle)]
pub extern "C" fn octo_str_clone(ptr: *const u8, len: i64) -> *mut u8 {
    let len = length_to_usize(len, "string length");
    let out = octo_alloc(len as i64);
    if len > 0 {
        unsafe {
            ptr::copy_nonoverlapping(ptr, out, len);
        }
    }
    out
}

/// Byte-wise string equality: returns 1 when equal, 0 otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn octo_str_eq(
    a_ptr: *const u8,
    a_len: i64,
    b_ptr: *const u8,
    b_len: i64,
) -> u8 {
    let a_len = length_to_usize(a_len, "string length");
    let b_len = length_to_usize(b_len, "string length");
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

/// Freestanding `memset` for compiler-generated optimization libcalls
/// (D348). LLVM can lower zero-initialized aggregate stores to `memset` at
/// `--opt 2`/`3`; volatile byte stores keep this implementation from being
/// recognized and rewritten back into a recursive `memset` call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dest: *mut u8, value: i32, count: usize) -> *mut u8 {
    let byte = value as u8;
    let mut index = 0usize;
    while index < count {
        unsafe {
            ptr::write_volatile(dest.add(index), byte);
        }
        index += 1;
    }
    dest
}

/// Freestanding `memcpy` for compiler-generated optimization libcalls (D348).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, count: usize) -> *mut u8 {
    let mut index = 0usize;
    while index < count {
        let byte = unsafe { ptr::read_volatile(src.add(index)) };
        unsafe {
            ptr::write_volatile(dest.add(index), byte);
        }
        index += 1;
    }
    dest
}

/// Freestanding `memmove` for compiler-generated optimization libcalls (D348).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn memmove(dest: *mut u8, src: *const u8, count: usize) -> *mut u8 {
    if (dest as usize) <= (src as usize) {
        let mut index = 0usize;
        while index < count {
            let byte = unsafe { ptr::read_volatile(src.add(index)) };
            unsafe {
                ptr::write_volatile(dest.add(index), byte);
            }
            index += 1;
        }
    } else {
        let mut index = count;
        while index > 0 {
            index -= 1;
            let byte = unsafe { ptr::read_volatile(src.add(index)) };
            unsafe {
                ptr::write_volatile(dest.add(index), byte);
            }
        }
    }
    dest
}

/// Freestanding `memcmp` for compiler-generated optimization libcalls (D348).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcmp(a: *const u8, b: *const u8, count: usize) -> i32 {
    let mut index = 0usize;
    while index < count {
        let left = unsafe { ptr::read_volatile(a.add(index)) };
        let right = unsafe { ptr::read_volatile(b.add(index)) };
        if left != right {
            return left as i32 - right as i32;
        }
        index += 1;
    }
    0
}

/// Called by the host after it has freed every returned buffer. Traps when
/// any tracked allocation is still live.
#[unsafe(no_mangle)]
pub extern "C" fn octo_runtime_finish() {
    if LIVE_ALLOCATIONS.load(Ordering::Relaxed) != 0 {
        trap();
    }
}

/// Freestanding wasm has no stdout: printing traps.
#[unsafe(no_mangle)]
pub extern "C" fn octo_print(_ptr: *const u8, _len: i64) {
    trap();
}

/// Freestanding wasm has no stdout: printing traps.
#[unsafe(no_mangle)]
pub extern "C" fn octo_print_int(_value: i64) {
    trap();
}

/// Freestanding wasm has no stdout: printing traps.
#[unsafe(no_mangle)]
pub extern "C" fn octo_print_bool(_flag: u8) {
    trap();
}

/// Freestanding wasm has no stdout: printing traps.
#[unsafe(no_mangle)]
pub extern "C" fn octo_print_vector(_ptr: *const i64, _lanes: i64, _is_bool: u8) {
    trap();
}

/// Runtime abort path: no message channel exists, so trap.
#[unsafe(no_mangle)]
pub extern "C" fn octo_abort(_msg: *const u8, _len: i64) -> ! {
    trap()
}
