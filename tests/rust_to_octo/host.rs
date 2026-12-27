#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoStr { pub ptr: *const u8, pub len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoIntList { pub ptr: *mut i64, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoBoolList { pub ptr: *mut u8, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOption { pub tag: i64, pub payload: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOptionStr { pub tag: i64, pub value: OctoStr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOptionList { pub tag: i64, pub value: OctoIntList }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoResult { pub tag: i64, pub payload: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoResultStr { pub tag: i64, pub value: OctoStr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOptionStrList { pub tag: i64, pub value: OctoStrList }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoStrList { pub ptr: *mut OctoStr, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoIntListList { pub ptr: *mut OctoIntList, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoStrListList { pub ptr: *mut OctoStrList, pub len: i64 }

unsafe extern "C" {
    fn lib_a_add(x: i64) -> i64;
    fn lib_a_greet(name: OctoStr) -> OctoStr;
    fn lib_a_lit() -> OctoStr;
    fn lib_b_double(x: i64) -> i64;
    fn lib_b_not(flag: bool) -> bool;
    fn lib_b_buy() -> OctoStr;
    fn lib_a_sum(xs: OctoIntList) -> i64;
    fn lib_a_twice(xs: OctoIntList) -> OctoIntList;
    fn lib_b_count_true(flags: OctoBoolList) -> i64;
    fn lib_b_invert(flags: OctoBoolList) -> OctoBoolList;
    fn lib_a_join_strs(xs: OctoStrList) -> OctoStr;
    fn lib_a_echo_strs(xs: OctoStrList) -> OctoStrList;
    fn lib_a_str_pair(a: OctoStr, b: OctoStr) -> OctoStrList;
    fn lib_a_empty_strs() -> OctoStrList;
    fn lib_b_swap_strs(xs: OctoStrList) -> OctoStrList;
    fn lib_a_nested_echo(xs: OctoIntListList) -> OctoIntListList;
    fn lib_a_nested_make() -> OctoIntListList;
    fn lib_a_nested_str_make() -> OctoStrListList;
    fn lib_a_nested_str_join(xs: OctoStrListList) -> OctoStr;
    fn lib_b_nested_len(xs: OctoIntListList) -> i64;
    fn lib_a_opt_inc(x: OctoOption) -> OctoOption;
    fn lib_a_opt_not(x: OctoOption) -> OctoOption;
    fn lib_b_opt_is_some(x: OctoOption) -> bool;
    fn lib_a_opt_str_len(x: OctoOptionStr) -> i64;
    fn lib_a_opt_str_wrap(x: OctoOptionStr) -> OctoOptionStr;
    fn lib_a_opt_str_lit() -> OctoOptionStr;
    fn lib_b_opt_str_is_some(x: OctoOptionStr) -> bool;
    fn lib_a_opt_list_len(x: OctoOptionList) -> i64;
    fn lib_a_opt_list_echo(x: OctoOptionList) -> OctoOptionList;
    fn lib_a_opt_list_make() -> OctoOptionList;
    fn lib_b_opt_list_is_some(x: OctoOptionList) -> bool;
    fn lib_a_opt_str_list_join(x: OctoOptionStrList) -> OctoStr;
    fn lib_a_res_inc(x: OctoResult) -> OctoResult;
    fn lib_a_res_mixed(x: OctoResult) -> OctoResult;
    fn lib_b_res_swap(x: OctoResult) -> OctoResult;
    fn lib_b_res_ok(x: OctoResult) -> bool;
    fn lib_a_resstr_wrap(x: OctoResultStr) -> OctoResultStr;
    fn lib_b_resstr_len(x: OctoResultStr) -> i64;
    fn lib_b_resstr_flip(x: OctoResultStr) -> OctoResultStr;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn text(s: OctoStr) -> String {
    let bytes = if s.len == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(s.ptr, s.len) } };
    String::from_utf8(bytes.to_vec()).unwrap()
}
fn take_owned(s: OctoStr) -> String {
    let out = text(s);
    unsafe { octo_free(s.ptr as *mut u8) };
    out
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

fn alloc_bools(values: &[bool]) -> OctoBoolList {
    let bytes: Vec<u8> = values.iter().map(|&value| u8::from(value)).collect();
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    OctoBoolList { ptr, len: bytes.len() as i64 }
}

fn take_bools(list: OctoBoolList) -> Vec<u8> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    unsafe { octo_free(list.ptr) };
    values
}

fn alloc_strs(values: &[&str]) -> OctoStrList {
    let byte_len = values.len() * std::mem::size_of::<OctoStr>();
    let ptr = unsafe { octo_alloc(byte_len as i64) } as *mut OctoStr;
    for (index, value) in values.iter().enumerate() {
        let buffer = unsafe { octo_alloc(value.len() as i64) };
        if !value.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(value.as_ptr(), buffer, value.len()) };
        }
        unsafe {
            std::ptr::write(ptr.add(index), OctoStr { ptr: buffer, len: value.len() });
        }
    }
    OctoStrList { ptr, len: values.len() as i64 }
}

fn take_strs(list: OctoStrList) -> Vec<String> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for element in elements {
            let bytes = if element.len == 0 {
                Vec::new()
            } else {
                unsafe { std::slice::from_raw_parts(element.ptr, element.len) }.to_vec()
            };
            unsafe { octo_free(element.ptr as *mut u8) };
            values.push(String::from_utf8(bytes).unwrap());
        }
    }
    unsafe { octo_free(list.ptr as *mut u8) };
    values
}

fn alloc_opt_str(value: Option<&str>) -> OctoOptionStr {
    match value {
        Some(text) => {
            let buffer = unsafe { octo_alloc(text.len() as i64) };
            if !text.is_empty() {
                unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, text.len()) };
            }
            OctoOptionStr {
                tag: 0,
                value: OctoStr { ptr: buffer, len: text.len() },
            }
        }
        None => OctoOptionStr {
            tag: 1,
            value: OctoStr { ptr: std::ptr::null(), len: 0 },
        },
    }
}

fn take_opt_str(option: OctoOptionStr) -> Option<String> {
    if option.tag != 0 {
        return None;
    }
    let bytes = if option.value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(option.value.ptr, option.value.len) }.to_vec()
    };
    unsafe { octo_free(option.value.ptr as *mut u8) };
    Some(String::from_utf8(bytes).unwrap())
}

fn opt_list(values: &[i64]) -> OctoOptionList {
    OctoOptionList { tag: 0, value: alloc_ints(values) }
}

fn no_opt_list() -> OctoOptionList {
    OctoOptionList {
        tag: 1,
        value: OctoIntList { ptr: std::ptr::null_mut(), len: 0 },
    }
}

fn take_opt_list(option: OctoOptionList) -> Option<Vec<i64>> {
    if option.tag != 0 {
        return None;
    }
    Some(take_ints(option.value))
}

fn opt_str_list(values: &[&str]) -> OctoOptionStrList {
    OctoOptionStrList { tag: 0, value: alloc_strs(values) }
}

fn no_opt_str_list() -> OctoOptionStrList {
    OctoOptionStrList {
        tag: 1,
        value: OctoStrList { ptr: std::ptr::null_mut(), len: 0 },
    }
}

fn alloc_nested_ints(rows: &[&[i64]]) -> OctoIntListList {
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<OctoIntList>()) as i64) }
        as *mut OctoIntList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { std::ptr::write(ptr.add(index), alloc_ints(row)) };
    }
    OctoIntListList { ptr, len: rows.len() as i64 }
}

fn take_nested_ints(list: OctoIntListList) -> Vec<Vec<i64>> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            values.push(take_ints(element));
        }
    }
    unsafe { octo_free(list.ptr as *mut u8) };
    values
}

fn alloc_nested_strs(rows: &[&[&str]]) -> OctoStrListList {
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<OctoStrList>()) as i64) }
        as *mut OctoStrList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { std::ptr::write(ptr.add(index), alloc_strs(row)) };
    }
    OctoStrListList { ptr, len: rows.len() as i64 }
}

fn take_nested_strs(list: OctoStrListList) -> Vec<Vec<String>> {
    let mut values = Vec::new();
    if list.len > 0 {
        let elements = unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) };
        for &element in elements {
            values.push(take_strs(element));
        }
    }
    unsafe { octo_free(list.ptr as *mut u8) };
    values
}

fn alloc_result_str(tag: i64, text: &str) -> OctoResultStr {
    let buffer = unsafe { octo_alloc(text.len() as i64) };
    if !text.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, text.len()) };
    }
    OctoResultStr {
        tag,
        value: OctoStr { ptr: buffer, len: text.len() },
    }
}

fn take_result_str(result: OctoResultStr) -> (i64, String) {
    let bytes = if result.value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(result.value.ptr, result.value.len) }.to_vec()
    };
    unsafe { octo_free(result.value.ptr as *mut u8) };
    (result.tag, String::from_utf8(bytes).unwrap())
}

fn main() {
    assert_eq!(unsafe { lib_a_add(5) }, 16);
    assert_eq!(unsafe { lib_b_double(5) }, 110);
    assert!(unsafe { lib_b_not(true) } == false);
    assert!(unsafe { lib_b_not(false) } == true);
    let name = b"octo";
    let owned = take_owned(unsafe { lib_a_greet(OctoStr { ptr: name.as_ptr(), len: name.len() }) });
    assert_eq!(owned, "hello octo");
    assert_eq!(take_owned(unsafe { lib_a_lit() }), "literal");
    assert_eq!(take_owned(unsafe { lib_b_buy() }), "b-value");
    assert_eq!(unsafe { lib_a_sum(alloc_ints(&[1, 2, 3, 4])) }, 10);
    assert_eq!(
        unsafe { lib_a_sum(OctoIntList { ptr: std::ptr::null_mut(), len: 0 }) },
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
            OctoStr { ptr: b"x".as_ptr(), len: 1 },
            OctoStr { ptr: b"y".as_ptr(), len: 1 },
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
    let opt_inc = unsafe { lib_a_opt_inc(OctoOption { tag: 0, payload: 41 }) };
    assert_eq!((opt_inc.tag, opt_inc.payload), (0, 42));
    let opt_inc_none = unsafe { lib_a_opt_inc(OctoOption { tag: 1, payload: 0 }) };
    assert_eq!(opt_inc_none.tag, 1);
    let opt_not = unsafe { lib_a_opt_not(OctoOption { tag: 0, payload: 1 }) };
    assert_eq!((opt_not.tag, opt_not.payload), (0, 0));
    let opt_not_false = unsafe { lib_a_opt_not(OctoOption { tag: 0, payload: 0 }) };
    assert_eq!((opt_not_false.tag, opt_not_false.payload), (0, 1));
    let opt_not_none = unsafe { lib_a_opt_not(OctoOption { tag: 1, payload: 0 }) };
    assert_eq!(opt_not_none.tag, 1);
    assert!(unsafe { lib_b_opt_is_some(OctoOption { tag: 0, payload: 7 }) });
    assert!(!unsafe { lib_b_opt_is_some(OctoOption { tag: 1, payload: 0 }) });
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
    let res_inc = unsafe { lib_a_res_inc(OctoResult { tag: 0, payload: 41 }) };
    assert_eq!((res_inc.tag, res_inc.payload), (0, 42));
    let res_inc_err = unsafe { lib_a_res_inc(OctoResult { tag: 1, payload: 7 }) };
    assert_eq!((res_inc_err.tag, res_inc_err.payload), (1, 7));
    let res_mixed_ok = unsafe { lib_a_res_mixed(OctoResult { tag: 0, payload: 21 }) };
    assert_eq!((res_mixed_ok.tag, res_mixed_ok.payload), (0, 42));
    let res_mixed_err = unsafe { lib_a_res_mixed(OctoResult { tag: 1, payload: 0 }) };
    assert_eq!((res_mixed_err.tag, res_mixed_err.payload), (1, 1));
    let res_mixed_err_false = unsafe { lib_a_res_mixed(OctoResult { tag: 1, payload: 1 }) };
    assert_eq!((res_mixed_err_false.tag, res_mixed_err_false.payload), (1, 0));
    let res_swap_ok = unsafe { lib_b_res_swap(OctoResult { tag: 0, payload: 5 }) };
    assert_eq!((res_swap_ok.tag, res_swap_ok.payload), (1, 15));
    let res_swap_err = unsafe { lib_b_res_swap(OctoResult { tag: 1, payload: 9 }) };
    assert_eq!((res_swap_err.tag, res_swap_err.payload), (0, 10));
    assert!(unsafe { lib_b_res_ok(OctoResult { tag: 0, payload: 1 }) });
    assert!(!unsafe { lib_b_res_ok(OctoResult { tag: 0, payload: 0 }) });
    assert!(unsafe { lib_b_res_ok(OctoResult { tag: 1, payload: 0 }) });
    assert!(!unsafe { lib_b_res_ok(OctoResult { tag: 1, payload: 1 }) });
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
    unsafe { octo_runtime_finish() };
    println!("rust-to-octo-ok");
}
