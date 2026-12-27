//! Example Rust `std` host calling exported octo functions.
//!
//! Build the octo library and the host-compatible runtime archive first:
//!
//! ```sh
//! mkdir -p /tmp/octo_example
//! cargo run -q -p octo-cli -- build examples/rust_library.octo --library \
//!   -o /tmp/octo_example/libocto_example.a
//! cargo run -q -p octo-cli -- runtime --host \
//!   -o /tmp/octo_example/libocto_runtime_host.a
//! rustc --edition=2024 examples/rust_host.rs \
//!   -L native=/tmp/octo_example \
//!   -l static=octo_example -l static=octo_runtime_host \
//!   -o /tmp/octo_example/host
//! /tmp/octo_example/host
//! ```
//!
//! Only the C ABI crosses the boundary. `Str` parameters are borrowed views
//! valid for the call; `Str` returns are owned buffers allocated through
//! `octo_alloc` and must be released with `octo_free`. Call
//! `octo_runtime_finish` after freeing all returned strings to check for
//! octo leaks. Do not unwind across the boundary.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoStr {
    pub ptr: *const u8,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoIntList {
    pub ptr: *mut i64,
    pub len: i64,
}

unsafe extern "C" {
    fn example_add(a: i64, b: i64) -> i64;
    fn example_not(flag: bool) -> bool;
    fn example_greet(name: OctoStr) -> OctoStr;
    fn example_literal() -> OctoStr;
    fn example_sum(xs: OctoIntList) -> i64;
    fn example_twice(xs: OctoIntList) -> OctoIntList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn borrowed(value: OctoStr) -> &'static [u8] {
    if value.len == 0 {
        return &[];
    }
    // SAFETY: octo guarantees the borrowed view stays alive for the call.
    unsafe { std::slice::from_raw_parts(value.ptr, value.len) }
}

/// Copy an owned octo string to a Rust `String` and release the octo buffer.
fn take_owned(value: OctoStr) -> String {
    let text = String::from_utf8(borrowed(value).to_vec()).expect("octo returned UTF-8");
    // SAFETY: octo returns `Str` values allocated through `octo_alloc`.
    unsafe { octo_free(value.ptr as *mut u8) };
    text
}

fn alloc_ints(values: &[i64]) -> OctoIntList {
    let ptr = unsafe { octo_alloc((values.len() * 8) as i64) } as *mut i64;
    if !values.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };
    }
    OctoIntList { ptr, len: values.len() as i64 }
}

fn take_ints(list: OctoIntList) -> Vec<i64> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    unsafe { octo_free(list.ptr as *mut u8) };
    values
}

fn main() {
    assert_eq!(unsafe { example_add(20, 2) }, 42);
    assert!(unsafe { example_not(true) } == false);
    assert!(unsafe { example_not(false) } == true);

    let name = b"rust";
    let greeting = take_owned(unsafe {
        example_greet(OctoStr {
            ptr: name.as_ptr(),
            len: name.len(),
        })
    });
    assert_eq!(greeting, "hello, rust");
    assert_eq!(take_owned(unsafe { example_literal() }), "octo-literal");
    assert_eq!(unsafe { example_sum(alloc_ints(&[20, 22])) }, 42);
    assert_eq!(
        take_ints(unsafe { example_twice(alloc_ints(&[20, 21])) }),
        vec![40, 42]
    );

    // SAFETY: all octo allocations returned to the host were freed above.
    unsafe { octo_runtime_finish() };
    println!("rust host: ok");
}
