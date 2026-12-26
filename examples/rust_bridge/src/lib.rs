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
#[derive(Clone, Copy)]
pub struct SnakeStr {
    pub ptr: *const u8,
    pub len: usize,
}

/// Ownership-transferring list views (D036/D095): the C ABI transfers
/// ownership of the heap buffer to the callee. `Int` elements are `i64`;
/// `Bool` elements are one byte each (`0` or `1`); `Str` elements are
/// `SnakeStr` buffers owned by the list. The callee releases the element array
/// (and, for `List[Str]`, every element buffer) with `snake_free` after copying
/// out any values it needs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeIntList {
    pub ptr: *mut i64,
    pub len: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeBoolList {
    pub ptr: *mut u8,
    pub len: i64,
}

/// C ABI string list (D095). Ownership of the element array and of every
/// string buffer transfers with the list; the bridge releases both with
/// `snake_free` after copying out what it needs.
/// Scalar C-ABI option view (D100). `tag == 0` is `Some` with the payload in
/// `payload` (`i64` for `Option[Int]`, `0`/`1` for `Option[Bool]`); any
/// non-zero tag is `None`, where the bridge ignores the payload slot and
/// returns `0`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOption {
    pub tag: i64,
    pub payload: i64,
}

/// Affine C-ABI string option view (D101). `tag == 0` is `Some` with an owned
/// `SnakeStr` buffer that the bridge releases with `snake_free`; any non-zero
/// tag is `None` and the bridge ignores the payload slot. Returned `Some`
/// buffers are allocated through `snake_alloc` and transfer to snake.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOptionStr {
    pub tag: i64,
    pub value: SnakeStr,
}

/// Affine C-ABI list option view (D102). `tag == 0` is `Some` with an owned
/// `SnakeIntList` whose buffer the bridge releases with `snake_free`; any
/// non-zero tag is `None` and the bridge ignores the payload slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOptionList {
    pub tag: i64,
    pub value: SnakeIntList,
}

/// Scalar C-ABI result view (D103). `tag == 0` is `Ok` and any non-zero tag is
/// `Err`; `payload` carries the active payload (`i64` for `Int`, `0`/`1` for
/// `Bool`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeResult {
    pub tag: i64,
    pub payload: i64,
}

/// Affine C-ABI string result view (D104). `tag == 0` is `Ok` and any non-zero
/// tag is `Err`; `value` is an owned `SnakeStr` buffer that the bridge releases
/// with `snake_free`. Returned buffers are allocated through `snake_alloc` and
/// transfer to snake.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeResultStr {
    pub tag: i64,
    pub value: SnakeStr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStrList {
    pub ptr: *mut SnakeStr,
    pub len: i64,
}

/// Nested C-ABI list views (D097): the outer element array holds `%T.CList`
/// entries, so each element is the same `{ptr, len}` layout as the scalar
/// list structs, and ownership of every nested array transfers recursively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeIntListList {
    pub ptr: *mut SnakeIntList,
    pub len: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStrListList {
    pub ptr: *mut SnakeStrList,
    pub len: i64,
}

unsafe extern "C" {
    fn snake_alloc(size: i64) -> *mut u8;
    fn snake_free(ptr: *mut u8);
}

fn take_ints(list: SnakeIntList) -> Vec<i64> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        // SAFETY: snake transfers ownership of `list.ptr` for `list.len`
        // initialized `i64` elements.
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    // SAFETY: the C ABI transferred ownership to this bridge.
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn owned_ints(values: &[i64]) -> SnakeIntList {
    let byte_len = values.len() * std::mem::size_of::<i64>();
    // SAFETY: ownership of the returned buffer transfers to snake.
    let ptr = unsafe { snake_alloc(byte_len as i64) } as *mut i64;
    if !values.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };
    }
    SnakeIntList {
        ptr,
        len: values.len() as i64,
    }
}

fn take_bools(list: SnakeBoolList) -> Vec<u8> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        // SAFETY: snake transfers ownership of `list.ptr` for `list.len`
        // one-byte `Bool` elements.
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    // SAFETY: the C ABI transferred ownership to this bridge.
    unsafe { snake_free(list.ptr) };
    values
}

fn owned_bools(values: &[u8]) -> SnakeBoolList {
    // SAFETY: ownership of the returned buffer transfers to snake.
    let ptr = unsafe { snake_alloc(values.len() as i64) };
    if !values.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };
    }
    SnakeBoolList {
        ptr,
        len: values.len() as i64,
    }
}

fn take_strs(list: SnakeStrList) -> Vec<Vec<u8>> {
    let mut values = Vec::new();
    if list.len > 0 {
        // SAFETY: snake transfers ownership of `list.ptr` for `list.len`
        // initialized `SnakeStr` elements.
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for element in elements {
            let bytes = if element.len == 0 {
                Vec::new()
            } else {
                // SAFETY: each element buffer is owned and valid for `len` bytes.
                unsafe { std::slice::from_raw_parts(element.ptr, element.len) }.to_vec()
            };
            // SAFETY: ownership of every element buffer transfers to this bridge.
            unsafe { snake_free(element.ptr as *mut u8) };
            values.push(bytes);
        }
    }
    // SAFETY: ownership of the element array transfers to this bridge.
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn owned_strs(values: &[Vec<u8>]) -> SnakeStrList {
    let byte_len = values.len() * std::mem::size_of::<SnakeStr>();
    // SAFETY: ownership of the returned element array transfers to snake.
    let ptr = unsafe { snake_alloc(byte_len as i64) } as *mut SnakeStr;
    for (index, value) in values.iter().enumerate() {
        let bytes = owned_bytes(value);
        // SAFETY: `ptr` has room for `values.len()` elements; index is in range.
        unsafe { std::ptr::write(ptr.add(index), bytes) };
    }
    SnakeStrList {
        ptr,
        len: values.len() as i64,
    }
}

fn take_nested_ints(list: SnakeIntListList) -> Vec<Vec<i64>> {
    let mut rows = Vec::new();
    if list.len > 0 {
        // SAFETY: each outer element is an owned `SnakeIntList` view.
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            rows.push(take_ints(element));
        }
    }
    // SAFETY: ownership of the outer element array transfers to this bridge.
    unsafe { snake_free(list.ptr as *mut u8) };
    rows
}

fn owned_nested_ints(rows: &[Vec<i64>]) -> SnakeIntListList {
    let byte_len = rows.len() * std::mem::size_of::<SnakeIntList>();
    // SAFETY: ownership of the returned outer array transfers to snake.
    let ptr = unsafe { snake_alloc(byte_len as i64) } as *mut SnakeIntList;
    for (index, row) in rows.iter().enumerate() {
        let inner = owned_ints(row);
        // SAFETY: `ptr` has room for `rows.len()` elements; index is in range.
        unsafe { std::ptr::write(ptr.add(index), inner) };
    }
    SnakeIntListList {
        ptr,
        len: rows.len() as i64,
    }
}

fn take_nested_strs(list: SnakeStrListList) -> Vec<Vec<Vec<u8>>> {
    let mut rows = Vec::new();
    if list.len > 0 {
        // SAFETY: each outer element is an owned `SnakeStrList` view.
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            rows.push(take_strs(element));
        }
    }
    // SAFETY: ownership of the outer element array transfers to this bridge.
    unsafe { snake_free(list.ptr as *mut u8) };
    rows
}

fn owned_nested_strs(rows: &[Vec<Vec<u8>>]) -> SnakeStrListList {
    let byte_len = rows.len() * std::mem::size_of::<SnakeStrList>();
    // SAFETY: ownership of the returned outer array transfers to snake.
    let ptr = unsafe { snake_alloc(byte_len as i64) } as *mut SnakeStrList;
    for (index, row) in rows.iter().enumerate() {
        let inner = owned_strs(row);
        // SAFETY: `ptr` has room for `rows.len()` elements; index is in range.
        unsafe { std::ptr::write(ptr.add(index), inner) };
    }
    SnakeStrListList {
        ptr,
        len: rows.len() as i64,
    }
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

#[unsafe(no_mangle)]
pub extern "C" fn rs_sum(xs: SnakeIntList) -> i64 {
    take_ints(xs).into_iter().sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_double_all(xs: SnakeIntList) -> SnakeIntList {
    let doubled: Vec<i64> = take_ints(xs)
        .into_iter()
        .map(|value| value.wrapping_mul(2))
        .collect();
    owned_ints(&doubled)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_count_true(flags: SnakeBoolList) -> i64 {
    take_bools(flags)
        .into_iter()
        .filter(|&flag| flag != 0)
        .count() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_invert_all(flags: SnakeBoolList) -> SnakeBoolList {
    let inverted: Vec<u8> = take_bools(flags)
        .into_iter()
        .map(|flag| if flag == 0 { 1 } else { 0 })
        .collect();
    owned_bools(&inverted)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_str_join(xs: SnakeStrList) -> SnakeStr {
    let mut out = Vec::new();
    for (index, value) in take_strs(xs).into_iter().enumerate() {
        if index > 0 {
            out.push(b'|');
        }
        out.extend_from_slice(&value);
    }
    owned_bytes(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_str_reverse(xs: SnakeStrList) -> SnakeStrList {
    let mut values = take_strs(xs);
    values.reverse();
    owned_strs(&values)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_sum(xs: SnakeIntListList) -> i64 {
    take_nested_ints(xs)
        .into_iter()
        .flatten()
        .fold(0i64, i64::wrapping_add)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_double(xs: SnakeIntListList) -> SnakeIntListList {
    let doubled: Vec<Vec<i64>> = take_nested_ints(xs)
        .into_iter()
        .map(|row| row.into_iter().map(|value| value.wrapping_mul(2)).collect())
        .collect();
    owned_nested_ints(&doubled)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_str_join(xs: SnakeStrListList) -> SnakeStr {
    let mut out = Vec::new();
    for (row_index, row) in take_nested_strs(xs).into_iter().enumerate() {
        if row_index > 0 {
            out.push(b'/');
        }
        for (column_index, value) in row.into_iter().enumerate() {
            if column_index > 0 {
                out.push(b',');
            }
            out.extend_from_slice(&value);
        }
    }
    owned_bytes(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_str_wrap(xs: SnakeStrListList) -> SnakeStrListList {
    let wrapped: Vec<Vec<Vec<u8>>> = take_nested_strs(xs)
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|mut value| {
                    value.push(b'!');
                    value
                })
                .collect()
        })
        .collect();
    owned_nested_strs(&wrapped)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_inc(x: SnakeOption) -> SnakeOption {
    if x.tag == 0 {
        SnakeOption {
            tag: 0,
            payload: x.payload.wrapping_add(1),
        }
    } else {
        SnakeOption { tag: 1, payload: 0 }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_not(x: SnakeOption) -> SnakeOption {
    if x.tag == 0 {
        SnakeOption {
            tag: 0,
            payload: i64::from(x.payload == 0),
        }
    } else {
        SnakeOption { tag: 1, payload: 0 }
    }
}

fn take_option_str(option: SnakeOptionStr) -> Option<Vec<u8>> {
    if option.tag != 0 {
        return None;
    }
    let bytes = if option.value.len == 0 {
        Vec::new()
    } else {
        // SAFETY: snake transfers ownership of the buffer for `len` bytes.
        unsafe { std::slice::from_raw_parts(option.value.ptr, option.value.len) }.to_vec()
    };
    // SAFETY: ownership of the string buffer transferred to this bridge.
    unsafe { snake_free(option.value.ptr as *mut u8) };
    Some(bytes)
}

fn owned_option_str(bytes: Option<&[u8]>) -> SnakeOptionStr {
    match bytes {
        Some(value) => SnakeOptionStr {
            tag: 0,
            value: owned_bytes(value),
        },
        None => SnakeOptionStr {
            tag: 1,
            value: SnakeStr {
                ptr: std::ptr::null(),
                len: 0,
            },
        },
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_str_len(x: SnakeOptionStr) -> i64 {
    take_option_str(x).map_or(-1, |value| value.len() as i64)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_str_wrap(x: SnakeOptionStr) -> SnakeOptionStr {
    match take_option_str(x) {
        Some(mut value) => {
            let mut out = Vec::from(&b"["[..]);
            out.append(&mut value);
            out.push(b']');
            owned_option_str(Some(&out))
        }
        None => owned_option_str(None),
    }
}

fn take_option_list(option: SnakeOptionList) -> Option<Vec<i64>> {
    if option.tag != 0 {
        return None;
    }
    Some(take_ints(option.value))
}

fn owned_option_list(values: Option<&[i64]>) -> SnakeOptionList {
    match values {
        Some(values) => SnakeOptionList {
            tag: 0,
            value: owned_ints(values),
        },
        None => SnakeOptionList {
            tag: 1,
            value: SnakeIntList {
                ptr: std::ptr::null_mut(),
                len: 0,
            },
        },
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_list_sum(x: SnakeOptionList) -> i64 {
    take_option_list(x).map_or(-1, |values| {
        values.into_iter().fold(0i64, i64::wrapping_add)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_list_double(x: SnakeOptionList) -> SnakeOptionList {
    match take_option_list(x) {
        Some(values) => {
            let doubled: Vec<i64> = values
                .into_iter()
                .map(|value| value.wrapping_mul(2))
                .collect();
            owned_option_list(Some(&doubled))
        }
        None => owned_option_list(None),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_result_inc(x: SnakeResult) -> SnakeResult {
    if x.tag == 0 {
        SnakeResult {
            tag: 0,
            payload: x.payload.wrapping_add(1),
        }
    } else {
        SnakeResult {
            tag: 1,
            payload: x.payload,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_result_not(x: SnakeResult) -> SnakeResult {
    SnakeResult {
        tag: x.tag,
        payload: i64::from(x.payload == 0),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_result_swap(x: SnakeResult) -> SnakeResult {
    if x.tag == 0 {
        SnakeResult {
            tag: 1,
            payload: x.payload.wrapping_add(100),
        }
    } else {
        SnakeResult {
            tag: 0,
            payload: x.payload.wrapping_add(1),
        }
    }
}

fn take_result_str(result: SnakeResultStr) -> (i64, Vec<u8>) {
    let bytes = if result.value.len == 0 {
        Vec::new()
    } else {
        // SAFETY: snake transfers ownership of the active string buffer.
        unsafe { std::slice::from_raw_parts(result.value.ptr, result.value.len) }.to_vec()
    };
    // SAFETY: ownership of the string buffer transferred to this bridge.
    unsafe { snake_free(result.value.ptr as *mut u8) };
    (result.tag, bytes)
}

fn owned_result_str(tag: i64, bytes: &[u8]) -> SnakeResultStr {
    SnakeResultStr {
        tag,
        value: owned_bytes(bytes),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_resstr_len(x: SnakeResultStr) -> i64 {
    let (_, bytes) = take_result_str(x);
    bytes.len() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_resstr_wrap(x: SnakeResultStr) -> SnakeResultStr {
    let (tag, mut bytes) = take_result_str(x);
    let mut out = Vec::new();
    if tag == 0 {
        out.push(b'[');
        out.append(&mut bytes);
        out.push(b']');
        owned_result_str(0, &out)
    } else {
        out.push(b'!');
        out.append(&mut bytes);
        out.push(b'!');
        owned_result_str(1, &out)
    }
}
