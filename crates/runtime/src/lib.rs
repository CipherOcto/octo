//! snake runtime: a `#![no_std]` Rust staticlib with a C ABI.
//!
//! Linked by Clang into every native executable produced by `snake`.
//! Exposes printing for `Str`/`Int`/`Bool`, string concatenation, equality,
//! cloning, allocation/free with leak tracking, and the source-located abort
//! path used by arithmetic, bounds, and ownership traps.
//!
//! The implementation lives in `runtime_core.rs`; this entry adds the panic
//! handler and the unwind personality shim needed when linking a snake
//! executable with Clang. A Rust `std` host must use `host.rs` instead (see
//! D022) so its own panic/unwind runtime is not duplicated.

#![no_std]
#![allow(dead_code)]

#[path = "runtime_core.rs"]
mod runtime_core;

use core::panic::PanicInfo;

use runtime_core::abort_static;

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
