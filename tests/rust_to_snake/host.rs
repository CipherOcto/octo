#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStr { pub ptr: *const u8, pub len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeIntList { pub ptr: *mut i64, pub len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeBoolList { pub ptr: *mut u8, pub len: i64 }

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
    unsafe { snake_runtime_finish() };
    println!("rust-to-snake-ok");
}
