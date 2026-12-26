#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStr { pub ptr: *const u8, pub len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeIntList { pub ptr: *mut i64, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeBoolList { pub ptr: *mut u8, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOption { pub tag: i64, pub payload: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOptionStr { pub tag: i64, pub value: SnakeStr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOptionList { pub tag: i64, pub value: SnakeIntList }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeResult { pub tag: i64, pub payload: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeResultStr { pub tag: i64, pub value: SnakeStr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeOptionStrList { pub tag: i64, pub value: SnakeStrList }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStrList { pub ptr: *mut SnakeStr, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeIntListList { pub ptr: *mut SnakeIntList, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStrListList { pub ptr: *mut SnakeStrList, pub len: i64 }

unsafe extern "C" {
    fn lib_a_add(x: i64) -> i64;
    fn lib_a_greet(name: SnakeStr) -> SnakeStr;
    fn lib_a_lit() -> SnakeStr;
    fn lib_b_double(x: i64) -> i64;
    fn lib_b_not(flag: bool) -> bool;
    fn lib_b_buy() -> SnakeStr;
    fn lib_a_sum(xs: SnakeIntList) -> i64;
    fn lib_a_twice(xs: SnakeIntList) -> SnakeIntList;
    fn lib_b_count_true(flags: SnakeBoolList) -> i64;
    fn lib_b_invert(flags: SnakeBoolList) -> SnakeBoolList;
    fn lib_a_join_strs(xs: SnakeStrList) -> SnakeStr;
    fn lib_a_echo_strs(xs: SnakeStrList) -> SnakeStrList;
    fn lib_a_str_pair(a: SnakeStr, b: SnakeStr) -> SnakeStrList;
    fn lib_a_empty_strs() -> SnakeStrList;
    fn lib_b_swap_strs(xs: SnakeStrList) -> SnakeStrList;
    fn lib_a_nested_echo(xs: SnakeIntListList) -> SnakeIntListList;
    fn lib_a_nested_make() -> SnakeIntListList;
    fn lib_a_nested_str_make() -> SnakeStrListList;
    fn lib_a_nested_str_join(xs: SnakeStrListList) -> SnakeStr;
    fn lib_b_nested_len(xs: SnakeIntListList) -> i64;
    fn lib_a_opt_inc(x: SnakeOption) -> SnakeOption;
    fn lib_a_opt_not(x: SnakeOption) -> SnakeOption;
    fn lib_b_opt_is_some(x: SnakeOption) -> bool;
    fn lib_a_opt_str_len(x: SnakeOptionStr) -> i64;
    fn lib_a_opt_str_wrap(x: SnakeOptionStr) -> SnakeOptionStr;
    fn lib_a_opt_str_lit() -> SnakeOptionStr;
    fn lib_b_opt_str_is_some(x: SnakeOptionStr) -> bool;
    fn lib_a_opt_list_len(x: SnakeOptionList) -> i64;
    fn lib_a_opt_list_echo(x: SnakeOptionList) -> SnakeOptionList;
    fn lib_a_opt_list_make() -> SnakeOptionList;
    fn lib_b_opt_list_is_some(x: SnakeOptionList) -> bool;
    fn lib_a_opt_str_list_join(x: SnakeOptionStrList) -> SnakeStr;
    fn lib_a_res_inc(x: SnakeResult) -> SnakeResult;
    fn lib_a_res_mixed(x: SnakeResult) -> SnakeResult;
    fn lib_b_res_swap(x: SnakeResult) -> SnakeResult;
    fn lib_b_res_ok(x: SnakeResult) -> bool;
    fn lib_a_resstr_wrap(x: SnakeResultStr) -> SnakeResultStr;
    fn lib_b_resstr_len(x: SnakeResultStr) -> i64;
    fn lib_b_resstr_flip(x: SnakeResultStr) -> SnakeResultStr;
    fn snake_alloc(size: i64) -> *mut u8;
    fn snake_free(ptr: *mut u8);
    fn snake_runtime_finish();
}

fn text(s: SnakeStr) -> String {
    let bytes = if s.len == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(s.ptr, s.len) } };
    String::from_utf8(bytes.to_vec()).unwrap()
}
fn take_owned(s: SnakeStr) -> String {
    let out = text(s);
    unsafe { snake_free(s.ptr as *mut u8) };
    out
}
fn alloc_ints(values: &[i64]) -> SnakeIntList {
    let ptr = unsafe { snake_alloc((values.len() * 8) as i64) } as *mut i64;
    if !values.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };
    }
    SnakeIntList { ptr, len: values.len() as i64 }
}

fn take_ints(list: SnakeIntList) -> Vec<i64> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn alloc_bools(values: &[bool]) -> SnakeBoolList {
    let bytes: Vec<u8> = values.iter().map(|&value| u8::from(value)).collect();
    let ptr = unsafe { snake_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    SnakeBoolList { ptr, len: bytes.len() as i64 }
}

fn take_bools(list: SnakeBoolList) -> Vec<u8> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    unsafe { snake_free(list.ptr) };
    values
}

fn alloc_strs(values: &[&str]) -> SnakeStrList {
    let byte_len = values.len() * std::mem::size_of::<SnakeStr>();
    let ptr = unsafe { snake_alloc(byte_len as i64) } as *mut SnakeStr;
    for (index, value) in values.iter().enumerate() {
        let buffer = unsafe { snake_alloc(value.len() as i64) };
        if !value.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(value.as_ptr(), buffer, value.len()) };
        }
        unsafe {
            std::ptr::write(ptr.add(index), SnakeStr { ptr: buffer, len: value.len() });
        }
    }
    SnakeStrList { ptr, len: values.len() as i64 }
}

fn take_strs(list: SnakeStrList) -> Vec<String> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for element in elements {
            let bytes = if element.len == 0 {
                Vec::new()
            } else {
                unsafe { std::slice::from_raw_parts(element.ptr, element.len) }.to_vec()
            };
            unsafe { snake_free(element.ptr as *mut u8) };
            values.push(String::from_utf8(bytes).unwrap());
        }
    }
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn alloc_opt_str(value: Option<&str>) -> SnakeOptionStr {
    match value {
        Some(text) => {
            let buffer = unsafe { snake_alloc(text.len() as i64) };
            if !text.is_empty() {
                unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, text.len()) };
            }
            SnakeOptionStr {
                tag: 0,
                value: SnakeStr { ptr: buffer, len: text.len() },
            }
        }
        None => SnakeOptionStr {
            tag: 1,
            value: SnakeStr { ptr: std::ptr::null(), len: 0 },
        },
    }
}

fn take_opt_str(option: SnakeOptionStr) -> Option<String> {
    if option.tag != 0 {
        return None;
    }
    let bytes = if option.value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(option.value.ptr, option.value.len) }.to_vec()
    };
    unsafe { snake_free(option.value.ptr as *mut u8) };
    Some(String::from_utf8(bytes).unwrap())
}

fn opt_list(values: &[i64]) -> SnakeOptionList {
    SnakeOptionList { tag: 0, value: alloc_ints(values) }
}

fn no_opt_list() -> SnakeOptionList {
    SnakeOptionList {
        tag: 1,
        value: SnakeIntList { ptr: std::ptr::null_mut(), len: 0 },
    }
}

fn take_opt_list(option: SnakeOptionList) -> Option<Vec<i64>> {
    if option.tag != 0 {
        return None;
    }
    Some(take_ints(option.value))
}

fn opt_str_list(values: &[&str]) -> SnakeOptionStrList {
    SnakeOptionStrList { tag: 0, value: alloc_strs(values) }
}

fn no_opt_str_list() -> SnakeOptionStrList {
    SnakeOptionStrList {
        tag: 1,
        value: SnakeStrList { ptr: std::ptr::null_mut(), len: 0 },
    }
}

fn alloc_nested_ints(rows: &[&[i64]]) -> SnakeIntListList {
    let ptr = unsafe { snake_alloc((rows.len() * std::mem::size_of::<SnakeIntList>()) as i64) }
        as *mut SnakeIntList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { std::ptr::write(ptr.add(index), alloc_ints(row)) };
    }
    SnakeIntListList { ptr, len: rows.len() as i64 }
}

fn take_nested_ints(list: SnakeIntListList) -> Vec<Vec<i64>> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            values.push(take_ints(element));
        }
    }
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn alloc_nested_strs(rows: &[&[&str]]) -> SnakeStrListList {
    let ptr = unsafe { snake_alloc((rows.len() * std::mem::size_of::<SnakeStrList>()) as i64) }
        as *mut SnakeStrList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { std::ptr::write(ptr.add(index), alloc_strs(row)) };
    }
    SnakeStrListList { ptr, len: rows.len() as i64 }
}

fn take_nested_strs(list: SnakeStrListList) -> Vec<Vec<String>> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            values.push(take_strs(element));
        }
    }
    unsafe { snake_free(list.ptr as *mut u8) };
    values
}

fn alloc_result_str(tag: i64, text: &str) -> SnakeResultStr {
    let buffer = unsafe { snake_alloc(text.len() as i64) };
    if !text.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, text.len()) };
    }
    SnakeResultStr {
        tag,
        value: SnakeStr { ptr: buffer, len: text.len() },
    }
}

fn take_result_str(result: SnakeResultStr) -> (i64, String) {
    let bytes = if result.value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(result.value.ptr, result.value.len) }.to_vec()
    };
    unsafe { snake_free(result.value.ptr as *mut u8) };
    (result.tag, String::from_utf8(bytes).unwrap())
}

fn main() {
    assert_eq!(unsafe { lib_a_add(5) }, 16);
    assert_eq!(unsafe { lib_b_double(5) }, 110);
    assert!(unsafe { lib_b_not(true) } == false);
    assert!(unsafe { lib_b_not(false) } == true);
    let name = b"snake";
    let owned = take_owned(unsafe { lib_a_greet(SnakeStr { ptr: name.as_ptr(), len: name.len() }) });
    assert_eq!(owned, "hello snake");
    assert_eq!(take_owned(unsafe { lib_a_lit() }), "literal");
    assert_eq!(take_owned(unsafe { lib_b_buy() }), "b-value");
    assert_eq!(unsafe { lib_a_sum(alloc_ints(&[1, 2, 3, 4])) }, 10);
    assert_eq!(
        unsafe { lib_a_sum(SnakeIntList { ptr: std::ptr::null_mut(), len: 0 }) },
        0
    );
    let doubled = take_ints(unsafe { lib_a_twice(alloc_ints(&[41, 7])) });
    assert_eq!(doubled, vec![82, 14]);
    assert_eq!(unsafe { lib_b_count_true(alloc_bools(&[true, false, true])) }, 2);
    let inverted = take_bools(unsafe { lib_b_invert(alloc_bools(&[true, false])) });
    assert_eq!(inverted, vec![0, 1]);
    assert_eq!(take_owned(unsafe { lib_a_join_strs(alloc_strs(&["a", "bb", "ccc"])) }), "a|bb|ccc");
    assert_eq!(take_owned(unsafe { lib_a_join_strs(alloc_strs(&[])) }), "");
    assert_eq!(take_owned(unsafe { lib_a_join_strs(alloc_strs(&["", "x"])) }), "|x");
    assert_eq!(
        take_strs(unsafe { lib_a_echo_strs(alloc_strs(&["first", "second", ""])) }),
        vec!["first".to_string(), "second".to_string(), String::new()]
    );
    let pair = take_strs(unsafe {
        lib_a_str_pair(
            SnakeStr { ptr: b"x".as_ptr(), len: 1 },
            SnakeStr { ptr: b"y".as_ptr(), len: 1 },
        )
    });
    assert_eq!(pair, vec!["x!".to_string(), "lit".to_string(), "y".to_string()]);
    assert!(take_strs(unsafe { lib_a_empty_strs() }).is_empty());
    assert_eq!(
        take_strs(unsafe { lib_b_swap_strs(alloc_strs(&["one", "two"])) }),
        vec!["two".to_string(), "one".to_string()]
    );
    assert_eq!(
        take_nested_ints(unsafe { lib_a_nested_echo(alloc_nested_ints(&[&[1, 2], &[], &[3]])) }),
        vec![vec![1, 2], vec![], vec![3]]
    );
    assert_eq!(
        take_nested_ints(unsafe { lib_a_nested_make() }),
        vec![vec![1, 2], vec![3]]
    );
    assert_eq!(unsafe { lib_b_nested_len(alloc_nested_ints(&[&[1], &[2, 3]])) }, 2);
    assert_eq!(unsafe { lib_b_nested_len(alloc_nested_ints(&[])) }, 0);
    assert_eq!(
        take_nested_strs(unsafe { lib_a_nested_str_make() }),
        vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["c".to_string()]
        ]
    );
    assert_eq!(
        take_owned(unsafe { lib_a_nested_str_join(alloc_nested_strs(&[&["x", ""], &["y"]])) }),
        "xy"
    );
    assert_eq!(
        take_owned(unsafe { lib_a_nested_str_join(alloc_nested_strs(&[])) }),
        ""
    );
    let opt_inc = unsafe { lib_a_opt_inc(SnakeOption { tag: 0, payload: 41 }) };
    assert_eq!((opt_inc.tag, opt_inc.payload), (0, 42));
    let opt_inc_none = unsafe { lib_a_opt_inc(SnakeOption { tag: 1, payload: 0 }) };
    assert_eq!(opt_inc_none.tag, 1);
    let opt_not = unsafe { lib_a_opt_not(SnakeOption { tag: 0, payload: 1 }) };
    assert_eq!((opt_not.tag, opt_not.payload), (0, 0));
    let opt_not_false = unsafe { lib_a_opt_not(SnakeOption { tag: 0, payload: 0 }) };
    assert_eq!((opt_not_false.tag, opt_not_false.payload), (0, 1));
    let opt_not_none = unsafe { lib_a_opt_not(SnakeOption { tag: 1, payload: 0 }) };
    assert_eq!(opt_not_none.tag, 1);
    assert!(unsafe { lib_b_opt_is_some(SnakeOption { tag: 0, payload: 7 }) });
    assert!(!unsafe { lib_b_opt_is_some(SnakeOption { tag: 1, payload: 0 }) });
    assert_eq!(unsafe { lib_a_opt_str_len(alloc_opt_str(Some("hello"))) }, 5);
    assert_eq!(unsafe { lib_a_opt_str_len(alloc_opt_str(Some(""))) }, 0);
    assert_eq!(unsafe { lib_a_opt_str_len(alloc_opt_str(None)) }, -1);
    assert!(unsafe { lib_b_opt_str_is_some(alloc_opt_str(Some("x"))) });
    assert!(!unsafe { lib_b_opt_str_is_some(alloc_opt_str(None)) });
    assert_eq!(
        take_opt_str(unsafe { lib_a_opt_str_wrap(alloc_opt_str(Some("abc"))) }),
        Some("[abc]".to_string())
    );
    assert_eq!(
        take_opt_str(unsafe { lib_a_opt_str_wrap(alloc_opt_str(Some(""))) }),
        Some("[]".to_string())
    );
    assert_eq!(take_opt_str(unsafe { lib_a_opt_str_wrap(alloc_opt_str(None)) }), None);
    assert_eq!(
        take_opt_str(unsafe { lib_a_opt_str_lit() }),
        Some("literal".to_string())
    );
    assert_eq!(unsafe { lib_a_opt_list_len(opt_list(&[1, 2, 3])) }, 3);
    assert_eq!(unsafe { lib_a_opt_list_len(opt_list(&[])) }, 0);
    assert_eq!(unsafe { lib_a_opt_list_len(no_opt_list()) }, -1);
    assert_eq!(
        take_opt_list(unsafe { lib_a_opt_list_echo(opt_list(&[4, 5])) }),
        Some(vec![4, 5])
    );
    assert_eq!(
        take_opt_list(unsafe { lib_a_opt_list_echo(no_opt_list()) }),
        None
    );
    assert_eq!(
        take_opt_list(unsafe { lib_a_opt_list_make() }),
        Some(vec![1, 2])
    );
    assert!(unsafe { lib_b_opt_list_is_some(opt_list(&[7])) });
    assert!(!unsafe { lib_b_opt_list_is_some(no_opt_list()) });
    assert_eq!(
        take_owned(unsafe { lib_a_opt_str_list_join(opt_str_list(&["a", "bb"])) }),
        "a|bb"
    );
    assert_eq!(
        take_owned(unsafe { lib_a_opt_str_list_join(opt_str_list(&[])) }),
        ""
    );
    assert_eq!(
        take_owned(unsafe { lib_a_opt_str_list_join(no_opt_str_list()) }),
        "none"
    );
    let res_inc = unsafe { lib_a_res_inc(SnakeResult { tag: 0, payload: 41 }) };
    assert_eq!((res_inc.tag, res_inc.payload), (0, 42));
    let res_inc_err = unsafe { lib_a_res_inc(SnakeResult { tag: 1, payload: 7 }) };
    assert_eq!((res_inc_err.tag, res_inc_err.payload), (1, 7));
    let res_mixed_ok = unsafe { lib_a_res_mixed(SnakeResult { tag: 0, payload: 21 }) };
    assert_eq!((res_mixed_ok.tag, res_mixed_ok.payload), (0, 42));
    let res_mixed_err = unsafe { lib_a_res_mixed(SnakeResult { tag: 1, payload: 0 }) };
    assert_eq!((res_mixed_err.tag, res_mixed_err.payload), (1, 1));
    let res_mixed_err_false = unsafe { lib_a_res_mixed(SnakeResult { tag: 1, payload: 1 }) };
    assert_eq!((res_mixed_err_false.tag, res_mixed_err_false.payload), (1, 0));
    let res_swap_ok = unsafe { lib_b_res_swap(SnakeResult { tag: 0, payload: 5 }) };
    assert_eq!((res_swap_ok.tag, res_swap_ok.payload), (1, 15));
    let res_swap_err = unsafe { lib_b_res_swap(SnakeResult { tag: 1, payload: 9 }) };
    assert_eq!((res_swap_err.tag, res_swap_err.payload), (0, 10));
    assert!(unsafe { lib_b_res_ok(SnakeResult { tag: 0, payload: 1 }) });
    assert!(!unsafe { lib_b_res_ok(SnakeResult { tag: 0, payload: 0 }) });
    assert!(unsafe { lib_b_res_ok(SnakeResult { tag: 1, payload: 0 }) });
    assert!(!unsafe { lib_b_res_ok(SnakeResult { tag: 1, payload: 1 }) });
    let wrapped_ok = take_result_str(unsafe { lib_a_resstr_wrap(alloc_result_str(0, "abc")) });
    assert_eq!(wrapped_ok, (0, "<abc>".to_string()));
    let wrapped_err = take_result_str(unsafe { lib_a_resstr_wrap(alloc_result_str(1, "x")) });
    assert_eq!(wrapped_err, (1, "[x]".to_string()));
    assert_eq!(unsafe { lib_b_resstr_len(alloc_result_str(0, "hello")) }, 5);
    assert_eq!(unsafe { lib_b_resstr_len(alloc_result_str(1, "")) }, 0);
    let flipped_ok = take_result_str(unsafe { lib_b_resstr_flip(alloc_result_str(0, "s")) });
    assert_eq!(flipped_ok, (1, "s".to_string()));
    let flipped_err = take_result_str(unsafe { lib_b_resstr_flip(alloc_result_str(1, "e")) });
    assert_eq!(flipped_err, (0, "e".to_string()));
    unsafe { snake_runtime_finish() };
    println!("rust-to-snake-ok");
}
