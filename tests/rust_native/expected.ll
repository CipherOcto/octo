; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }

declare void @snake_print(ptr, i64)
declare void @snake_print_int(i64)
declare void @snake_print_bool(i8)
declare ptr @snake_str_concat(ptr, i64, ptr, i64)
declare i8 @snake_str_eq(ptr, i64, ptr, i64)
declare ptr @snake_str_clone(ptr, i64)
declare ptr @snake_alloc(i64)
declare void @snake_free(ptr)
declare void @snake_abort(ptr, i64) noreturn
declare void @snake_runtime_finish()
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)

@.trap.0 = private unnamed_addr constant [76 x i8] c"tests/rust_native/library.snake:2:14: runtime error: integer overflow in `*`", align 1
@.trap.1 = private unnamed_addr constant [76 x i8] c"tests/rust_native/library.snake:5:22: runtime error: integer overflow in `+`", align 1

define internal void @snake_drop_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 2
  br i1 %h0, label %owned0, label %done1
owned0:
  %h1 = extractvalue %T.Str %v, 0
  call void @snake_free(ptr %h1)
  br label %done1
done1:
  ret void
}
define internal %T.Str @snake_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @snake_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}

define internal i64 @snake_fn_helper(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t0 = load i64, ptr %l0
  %t1 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t0, i64 2)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 76)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_native_add(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t6 = load i64, ptr %l0
  %t7 = call i64 @snake_fn_helper(i64 %t6)
  store i64 %t7, ptr %l2
  %t8 = load i64, ptr %l2
  %t9 = load i64, ptr %l1
  %t10 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 %t9)
  %t11 = extractvalue { i64, i1 } %t10, 0
  %t12 = extractvalue { i64, i1 } %t10, 1
  br i1 %t12, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 76)
  unreachable
ok3:
  store i64 %t11, ptr %l3
  %t13 = load i64, ptr %l3
  store i64 %t13, ptr %l4
  %t14 = load i64, ptr %l4
  ret i64 %t14
}
define internal i1 @snake_fn_native_not(i1 %arg0) {
entry:
  %l0 = alloca i1
  %l1 = alloca i1
  %l2 = alloca i1
  store i1 %arg0, ptr %l0
  %t15 = load i1, ptr %l0
  %t16 = xor i1 %t15, true
  store i1 %t16, ptr %l1
  %t17 = load i1, ptr %l1
  store i1 %t17, ptr %l2
  %t18 = load i1, ptr %l2
  ret i1 %t18
}
define internal i64 @snake_fn_native_len(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca i64
  %l2 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t19 = load %T.Str, ptr %l0
  %t20 = extractvalue %T.Str %t19, 1
  store i64 %t20, ptr %l1
  %t21 = load i64, ptr %l1
  store i64 %t21, ptr %l2
  %t22 = load i1, ptr %d0
  br i1 %t22, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d0
  %t23 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t23)
  br label %drop_done5
drop_done5:
  %t24 = load i64, ptr %l2
  ret i64 %t24
}
define internal void @snake_fn_native_noop() {
entry:
  ret void
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @native_add(i64 %arg0, i64 %arg1) {
entry:
  %t25 = call i64 @snake_fn_native_add(i64 %arg0, i64 %arg1)
  ret i64 %t25
}
define zeroext i1 @native_not(i1 zeroext %arg0) {
entry:
  %t26 = call zeroext i1 @snake_fn_native_not(i1 %arg0)
  ret i1 %t26
}
define i64 @native_len(ptr %argp0, i64 %argl0) {
entry:
  %t27 = insertvalue %T.Str undef, ptr %argp0, 0
  %t28 = insertvalue %T.Str %t27, i64 %argl0, 1
  %t29 = insertvalue %T.Str %t28, i1 false, 2
  %t30 = call i64 @snake_fn_native_len(%T.Str %t29)
  ret i64 %t30
}
define void @native_noop() {
entry:
  call void @snake_fn_native_noop()
  ret void
}
