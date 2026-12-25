#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnakeStr { pub ptr: *const u8, pub len: usize }

unsafe extern "C" {
    fn lib_a_add(x: i64) -> i64;
    fn lib_a_greet(name: SnakeStr) -> SnakeStr;
    fn lib_a_lit() -> SnakeStr;
    fn lib_b_double(x: i64) -> i64;
    fn lib_b_not(flag: bool) -> bool;
    fn lib_b_buy() -> SnakeStr;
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
    unsafe { snake_runtime_finish() };
    println!("rust-to-snake-ok");
}
