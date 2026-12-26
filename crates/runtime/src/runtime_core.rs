//! Shared `#![no_std]` runtime implementation.
//!
//! Compiled twice by `crates/compiler/build.rs`:
//! - via `lib.rs` as the full runtime staticlib for snake executables and
//!   snake->Rust `cdylib` bridges, and
//! - via `host.rs` as a host-compatible object for Rust `std` hosts that link
//!   snake libraries (no panic handler and no `rust_eh_personality` shim, so
//!   Rust's own `std`/`core` runtime symbols are not duplicated).
//!
//! Heap buffers allocated by `snake_alloc`/`snake_str_concat`/`snake_str_clone`
//! are owned by the generated program and released through `snake_free`.
//! `snake_runtime_finish` runs after the user `main` returns and aborts if any
//! allocation is still live.

use core::ffi::c_void;
use core::hint::spin_loop;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};

unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn _exit(status: i32) -> !;
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

#[cfg(unix)]
unsafe extern "C" {
    fn pthread_create(
        thread: *mut usize,
        attr: *const c_void,
        start_routine: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
        arg: *mut c_void,
    ) -> i32;
    fn pthread_join(thread: usize, retval: *mut *mut c_void) -> i32;
}

/// Serializes whole output lines across native worker threads (D115).
static OUTPUT_LOCK: AtomicBool = AtomicBool::new(false);

fn lock_output() {
    while OUTPUT_LOCK
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        spin_loop();
    }
}

fn unlock_output() {
    OUTPUT_LOCK.store(false, Ordering::Release);
}

/// Number of live heap allocations. Atomics keep the count sound across the
/// D115 `parallel_map` worker threads and single-threaded programs.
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
    lock_output();
    unsafe {
        write_all(2, msg, len);
        let nl: u8 = b'\n';
        write_all(2, &nl, 1);
        _exit(1)
    }
}

pub(crate) fn abort_static(msg: &[u8]) -> ! {
    snake_abort(msg.as_ptr(), msg.len())
}

/// `print` for `Str`: write `len` bytes from `ptr` to stdout, then a newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print(ptr: *const u8, len: usize) {
    lock_output();
    unsafe {
        write_all(1, ptr, len);
        let nl: u8 = b'\n';
        write_all(1, &nl, 1);
    }
    unlock_output();
}

/// Format a 64-bit signed value into `buf`, returning the start index.
fn format_i64(value: i64, buf: &mut [u8; 24]) -> usize {
    let negative = value < 0;
    let mut magnitude = if negative {
        (value as u64).wrapping_neg()
    } else {
        value as u64
    };
    let mut pos = buf.len();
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
    pos
}

/// `print` for `Int`: format the 64-bit signed value in decimal and write it
/// with a trailing newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print_int(value: i64) {
    let mut buf = [0u8; 24];
    let start = format_i64(value, &mut buf);
    lock_output();
    unsafe {
        write_all(1, buf.as_ptr().add(start), buf.len() - start);
        let nl: u8 = b'\n';
        write_all(1, &nl, 1);
    }
    unlock_output();
}

/// `print` for `Bool`: `flag != 0` prints `true`, otherwise `false`, with a
/// trailing newline.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print_bool(flag: u8) {
    let bytes: &[u8] = if flag != 0 { b"true\n" } else { b"false\n" };
    lock_output();
    unsafe {
        write_all(1, bytes.as_ptr(), bytes.len());
    }
    unlock_output();
}

/// `print` for fixed-width vectors (D119): format `[lane, lane, ...]` with a
/// trailing newline under one output lock so parallel workers cannot split a
/// vector line. `lanes` points at `lanes` i64 slots; Bool lanes are 0/1.
#[unsafe(no_mangle)]
pub extern "C" fn snake_print_vector(ptr: *const i64, lanes: usize, is_bool: u8) {
    lock_output();
    unsafe {
        write_all(1, b"[".as_ptr(), 1);
        for index in 0..lanes {
            if index > 0 {
                write_all(1, b", ".as_ptr(), 2);
            }
            let value = *ptr.add(index);
            if is_bool != 0 {
                let bytes: &[u8] = if value != 0 { b"true" } else { b"false" };
                write_all(1, bytes.as_ptr(), bytes.len());
            } else {
                let mut buf = [0u8; 24];
                let start = format_i64(value, &mut buf);
                write_all(1, buf.as_ptr().add(start), buf.len() - start);
            }
        }
        write_all(1, b"]\n".as_ptr(), 2);
    }
    unlock_output();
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
    LIVE_ALLOCATIONS.fetch_add(1, Ordering::AcqRel);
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
    let previous = LIVE_ALLOCATIONS.fetch_sub(1, Ordering::AcqRel);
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

/// Function-pointer type of a `parallel_map` worker: snake `(Int) -> Int`.
type ParallelWorker = unsafe extern "C" fn(i64) -> i64;

/// Function-pointer type of a context `parallel_map` worker (D121):
/// snake `(Int, Int) -> Int`.
type ParallelWorkerCtx = unsafe extern "C" fn(i64, i64) -> i64;

enum ParallelWorkerKind {
    Plain(ParallelWorker),
    WithContext(ParallelWorkerCtx),
}

struct ParallelMapContext {
    worker: ParallelWorkerKind,
    context: i64,
    count: usize,
    out: *mut i64,
    next: AtomicUsize,
}

unsafe extern "C" fn parallel_map_thread(arg: *mut c_void) -> *mut c_void {
    let context = unsafe { &*(arg as *const ParallelMapContext) };
    loop {
        let index = context.next.fetch_add(1, Ordering::Relaxed);
        if index >= context.count {
            break;
        }
        let value = match &context.worker {
            ParallelWorkerKind::Plain(worker) => unsafe { (worker)(index as i64) },
            ParallelWorkerKind::WithContext(worker) => unsafe {
                (worker)(index as i64, context.context)
            },
        };
        unsafe {
            context.out.add(index).write(value);
        }
    }
    ptr::null_mut()
}

/// Shared native `parallel_map` implementation (D115/D121): allocate the
/// result buffer (owned by the caller's `List[Int]`), run the worker for each
/// index on at most `min(count, 8)` pthreads, and return the buffer after all
/// joins. Each worker writes a disjoint slot, so result order is
/// deterministic.
fn run_parallel_map(worker: Option<ParallelWorkerKind>, count: i64, context: i64) -> *mut u8 {
    if count < 0 || count > i64::MAX / 8 {
        abort_static(b"snake runtime: parallel_map count out of range");
    }
    let count_usize = count as usize;
    let out = snake_alloc(count * 8) as *mut i64;
    if count == 0 {
        return out as *mut u8;
    }
    let Some(worker) = worker else {
        abort_static(b"snake runtime: parallel_map worker is null");
    };
    let workers = core::cmp::min(count_usize, 8);
    #[cfg(unix)]
    {
        let map_context = ParallelMapContext {
            worker,
            context,
            count: count_usize,
            out,
            next: AtomicUsize::new(0),
        };
        let mut threads = [0usize; 8];
        for slot in threads.iter_mut().take(workers) {
            let rc = unsafe {
                pthread_create(
                    slot,
                    ptr::null(),
                    parallel_map_thread,
                    &map_context as *const ParallelMapContext as *mut c_void,
                )
            };
            if rc != 0 {
                abort_static(b"snake runtime: cannot spawn parallel worker");
            }
        }
        for slot in threads.iter().take(workers) {
            let rc = unsafe { pthread_join(*slot, ptr::null_mut()) };
            if rc != 0 {
                abort_static(b"snake runtime: cannot join parallel worker");
            }
        }
    }
    #[cfg(not(unix))]
    {
        // Non-unix hosts fall back to the same deterministic index loop.
        let map_context = ParallelMapContext {
            worker,
            context,
            count: count_usize,
            out,
            next: AtomicUsize::new(0),
        };
        let _ = unsafe {
            parallel_map_thread(&map_context as *const ParallelMapContext as *mut c_void)
        };
    }
    out as *mut u8
}

/// Native `parallel_map` runtime helper (D115).
#[unsafe(no_mangle)]
pub extern "C" fn snake_parallel_map(worker: Option<ParallelWorker>, count: i64) -> *mut u8 {
    run_parallel_map(worker.map(ParallelWorkerKind::Plain), count, 0)
}

/// Native context `parallel_map` runtime helper (D121).
#[unsafe(no_mangle)]
pub extern "C" fn snake_parallel_map_ctx(
    worker: Option<ParallelWorkerCtx>,
    count: i64,
    context: i64,
) -> *mut u8 {
    run_parallel_map(worker.map(ParallelWorkerKind::WithContext), count, context)
}

/// Called by the `@main` wrapper after the user's main body returns normally.
/// Aborts when any tracked allocation is still live.
#[unsafe(no_mangle)]
pub extern "C" fn snake_runtime_finish() {
    if LIVE_ALLOCATIONS.load(Ordering::Acquire) != 0 {
        abort_static(b"snake runtime: memory leak detected");
    }
}
