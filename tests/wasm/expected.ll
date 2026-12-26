; ModuleID = 'snake'
source_filename = "snake"

target triple = "wasm32-unknown-unknown"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.L_Bool = type { ptr, i64 }
%T.L_Int = type { ptr, i64 }
%T.L_L_Int = type { ptr, i64 }
%T.L_L_Str = type { ptr, i64 }
%T.L_Str = type { ptr, i64 }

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

@.str.0 = private unnamed_addr constant [6 x i8] c"hello ", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 6, i1 false }, align 8
@.str.1 = private unnamed_addr constant [7 x i8] c"literal", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 7, i1 false }, align 8
@.str.2 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 0, i1 false }, align 8
@.str.3 = private unnamed_addr constant [1 x i8] c"|", align 1
@.str.val.3 = private unnamed_addr constant %T.Str { ptr @.str.3, i64 1, i1 false }, align 8
@.str.4 = private unnamed_addr constant [1 x i8] c"!", align 1
@.str.val.4 = private unnamed_addr constant %T.Str { ptr @.str.4, i64 1, i1 false }, align 8
@.str.5 = private unnamed_addr constant [3 x i8] c"lit", align 1
@.str.val.5 = private unnamed_addr constant %T.Str { ptr @.str.5, i64 3, i1 false }, align 8
@.str.6 = private unnamed_addr constant [1 x i8] c"a", align 1
@.str.val.6 = private unnamed_addr constant %T.Str { ptr @.str.6, i64 1, i1 false }, align 8
@.str.7 = private unnamed_addr constant [1 x i8] c"b", align 1
@.str.val.7 = private unnamed_addr constant %T.Str { ptr @.str.7, i64 1, i1 false }, align 8
@.str.8 = private unnamed_addr constant [1 x i8] c"c", align 1
@.str.val.8 = private unnamed_addr constant %T.Str { ptr @.str.8, i64 1, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:20:14: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:25:23: runtime error: integer overflow in `+`", align 1
@.trap.4 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:15: runtime error: list index out of bounds", align 1
@.trap.5 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:19: runtime error: integer overflow in `*`", align 1
@.trap.6 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:26: runtime error: list index out of bounds", align 1
@.trap.7 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:30: runtime error: integer overflow in `*`", align 1
@.trap.8 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:35:27: runtime error: integer overflow in `+`", align 1
@.trap.9 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:22: runtime error: list index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:36: runtime error: list index out of bounds", align 1
@.trap.11 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:46:18: runtime error: list index out of bounds", align 1
@.trap.12 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:58:17: runtime error: list index out of bounds", align 1
@.trap.13 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:60:32: runtime error: list index out of bounds", align 1
@.trap.14 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:60:27: runtime error: integer overflow in `+`", align 1
@.trap.15 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:72:17: runtime error: list index out of bounds", align 1
@.trap.16 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:74:23: runtime error: list index out of bounds", align 1

@llvm.used = appending global [17 x ptr] [ptr @wasm_add, ptr @wasm_flag, ptr @wasm_greet, ptr @wasm_lit, ptr @wasm_eq, ptr @wasm_overflow, ptr @wasm_sum, ptr @wasm_twice, ptr @wasm_count_true, ptr @wasm_invert, ptr @wasm_join_strs, ptr @wasm_echo_strs, ptr @wasm_make_strs, ptr @wasm_nested_sum, ptr @wasm_nested_make, ptr @wasm_nested_str_make, ptr @wasm_nested_str_join], section "llvm.metadata"

define internal void @snake_drop_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Bool @snake_clone_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  %h1 = extractvalue %T.L_Bool %v, 1
  %h2 = getelementptr i1, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr i1, ptr %h0, i64 %h6
  %h9 = load i1, ptr %h8
  %h10 = getelementptr i1, ptr %h4, i64 %h6
  store i1 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Bool undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Bool %h12, i64 %h1, 1
  ret %T.L_Bool %h13
}
define internal void @snake_drop_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Int @snake_clone_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  %h1 = extractvalue %T.L_Int %v, 1
  %h2 = getelementptr i64, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr i64, ptr %h0, i64 %h6
  %h9 = load i64, ptr %h8
  %h10 = getelementptr i64, ptr %h4, i64 %h6
  store i64 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Int undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Int %h12, i64 %h1, 1
  ret %T.L_Int %h13
}
define internal void @snake_drop_L_L_Int(%T.L_L_Int %v) {
entry:
  %h0 = extractvalue %T.L_L_Int %v, 0
  %h1 = extractvalue %T.L_L_Int %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.L_Int, ptr %h0, i64 %h3
  %h6 = load %T.L_Int, ptr %h5
  call void @snake_drop_L_Int(%T.L_Int %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_L_Int @snake_clone_L_L_Int(%T.L_L_Int %v) {
entry:
  %h0 = extractvalue %T.L_L_Int %v, 0
  %h1 = extractvalue %T.L_L_Int %v, 1
  %h2 = getelementptr %T.L_Int, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr %T.L_Int, ptr %h0, i64 %h6
  %h9 = load %T.L_Int, ptr %h8
  %h10 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %h9)
  %h11 = getelementptr %T.L_Int, ptr %h4, i64 %h6
  store %T.L_Int %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_L_Int undef, ptr %h4, 0
  %h14 = insertvalue %T.L_L_Int %h13, i64 %h1, 1
  ret %T.L_L_Int %h14
}
define internal void @snake_drop_L_L_Str(%T.L_L_Str %v) {
entry:
  %h0 = extractvalue %T.L_L_Str %v, 0
  %h1 = extractvalue %T.L_L_Str %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.L_Str, ptr %h0, i64 %h3
  %h6 = load %T.L_Str, ptr %h5
  call void @snake_drop_L_Str(%T.L_Str %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_L_Str @snake_clone_L_L_Str(%T.L_L_Str %v) {
entry:
  %h0 = extractvalue %T.L_L_Str %v, 0
  %h1 = extractvalue %T.L_L_Str %v, 1
  %h2 = getelementptr %T.L_Str, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr %T.L_Str, ptr %h0, i64 %h6
  %h9 = load %T.L_Str, ptr %h8
  %h10 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %h9)
  %h11 = getelementptr %T.L_Str, ptr %h4, i64 %h6
  store %T.L_Str %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_L_Str undef, ptr %h4, 0
  %h14 = insertvalue %T.L_L_Str %h13, i64 %h1, 1
  ret %T.L_L_Str %h14
}
define internal void @snake_drop_L_Str(%T.L_Str %v) {
entry:
  %h0 = extractvalue %T.L_Str %v, 0
  %h1 = extractvalue %T.L_Str %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.Str, ptr %h0, i64 %h3
  %h6 = load %T.Str, ptr %h5
  call void @snake_drop_Str(%T.Str %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Str @snake_clone_L_Str(%T.L_Str %v) {
entry:
  %h0 = extractvalue %T.L_Str %v, 0
  %h1 = extractvalue %T.L_Str %v, 1
  %h2 = getelementptr %T.Str, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr %T.Str, ptr %h0, i64 %h6
  %h9 = load %T.Str, ptr %h8
  %h10 = call %T.Str @snake_clone_Str(%T.Str %h9)
  %h11 = getelementptr %T.Str, ptr %h4, i64 %h6
  store %T.Str %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_Str undef, ptr %h4, 0
  %h14 = insertvalue %T.L_Str %h13, i64 %h1, 1
  ret %T.L_Str %h14
}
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
  %t1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t0, i64 1)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 69)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1) {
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
  call void @snake_abort(ptr @.trap.1, i64 69)
  unreachable
ok3:
  store i64 %t11, ptr %l3
  %t13 = load i64, ptr %l3
  store i64 %t13, ptr %l4
  %t14 = load i64, ptr %l4
  ret i64 %t14
}
define internal i1 @snake_fn_wasm_flag(i1 %arg0) {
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
define internal %T.Str @snake_fn_wasm_greet(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t19 = load %T.Str, ptr @.str.val.0
  %t20 = load %T.Str, ptr %l0
  %t21 = extractvalue %T.Str %t19, 0
  %t22 = extractvalue %T.Str %t19, 1
  %t23 = extractvalue %T.Str %t20, 0
  %t24 = extractvalue %T.Str %t20, 1
  %t25 = add i64 %t22, %t24
  %t26 = call ptr @snake_str_concat(ptr %t21, i64 %t22, ptr %t23, i64 %t24)
  %t27 = insertvalue %T.Str undef, ptr %t26, 0
  %t28 = insertvalue %T.Str %t27, i64 %t25, 1
  %t29 = insertvalue %T.Str %t28, i1 true, 2
  %t30 = load i1, ptr %d1
  br i1 %t30, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t31 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t31)
  br label %drop_done5
drop_done5:
  store %T.Str %t29, ptr %l1
  store i1 true, ptr %d1
  %t32 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t33 = load i1, ptr %d2
  br i1 %t33, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t34 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t34)
  br label %drop_done7
drop_done7:
  store %T.Str %t32, ptr %l2
  store i1 true, ptr %d2
  %t35 = load i1, ptr %d1
  br i1 %t35, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t36 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t36)
  br label %drop_done9
drop_done9:
  %t37 = load i1, ptr %d0
  br i1 %t37, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t38 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t38)
  br label %drop_done11
drop_done11:
  %t39 = load %T.Str, ptr %l2
  ret %T.Str %t39
}
define internal %T.Str @snake_fn_wasm_lit() {
entry:
  %l0 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %t40 = load %T.Str, ptr @.str.val.1
  %t41 = load i1, ptr %d0
  br i1 %t41, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t42 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t42)
  br label %drop_done13
drop_done13:
  store %T.Str %t40, ptr %l0
  store i1 true, ptr %d0
  %t43 = load %T.Str, ptr %l0
  ret %T.Str %t43
}
define internal i1 @snake_fn_wasm_eq(%T.Str %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca i1
  %l3 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t44 = load %T.Str, ptr %l0
  %t45 = load %T.Str, ptr %l1
  %t46 = extractvalue %T.Str %t44, 0
  %t47 = extractvalue %T.Str %t44, 1
  %t48 = extractvalue %T.Str %t45, 0
  %t49 = extractvalue %T.Str %t45, 1
  %t50 = call i8 @snake_str_eq(ptr %t46, i64 %t47, ptr %t48, i64 %t49)
  %t51 = icmp ne i8 %t50, 0
  store i1 %t51, ptr %l2
  %t52 = load i1, ptr %l2
  store i1 %t52, ptr %l3
  %t53 = load i1, ptr %d1
  br i1 %t53, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d1
  %t54 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t54)
  br label %drop_done15
drop_done15:
  %t55 = load i1, ptr %d0
  br i1 %t55, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t56 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t56)
  br label %drop_done17
drop_done17:
  %t57 = load i1, ptr %l3
  ret i1 %t57
}
define internal i64 @snake_fn_wasm_overflow(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t58 = load i64, ptr %l0
  %t59 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t58, i64 1)
  %t60 = extractvalue { i64, i1 } %t59, 0
  %t61 = extractvalue { i64, i1 } %t59, 1
  br i1 %t61, label %trap18, label %ok19
trap18:
  call void @snake_abort(ptr @.trap.2, i64 70)
  unreachable
ok19:
  store i64 %t60, ptr %l1
  %t62 = load i64, ptr %l1
  store i64 %t62, ptr %l2
  %t63 = load i64, ptr %l2
  ret i64 %t63
}
define internal i64 @snake_fn_wasm_sum(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t64 = load %T.L_Int, ptr %l0
  %t65 = extractvalue %T.L_Int %t64, 0
  %t66 = extractvalue %T.L_Int %t64, 1
  store i64 0, ptr %fl0
  br label %forl_cond20
forl_cond20:
  %t67 = load i64, ptr %fl0
  %t68 = icmp slt i64 %t67, %t66
  br i1 %t68, label %forl_body21, label %forl_end23
forl_body21:
  %t69 = getelementptr i64, ptr %t65, i64 %t67
  %t70 = load i64, ptr %t69
  store i64 %t70, ptr %l2
  %t71 = load i64, ptr %l1
  %t72 = load i64, ptr %l2
  %t73 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t71, i64 %t72)
  %t74 = extractvalue { i64, i1 } %t73, 0
  %t75 = extractvalue { i64, i1 } %t73, 1
  br i1 %t75, label %trap24, label %ok25
trap24:
  call void @snake_abort(ptr @.trap.3, i64 70)
  unreachable
ok25:
  store i64 %t74, ptr %l3
  %t76 = load i64, ptr %l3
  store i64 %t76, ptr %l1
  br label %forl_step22
forl_step22:
  %t77 = load i64, ptr %fl0
  %t78 = add i64 %t77, 1
  store i64 %t78, ptr %fl0
  br label %forl_cond20
forl_end23:
  %t79 = load i64, ptr %l1
  store i64 %t79, ptr %l4
  %t80 = load i1, ptr %d0
  br i1 %t80, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d0
  %t81 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t81)
  br label %drop_done27
drop_done27:
  %t82 = load i64, ptr %l4
  ret i64 %t82
}
define internal %T.L_Int @snake_fn_wasm_twice(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca %T.L_Int
  %l6 = alloca %T.L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t83 = load %T.L_Int, ptr %l0
  %t84 = extractvalue %T.L_Int %t83, 0
  %t85 = extractvalue %T.L_Int %t83, 1
  %t86 = icmp ult i64 0, %t85
  br i1 %t86, label %bounds_ok29, label %bounds_trap28
bounds_trap28:
  call void @snake_abort(ptr @.trap.4, i64 71)
  unreachable
bounds_ok29:
  %t87 = getelementptr i64, ptr %t84, i64 0
  %t88 = load i64, ptr %t87
  store i64 %t88, ptr %l1
  %t89 = load i64, ptr %l1
  %t90 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t89, i64 2)
  %t91 = extractvalue { i64, i1 } %t90, 0
  %t92 = extractvalue { i64, i1 } %t90, 1
  br i1 %t92, label %trap30, label %ok31
trap30:
  call void @snake_abort(ptr @.trap.5, i64 70)
  unreachable
ok31:
  store i64 %t91, ptr %l2
  %t93 = load %T.L_Int, ptr %l0
  %t94 = extractvalue %T.L_Int %t93, 0
  %t95 = extractvalue %T.L_Int %t93, 1
  %t96 = icmp ult i64 1, %t95
  br i1 %t96, label %bounds_ok33, label %bounds_trap32
bounds_trap32:
  call void @snake_abort(ptr @.trap.6, i64 71)
  unreachable
bounds_ok33:
  %t97 = getelementptr i64, ptr %t94, i64 1
  %t98 = load i64, ptr %t97
  store i64 %t98, ptr %l3
  %t99 = load i64, ptr %l3
  %t100 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t99, i64 2)
  %t101 = extractvalue { i64, i1 } %t100, 0
  %t102 = extractvalue { i64, i1 } %t100, 1
  br i1 %t102, label %trap34, label %ok35
trap34:
  call void @snake_abort(ptr @.trap.7, i64 70)
  unreachable
ok35:
  store i64 %t101, ptr %l4
  %t103 = getelementptr i64, ptr null, i64 2
  %t104 = ptrtoint ptr %t103 to i64
  %t105 = call ptr @snake_alloc(i64 %t104)
  %t106 = load i64, ptr %l2
  %t107 = getelementptr i64, ptr %t105, i64 0
  store i64 %t106, ptr %t107
  %t108 = load i64, ptr %l4
  %t109 = getelementptr i64, ptr %t105, i64 1
  store i64 %t108, ptr %t109
  %t110 = insertvalue %T.L_Int undef, ptr %t105, 0
  %t111 = insertvalue %T.L_Int %t110, i64 2, 1
  %t112 = load i1, ptr %d5
  br i1 %t112, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d5
  %t113 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t113)
  br label %drop_done37
drop_done37:
  store %T.L_Int %t111, ptr %l5
  store i1 true, ptr %d5
  %t114 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t115 = load i1, ptr %d6
  br i1 %t115, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d6
  %t116 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t116)
  br label %drop_done39
drop_done39:
  store %T.L_Int %t114, ptr %l6
  store i1 true, ptr %d6
  %t117 = load i1, ptr %d5
  br i1 %t117, label %drop40, label %drop_done41
drop40:
  store i1 false, ptr %d5
  %t118 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t118)
  br label %drop_done41
drop_done41:
  %t119 = load i1, ptr %d0
  br i1 %t119, label %drop42, label %drop_done43
drop42:
  store i1 false, ptr %d0
  %t120 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t120)
  br label %drop_done43
drop_done43:
  %t121 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t121
}
define internal i64 @snake_fn_wasm_count_true(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i64
  %l5 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t122 = load %T.L_Bool, ptr %l0
  %t123 = extractvalue %T.L_Bool %t122, 0
  %t124 = extractvalue %T.L_Bool %t122, 1
  store i64 0, ptr %fl0
  br label %forl_cond44
forl_cond44:
  %t125 = load i64, ptr %fl0
  %t126 = icmp slt i64 %t125, %t124
  br i1 %t126, label %forl_body45, label %forl_end47
forl_body45:
  %t127 = getelementptr i1, ptr %t123, i64 %t125
  %t128 = load i1, ptr %t127
  store i1 %t128, ptr %l2
  %t129 = load i1, ptr %l2
  store i1 %t129, ptr %l3
  %t130 = load i1, ptr %l3
  br i1 %t130, label %if_then48, label %if_else49
if_then48:
  %t131 = load i64, ptr %l1
  %t132 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t131, i64 1)
  %t133 = extractvalue { i64, i1 } %t132, 0
  %t134 = extractvalue { i64, i1 } %t132, 1
  br i1 %t134, label %trap51, label %ok52
trap51:
  call void @snake_abort(ptr @.trap.8, i64 70)
  unreachable
ok52:
  store i64 %t133, ptr %l4
  %t135 = load i64, ptr %l4
  store i64 %t135, ptr %l1
  br label %if_end50
if_else49:
  br label %if_end50
if_end50:
  br label %forl_step46
forl_step46:
  %t136 = load i64, ptr %fl0
  %t137 = add i64 %t136, 1
  store i64 %t137, ptr %fl0
  br label %forl_cond44
forl_end47:
  %t138 = load i64, ptr %l1
  store i64 %t138, ptr %l5
  %t139 = load i1, ptr %d0
  br i1 %t139, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d0
  %t140 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t140)
  br label %drop_done54
drop_done54:
  %t141 = load i64, ptr %l5
  ret i64 %t141
}
define internal %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  %l5 = alloca %T.L_Bool
  %l6 = alloca %T.L_Bool
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  %t142 = load %T.L_Bool, ptr %l0
  %t143 = extractvalue %T.L_Bool %t142, 0
  %t144 = extractvalue %T.L_Bool %t142, 1
  %t145 = icmp ult i64 0, %t144
  br i1 %t145, label %bounds_ok56, label %bounds_trap55
bounds_trap55:
  call void @snake_abort(ptr @.trap.9, i64 71)
  unreachable
bounds_ok56:
  %t146 = getelementptr i1, ptr %t143, i64 0
  %t147 = load i1, ptr %t146
  store i1 %t147, ptr %l1
  %t148 = load i1, ptr %l1
  %t149 = xor i1 %t148, true
  store i1 %t149, ptr %l2
  %t150 = load %T.L_Bool, ptr %l0
  %t151 = extractvalue %T.L_Bool %t150, 0
  %t152 = extractvalue %T.L_Bool %t150, 1
  %t153 = icmp ult i64 1, %t152
  br i1 %t153, label %bounds_ok58, label %bounds_trap57
bounds_trap57:
  call void @snake_abort(ptr @.trap.10, i64 71)
  unreachable
bounds_ok58:
  %t154 = getelementptr i1, ptr %t151, i64 1
  %t155 = load i1, ptr %t154
  store i1 %t155, ptr %l3
  %t156 = load i1, ptr %l3
  %t157 = xor i1 %t156, true
  store i1 %t157, ptr %l4
  %t158 = getelementptr i1, ptr null, i64 2
  %t159 = ptrtoint ptr %t158 to i64
  %t160 = call ptr @snake_alloc(i64 %t159)
  %t161 = load i1, ptr %l2
  %t162 = getelementptr i1, ptr %t160, i64 0
  store i1 %t161, ptr %t162
  %t163 = load i1, ptr %l4
  %t164 = getelementptr i1, ptr %t160, i64 1
  store i1 %t163, ptr %t164
  %t165 = insertvalue %T.L_Bool undef, ptr %t160, 0
  %t166 = insertvalue %T.L_Bool %t165, i64 2, 1
  %t167 = load i1, ptr %d5
  br i1 %t167, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d5
  %t168 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t168)
  br label %drop_done60
drop_done60:
  store %T.L_Bool %t166, ptr %l5
  store i1 true, ptr %d5
  %t169 = load %T.L_Bool, ptr %l5
  store i1 false, ptr %d5
  %t170 = load i1, ptr %d6
  br i1 %t170, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d6
  %t171 = load %T.L_Bool, ptr %l6
  call void @snake_drop_L_Bool(%T.L_Bool %t171)
  br label %drop_done62
drop_done62:
  store %T.L_Bool %t169, ptr %l6
  store i1 true, ptr %d6
  %t172 = load i1, ptr %d5
  br i1 %t172, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d5
  %t173 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t173)
  br label %drop_done64
drop_done64:
  %t174 = load i1, ptr %d0
  br i1 %t174, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d0
  %t175 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t175)
  br label %drop_done66
drop_done66:
  %t176 = load %T.L_Bool, ptr %l6
  ret %T.L_Bool %t176
}
define internal %T.Str @snake_fn_wasm_join_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i1
  %l7 = alloca i1
  %l8 = alloca %T.Str
  %l9 = alloca %T.Str
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d8 = alloca i1
  store i1 false, ptr %d8
  %d9 = alloca i1
  store i1 false, ptr %d9
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t177 = load %T.Str, ptr @.str.val.2
  %t178 = load i1, ptr %d1
  br i1 %t178, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d1
  %t179 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t179)
  br label %drop_done68
drop_done68:
  store %T.Str %t177, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l3
  %t180 = load %T.L_Str, ptr %l0
  %t181 = extractvalue %T.L_Str %t180, 1
  store i64 %t181, ptr %l4
  %t182 = load i64, ptr %l4
  store i64 %t182, ptr %l5
  %t183 = load i64, ptr %l3
  %t184 = load i64, ptr %l5
  store i64 %t183, ptr %l2
  store i64 %t183, ptr %fl0
  br label %for_cond69
for_cond69:
  %t185 = load i64, ptr %fl0
  %t186 = icmp slt i64 %t185, %t184
  br i1 %t186, label %for_body70, label %for_end72
for_body70:
  store i64 %t185, ptr %l2
  %t187 = load i64, ptr %l2
  %t188 = icmp sgt i64 %t187, 0
  store i1 %t188, ptr %l6
  %t189 = load i1, ptr %l6
  store i1 %t189, ptr %l7
  %t190 = load i1, ptr %l7
  br i1 %t190, label %if_then73, label %if_else74
if_then73:
  %t191 = load %T.Str, ptr @.str.val.3
  %t192 = load %T.Str, ptr %l1
  %t193 = extractvalue %T.Str %t192, 0
  %t194 = extractvalue %T.Str %t192, 1
  %t195 = extractvalue %T.Str %t191, 0
  %t196 = extractvalue %T.Str %t191, 1
  %t197 = add i64 %t194, %t196
  %t198 = call ptr @snake_str_concat(ptr %t193, i64 %t194, ptr %t195, i64 %t196)
  %t199 = insertvalue %T.Str undef, ptr %t198, 0
  %t200 = insertvalue %T.Str %t199, i64 %t197, 1
  %t201 = insertvalue %T.Str %t200, i1 true, 2
  call void @snake_drop_Str(%T.Str %t192)
  store %T.Str %t201, ptr %l1
  br label %if_end75
if_else74:
  br label %if_end75
if_end75:
  %t202 = load %T.L_Str, ptr %l0
  %t203 = extractvalue %T.L_Str %t202, 0
  %t204 = extractvalue %T.L_Str %t202, 1
  %t205 = load i64, ptr %l2
  %t206 = icmp ult i64 %t205, %t204
  br i1 %t206, label %bounds_ok77, label %bounds_trap76
bounds_trap76:
  call void @snake_abort(ptr @.trap.11, i64 71)
  unreachable
bounds_ok77:
  %t207 = getelementptr %T.Str, ptr %t203, i64 %t205
  %t208 = load %T.Str, ptr %t207
  %t209 = call %T.Str @snake_clone_Str(%T.Str %t208)
  %t210 = load i1, ptr %d8
  br i1 %t210, label %drop78, label %drop_done79
drop78:
  store i1 false, ptr %d8
  %t211 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t211)
  br label %drop_done79
drop_done79:
  store %T.Str %t209, ptr %l8
  store i1 true, ptr %d8
  %t212 = load %T.Str, ptr %l8
  %t213 = load %T.Str, ptr %l1
  %t214 = extractvalue %T.Str %t213, 0
  %t215 = extractvalue %T.Str %t213, 1
  %t216 = extractvalue %T.Str %t212, 0
  %t217 = extractvalue %T.Str %t212, 1
  %t218 = add i64 %t215, %t217
  %t219 = call ptr @snake_str_concat(ptr %t214, i64 %t215, ptr %t216, i64 %t217)
  %t220 = insertvalue %T.Str undef, ptr %t219, 0
  %t221 = insertvalue %T.Str %t220, i64 %t218, 1
  %t222 = insertvalue %T.Str %t221, i1 true, 2
  call void @snake_drop_Str(%T.Str %t213)
  store %T.Str %t222, ptr %l1
  %t223 = load i1, ptr %d8
  br i1 %t223, label %drop80, label %drop_done81
drop80:
  store i1 false, ptr %d8
  %t224 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t224)
  br label %drop_done81
drop_done81:
  br label %for_step71
for_step71:
  %t225 = load i64, ptr %fl0
  %t226 = add i64 %t225, 1
  store i64 %t226, ptr %fl0
  br label %for_cond69
for_end72:
  %t227 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t228 = load i1, ptr %d9
  br i1 %t228, label %drop82, label %drop_done83
drop82:
  store i1 false, ptr %d9
  %t229 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t229)
  br label %drop_done83
drop_done83:
  store %T.Str %t227, ptr %l9
  store i1 true, ptr %d9
  %t230 = load i1, ptr %d1
  br i1 %t230, label %drop84, label %drop_done85
drop84:
  store i1 false, ptr %d1
  %t231 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t231)
  br label %drop_done85
drop_done85:
  %t232 = load i1, ptr %d0
  br i1 %t232, label %drop86, label %drop_done87
drop86:
  store i1 false, ptr %d0
  %t233 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t233)
  br label %drop_done87
drop_done87:
  %t234 = load %T.Str, ptr %l9
  ret %T.Str %t234
}
define internal %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t235 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t236 = load i1, ptr %d1
  br i1 %t236, label %drop88, label %drop_done89
drop88:
  store i1 false, ptr %d1
  %t237 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t237)
  br label %drop_done89
drop_done89:
  store %T.L_Str %t235, ptr %l1
  store i1 true, ptr %d1
  %t238 = load i1, ptr %d0
  br i1 %t238, label %drop90, label %drop_done91
drop90:
  store i1 false, ptr %d0
  %t239 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t239)
  br label %drop_done91
drop_done91:
  %t240 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t240
}
define internal %T.L_Str @snake_fn_wasm_make_strs(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.L_Str
  %l3 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t241 = load %T.Str, ptr %l0
  %t242 = load %T.Str, ptr @.str.val.4
  %t243 = extractvalue %T.Str %t241, 0
  %t244 = extractvalue %T.Str %t241, 1
  %t245 = extractvalue %T.Str %t242, 0
  %t246 = extractvalue %T.Str %t242, 1
  %t247 = add i64 %t244, %t246
  %t248 = call ptr @snake_str_concat(ptr %t243, i64 %t244, ptr %t245, i64 %t246)
  %t249 = insertvalue %T.Str undef, ptr %t248, 0
  %t250 = insertvalue %T.Str %t249, i64 %t247, 1
  %t251 = insertvalue %T.Str %t250, i1 true, 2
  %t252 = load i1, ptr %d1
  br i1 %t252, label %drop92, label %drop_done93
drop92:
  store i1 false, ptr %d1
  %t253 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t253)
  br label %drop_done93
drop_done93:
  store %T.Str %t251, ptr %l1
  store i1 true, ptr %d1
  %t254 = getelementptr %T.Str, ptr null, i64 2
  %t255 = ptrtoint ptr %t254 to i64
  %t256 = call ptr @snake_alloc(i64 %t255)
  %t257 = load %T.Str, ptr @.str.val.5
  %t258 = getelementptr %T.Str, ptr %t256, i64 0
  store %T.Str %t257, ptr %t258
  %t259 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t260 = getelementptr %T.Str, ptr %t256, i64 1
  store %T.Str %t259, ptr %t260
  %t261 = insertvalue %T.L_Str undef, ptr %t256, 0
  %t262 = insertvalue %T.L_Str %t261, i64 2, 1
  %t263 = load i1, ptr %d2
  br i1 %t263, label %drop94, label %drop_done95
drop94:
  store i1 false, ptr %d2
  %t264 = load %T.L_Str, ptr %l2
  call void @snake_drop_L_Str(%T.L_Str %t264)
  br label %drop_done95
drop_done95:
  store %T.L_Str %t262, ptr %l2
  store i1 true, ptr %d2
  %t265 = load %T.L_Str, ptr %l2
  store i1 false, ptr %d2
  %t266 = load i1, ptr %d3
  br i1 %t266, label %drop96, label %drop_done97
drop96:
  store i1 false, ptr %d3
  %t267 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t267)
  br label %drop_done97
drop_done97:
  store %T.L_Str %t265, ptr %l3
  store i1 true, ptr %d3
  %t268 = load i1, ptr %d2
  br i1 %t268, label %drop98, label %drop_done99
drop98:
  store i1 false, ptr %d2
  %t269 = load %T.L_Str, ptr %l2
  call void @snake_drop_L_Str(%T.L_Str %t269)
  br label %drop_done99
drop_done99:
  %t270 = load i1, ptr %d1
  br i1 %t270, label %drop100, label %drop_done101
drop100:
  store i1 false, ptr %d1
  %t271 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t271)
  br label %drop_done101
drop_done101:
  %t272 = load i1, ptr %d0
  br i1 %t272, label %drop102, label %drop_done103
drop102:
  store i1 false, ptr %d0
  %t273 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t273)
  br label %drop_done103
drop_done103:
  %t274 = load %T.L_Str, ptr %l3
  ret %T.L_Str %t274
}
define internal i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %arg0) {
entry:
  %l0 = alloca %T.L_L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca %T.L_Int
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca %T.L_Int
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca i64
  %l13 = alloca i64
  %l14 = alloca i64
  %fl1 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d8 = alloca i1
  store i1 false, ptr %d8
  store %T.L_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  store i64 0, ptr %l5
  %t275 = load %T.L_L_Int, ptr %l0
  %t276 = extractvalue %T.L_L_Int %t275, 1
  store i64 %t276, ptr %l6
  %t277 = load i64, ptr %l6
  store i64 %t277, ptr %l7
  %t278 = load i64, ptr %l5
  %t279 = load i64, ptr %l7
  store i64 %t278, ptr %l2
  store i64 %t278, ptr %fl1
  br label %for_cond104
for_cond104:
  %t280 = load i64, ptr %fl1
  %t281 = icmp slt i64 %t280, %t279
  br i1 %t281, label %for_body105, label %for_end107
for_body105:
  store i64 %t280, ptr %l2
  %t282 = load %T.L_L_Int, ptr %l0
  %t283 = extractvalue %T.L_L_Int %t282, 0
  %t284 = extractvalue %T.L_L_Int %t282, 1
  %t285 = load i64, ptr %l2
  %t286 = icmp ult i64 %t285, %t284
  br i1 %t286, label %bounds_ok109, label %bounds_trap108
bounds_trap108:
  call void @snake_abort(ptr @.trap.12, i64 71)
  unreachable
bounds_ok109:
  %t287 = getelementptr %T.L_Int, ptr %t283, i64 %t285
  %t288 = load %T.L_Int, ptr %t287
  %t289 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %t288)
  %t290 = load i1, ptr %d8
  br i1 %t290, label %drop110, label %drop_done111
drop110:
  store i1 false, ptr %d8
  %t291 = load %T.L_Int, ptr %l8
  call void @snake_drop_L_Int(%T.L_Int %t291)
  br label %drop_done111
drop_done111:
  store %T.L_Int %t289, ptr %l8
  store i1 true, ptr %d8
  %t292 = load %T.L_Int, ptr %l8
  store i1 false, ptr %d8
  %t293 = load i1, ptr %d3
  br i1 %t293, label %drop112, label %drop_done113
drop112:
  store i1 false, ptr %d3
  %t294 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t294)
  br label %drop_done113
drop_done113:
  store %T.L_Int %t292, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t295 = load %T.L_Int, ptr %l3
  %t296 = extractvalue %T.L_Int %t295, 1
  store i64 %t296, ptr %l10
  %t297 = load i64, ptr %l10
  store i64 %t297, ptr %l11
  %t298 = load i64, ptr %l9
  %t299 = load i64, ptr %l11
  store i64 %t298, ptr %l4
  store i64 %t298, ptr %fl0
  br label %for_cond114
for_cond114:
  %t300 = load i64, ptr %fl0
  %t301 = icmp slt i64 %t300, %t299
  br i1 %t301, label %for_body115, label %for_end117
for_body115:
  store i64 %t300, ptr %l4
  %t302 = load %T.L_Int, ptr %l3
  %t303 = extractvalue %T.L_Int %t302, 0
  %t304 = extractvalue %T.L_Int %t302, 1
  %t305 = load i64, ptr %l4
  %t306 = icmp ult i64 %t305, %t304
  br i1 %t306, label %bounds_ok119, label %bounds_trap118
bounds_trap118:
  call void @snake_abort(ptr @.trap.13, i64 71)
  unreachable
bounds_ok119:
  %t307 = getelementptr i64, ptr %t303, i64 %t305
  %t308 = load i64, ptr %t307
  store i64 %t308, ptr %l12
  %t309 = load i64, ptr %l1
  %t310 = load i64, ptr %l12
  %t311 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t309, i64 %t310)
  %t312 = extractvalue { i64, i1 } %t311, 0
  %t313 = extractvalue { i64, i1 } %t311, 1
  br i1 %t313, label %trap120, label %ok121
trap120:
  call void @snake_abort(ptr @.trap.14, i64 70)
  unreachable
ok121:
  store i64 %t312, ptr %l13
  %t314 = load i64, ptr %l13
  store i64 %t314, ptr %l1
  br label %for_step116
for_step116:
  %t315 = load i64, ptr %fl0
  %t316 = add i64 %t315, 1
  store i64 %t316, ptr %fl0
  br label %for_cond114
for_end117:
  %t317 = load i1, ptr %d8
  br i1 %t317, label %drop122, label %drop_done123
drop122:
  store i1 false, ptr %d8
  %t318 = load %T.L_Int, ptr %l8
  call void @snake_drop_L_Int(%T.L_Int %t318)
  br label %drop_done123
drop_done123:
  %t319 = load i1, ptr %d3
  br i1 %t319, label %drop124, label %drop_done125
drop124:
  store i1 false, ptr %d3
  %t320 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t320)
  br label %drop_done125
drop_done125:
  br label %for_step106
for_step106:
  %t321 = load i64, ptr %fl1
  %t322 = add i64 %t321, 1
  store i64 %t322, ptr %fl1
  br label %for_cond104
for_end107:
  %t323 = load i64, ptr %l1
  store i64 %t323, ptr %l14
  %t324 = load i1, ptr %d0
  br i1 %t324, label %drop126, label %drop_done127
drop126:
  store i1 false, ptr %d0
  %t325 = load %T.L_L_Int, ptr %l0
  call void @snake_drop_L_L_Int(%T.L_L_Int %t325)
  br label %drop_done127
drop_done127:
  %t326 = load i64, ptr %l14
  ret i64 %t326
}
define internal %T.L_L_Int @snake_fn_wasm_nested_make() {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca %T.L_L_Int
  %l3 = alloca %T.L_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t327 = getelementptr i64, ptr null, i64 2
  %t328 = ptrtoint ptr %t327 to i64
  %t329 = call ptr @snake_alloc(i64 %t328)
  %t330 = getelementptr i64, ptr %t329, i64 0
  store i64 1, ptr %t330
  %t331 = getelementptr i64, ptr %t329, i64 1
  store i64 2, ptr %t331
  %t332 = insertvalue %T.L_Int undef, ptr %t329, 0
  %t333 = insertvalue %T.L_Int %t332, i64 2, 1
  %t334 = load i1, ptr %d0
  br i1 %t334, label %drop128, label %drop_done129
drop128:
  store i1 false, ptr %d0
  %t335 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t335)
  br label %drop_done129
drop_done129:
  store %T.L_Int %t333, ptr %l0
  store i1 true, ptr %d0
  %t336 = getelementptr i64, ptr null, i64 2
  %t337 = ptrtoint ptr %t336 to i64
  %t338 = call ptr @snake_alloc(i64 %t337)
  %t339 = getelementptr i64, ptr %t338, i64 0
  store i64 3, ptr %t339
  %t340 = getelementptr i64, ptr %t338, i64 1
  store i64 4, ptr %t340
  %t341 = insertvalue %T.L_Int undef, ptr %t338, 0
  %t342 = insertvalue %T.L_Int %t341, i64 2, 1
  %t343 = load i1, ptr %d1
  br i1 %t343, label %drop130, label %drop_done131
drop130:
  store i1 false, ptr %d1
  %t344 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t344)
  br label %drop_done131
drop_done131:
  store %T.L_Int %t342, ptr %l1
  store i1 true, ptr %d1
  %t345 = getelementptr %T.L_Int, ptr null, i64 2
  %t346 = ptrtoint ptr %t345 to i64
  %t347 = call ptr @snake_alloc(i64 %t346)
  %t348 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t349 = getelementptr %T.L_Int, ptr %t347, i64 0
  store %T.L_Int %t348, ptr %t349
  %t350 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t351 = getelementptr %T.L_Int, ptr %t347, i64 1
  store %T.L_Int %t350, ptr %t351
  %t352 = insertvalue %T.L_L_Int undef, ptr %t347, 0
  %t353 = insertvalue %T.L_L_Int %t352, i64 2, 1
  %t354 = load i1, ptr %d2
  br i1 %t354, label %drop132, label %drop_done133
drop132:
  store i1 false, ptr %d2
  %t355 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t355)
  br label %drop_done133
drop_done133:
  store %T.L_L_Int %t353, ptr %l2
  store i1 true, ptr %d2
  %t356 = load %T.L_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t357 = load i1, ptr %d3
  br i1 %t357, label %drop134, label %drop_done135
drop134:
  store i1 false, ptr %d3
  %t358 = load %T.L_L_Int, ptr %l3
  call void @snake_drop_L_L_Int(%T.L_L_Int %t358)
  br label %drop_done135
drop_done135:
  store %T.L_L_Int %t356, ptr %l3
  store i1 true, ptr %d3
  %t359 = load i1, ptr %d2
  br i1 %t359, label %drop136, label %drop_done137
drop136:
  store i1 false, ptr %d2
  %t360 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t360)
  br label %drop_done137
drop_done137:
  %t361 = load i1, ptr %d1
  br i1 %t361, label %drop138, label %drop_done139
drop138:
  store i1 false, ptr %d1
  %t362 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t362)
  br label %drop_done139
drop_done139:
  %t363 = load i1, ptr %d0
  br i1 %t363, label %drop140, label %drop_done141
drop140:
  store i1 false, ptr %d0
  %t364 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t364)
  br label %drop_done141
drop_done141:
  %t365 = load %T.L_L_Int, ptr %l3
  ret %T.L_L_Int %t365
}
define internal %T.L_L_Str @snake_fn_wasm_nested_str_make() {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %l2 = alloca %T.L_L_Str
  %l3 = alloca %T.L_L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t366 = getelementptr %T.Str, ptr null, i64 2
  %t367 = ptrtoint ptr %t366 to i64
  %t368 = call ptr @snake_alloc(i64 %t367)
  %t369 = load %T.Str, ptr @.str.val.6
  %t370 = getelementptr %T.Str, ptr %t368, i64 0
  store %T.Str %t369, ptr %t370
  %t371 = load %T.Str, ptr @.str.val.7
  %t372 = getelementptr %T.Str, ptr %t368, i64 1
  store %T.Str %t371, ptr %t372
  %t373 = insertvalue %T.L_Str undef, ptr %t368, 0
  %t374 = insertvalue %T.L_Str %t373, i64 2, 1
  %t375 = load i1, ptr %d0
  br i1 %t375, label %drop142, label %drop_done143
drop142:
  store i1 false, ptr %d0
  %t376 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t376)
  br label %drop_done143
drop_done143:
  store %T.L_Str %t374, ptr %l0
  store i1 true, ptr %d0
  %t377 = getelementptr %T.Str, ptr null, i64 1
  %t378 = ptrtoint ptr %t377 to i64
  %t379 = call ptr @snake_alloc(i64 %t378)
  %t380 = load %T.Str, ptr @.str.val.8
  %t381 = getelementptr %T.Str, ptr %t379, i64 0
  store %T.Str %t380, ptr %t381
  %t382 = insertvalue %T.L_Str undef, ptr %t379, 0
  %t383 = insertvalue %T.L_Str %t382, i64 1, 1
  %t384 = load i1, ptr %d1
  br i1 %t384, label %drop144, label %drop_done145
drop144:
  store i1 false, ptr %d1
  %t385 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t385)
  br label %drop_done145
drop_done145:
  store %T.L_Str %t383, ptr %l1
  store i1 true, ptr %d1
  %t386 = getelementptr %T.L_Str, ptr null, i64 2
  %t387 = ptrtoint ptr %t386 to i64
  %t388 = call ptr @snake_alloc(i64 %t387)
  %t389 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t390 = getelementptr %T.L_Str, ptr %t388, i64 0
  store %T.L_Str %t389, ptr %t390
  %t391 = load %T.L_Str, ptr %l1
  store i1 false, ptr %d1
  %t392 = getelementptr %T.L_Str, ptr %t388, i64 1
  store %T.L_Str %t391, ptr %t392
  %t393 = insertvalue %T.L_L_Str undef, ptr %t388, 0
  %t394 = insertvalue %T.L_L_Str %t393, i64 2, 1
  %t395 = load i1, ptr %d2
  br i1 %t395, label %drop146, label %drop_done147
drop146:
  store i1 false, ptr %d2
  %t396 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t396)
  br label %drop_done147
drop_done147:
  store %T.L_L_Str %t394, ptr %l2
  store i1 true, ptr %d2
  %t397 = load %T.L_L_Str, ptr %l2
  store i1 false, ptr %d2
  %t398 = load i1, ptr %d3
  br i1 %t398, label %drop148, label %drop_done149
drop148:
  store i1 false, ptr %d3
  %t399 = load %T.L_L_Str, ptr %l3
  call void @snake_drop_L_L_Str(%T.L_L_Str %t399)
  br label %drop_done149
drop_done149:
  store %T.L_L_Str %t397, ptr %l3
  store i1 true, ptr %d3
  %t400 = load i1, ptr %d2
  br i1 %t400, label %drop150, label %drop_done151
drop150:
  store i1 false, ptr %d2
  %t401 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t401)
  br label %drop_done151
drop_done151:
  %t402 = load i1, ptr %d1
  br i1 %t402, label %drop152, label %drop_done153
drop152:
  store i1 false, ptr %d1
  %t403 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t403)
  br label %drop_done153
drop_done153:
  %t404 = load i1, ptr %d0
  br i1 %t404, label %drop154, label %drop_done155
drop154:
  store i1 false, ptr %d0
  %t405 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t405)
  br label %drop_done155
drop_done155:
  %t406 = load %T.L_L_Str, ptr %l3
  ret %T.L_L_Str %t406
}
define internal %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %arg0) {
entry:
  %l0 = alloca %T.L_L_Str
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca %T.L_Str
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca %T.L_Str
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca %T.Str
  %l13 = alloca %T.Str
  %fl1 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d8 = alloca i1
  store i1 false, ptr %d8
  %d12 = alloca i1
  store i1 false, ptr %d12
  %d13 = alloca i1
  store i1 false, ptr %d13
  store %T.L_L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t407 = load %T.Str, ptr @.str.val.2
  %t408 = load i1, ptr %d1
  br i1 %t408, label %drop156, label %drop_done157
drop156:
  store i1 false, ptr %d1
  %t409 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t409)
  br label %drop_done157
drop_done157:
  store %T.Str %t407, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l5
  %t410 = load %T.L_L_Str, ptr %l0
  %t411 = extractvalue %T.L_L_Str %t410, 1
  store i64 %t411, ptr %l6
  %t412 = load i64, ptr %l6
  store i64 %t412, ptr %l7
  %t413 = load i64, ptr %l5
  %t414 = load i64, ptr %l7
  store i64 %t413, ptr %l2
  store i64 %t413, ptr %fl1
  br label %for_cond158
for_cond158:
  %t415 = load i64, ptr %fl1
  %t416 = icmp slt i64 %t415, %t414
  br i1 %t416, label %for_body159, label %for_end161
for_body159:
  store i64 %t415, ptr %l2
  %t417 = load %T.L_L_Str, ptr %l0
  %t418 = extractvalue %T.L_L_Str %t417, 0
  %t419 = extractvalue %T.L_L_Str %t417, 1
  %t420 = load i64, ptr %l2
  %t421 = icmp ult i64 %t420, %t419
  br i1 %t421, label %bounds_ok163, label %bounds_trap162
bounds_trap162:
  call void @snake_abort(ptr @.trap.15, i64 71)
  unreachable
bounds_ok163:
  %t422 = getelementptr %T.L_Str, ptr %t418, i64 %t420
  %t423 = load %T.L_Str, ptr %t422
  %t424 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %t423)
  %t425 = load i1, ptr %d8
  br i1 %t425, label %drop164, label %drop_done165
drop164:
  store i1 false, ptr %d8
  %t426 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t426)
  br label %drop_done165
drop_done165:
  store %T.L_Str %t424, ptr %l8
  store i1 true, ptr %d8
  %t427 = load %T.L_Str, ptr %l8
  store i1 false, ptr %d8
  %t428 = load i1, ptr %d3
  br i1 %t428, label %drop166, label %drop_done167
drop166:
  store i1 false, ptr %d3
  %t429 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t429)
  br label %drop_done167
drop_done167:
  store %T.L_Str %t427, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t430 = load %T.L_Str, ptr %l3
  %t431 = extractvalue %T.L_Str %t430, 1
  store i64 %t431, ptr %l10
  %t432 = load i64, ptr %l10
  store i64 %t432, ptr %l11
  %t433 = load i64, ptr %l9
  %t434 = load i64, ptr %l11
  store i64 %t433, ptr %l4
  store i64 %t433, ptr %fl0
  br label %for_cond168
for_cond168:
  %t435 = load i64, ptr %fl0
  %t436 = icmp slt i64 %t435, %t434
  br i1 %t436, label %for_body169, label %for_end171
for_body169:
  store i64 %t435, ptr %l4
  %t437 = load %T.L_Str, ptr %l3
  %t438 = extractvalue %T.L_Str %t437, 0
  %t439 = extractvalue %T.L_Str %t437, 1
  %t440 = load i64, ptr %l4
  %t441 = icmp ult i64 %t440, %t439
  br i1 %t441, label %bounds_ok173, label %bounds_trap172
bounds_trap172:
  call void @snake_abort(ptr @.trap.16, i64 71)
  unreachable
bounds_ok173:
  %t442 = getelementptr %T.Str, ptr %t438, i64 %t440
  %t443 = load %T.Str, ptr %t442
  %t444 = call %T.Str @snake_clone_Str(%T.Str %t443)
  %t445 = load i1, ptr %d12
  br i1 %t445, label %drop174, label %drop_done175
drop174:
  store i1 false, ptr %d12
  %t446 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t446)
  br label %drop_done175
drop_done175:
  store %T.Str %t444, ptr %l12
  store i1 true, ptr %d12
  %t447 = load %T.Str, ptr %l12
  %t448 = load %T.Str, ptr %l1
  %t449 = extractvalue %T.Str %t448, 0
  %t450 = extractvalue %T.Str %t448, 1
  %t451 = extractvalue %T.Str %t447, 0
  %t452 = extractvalue %T.Str %t447, 1
  %t453 = add i64 %t450, %t452
  %t454 = call ptr @snake_str_concat(ptr %t449, i64 %t450, ptr %t451, i64 %t452)
  %t455 = insertvalue %T.Str undef, ptr %t454, 0
  %t456 = insertvalue %T.Str %t455, i64 %t453, 1
  %t457 = insertvalue %T.Str %t456, i1 true, 2
  call void @snake_drop_Str(%T.Str %t448)
  store %T.Str %t457, ptr %l1
  %t458 = load i1, ptr %d12
  br i1 %t458, label %drop176, label %drop_done177
drop176:
  store i1 false, ptr %d12
  %t459 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t459)
  br label %drop_done177
drop_done177:
  br label %for_step170
for_step170:
  %t460 = load i64, ptr %fl0
  %t461 = add i64 %t460, 1
  store i64 %t461, ptr %fl0
  br label %for_cond168
for_end171:
  %t462 = load i1, ptr %d8
  br i1 %t462, label %drop178, label %drop_done179
drop178:
  store i1 false, ptr %d8
  %t463 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t463)
  br label %drop_done179
drop_done179:
  %t464 = load i1, ptr %d3
  br i1 %t464, label %drop180, label %drop_done181
drop180:
  store i1 false, ptr %d3
  %t465 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t465)
  br label %drop_done181
drop_done181:
  br label %for_step160
for_step160:
  %t466 = load i64, ptr %fl1
  %t467 = add i64 %t466, 1
  store i64 %t467, ptr %fl1
  br label %for_cond158
for_end161:
  %t468 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t469 = load i1, ptr %d13
  br i1 %t469, label %drop182, label %drop_done183
drop182:
  store i1 false, ptr %d13
  %t470 = load %T.Str, ptr %l13
  call void @snake_drop_Str(%T.Str %t470)
  br label %drop_done183
drop_done183:
  store %T.Str %t468, ptr %l13
  store i1 true, ptr %d13
  %t471 = load i1, ptr %d1
  br i1 %t471, label %drop184, label %drop_done185
drop184:
  store i1 false, ptr %d1
  %t472 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t472)
  br label %drop_done185
drop_done185:
  %t473 = load i1, ptr %d0
  br i1 %t473, label %drop186, label %drop_done187
drop186:
  store i1 false, ptr %d0
  %t474 = load %T.L_L_Str, ptr %l0
  call void @snake_drop_L_L_Str(%T.L_L_Str %t474)
  br label %drop_done187
drop_done187:
  %t475 = load %T.Str, ptr %l13
  ret %T.Str %t475
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @wasm_add(i64 %arg0, i64 %arg1) "wasm-export-name"="wasm_add" {
entry:
  %t476 = call i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1)
  ret i64 %t476
}
define zeroext i1 @wasm_flag(i1 zeroext %arg0) "wasm-export-name"="wasm_flag" {
entry:
  %t477 = call zeroext i1 @snake_fn_wasm_flag(i1 %arg0)
  ret i1 %t477
}
define %T.CStr @wasm_greet(%T.CStr %arg0) "wasm-export-name"="wasm_greet" {
entry:
  %t478 = extractvalue %T.CStr %arg0, 0
  %t479 = extractvalue %T.CStr %arg0, 1
  %t480 = insertvalue %T.Str undef, ptr %t478, 0
  %t481 = insertvalue %T.Str %t480, i64 %t479, 1
  %t482 = insertvalue %T.Str %t481, i1 false, 2
  %t483 = call %T.Str @snake_fn_wasm_greet(%T.Str %t482)
  %t484 = extractvalue %T.Str %t483, 0
  %t485 = extractvalue %T.Str %t483, 1
  %t486 = extractvalue %T.Str %t483, 2
  br i1 %t486, label %export_owned188, label %export_clone189
export_owned188:
  br label %export_done190
export_clone189:
  %t487 = call ptr @snake_str_clone(ptr %t484, i64 %t485)
  br label %export_done190
export_done190:
  %t488 = phi ptr [ %t484, %export_owned188 ], [ %t487, %export_clone189 ]
  %t489 = insertvalue %T.CStr undef, ptr %t488, 0
  %t490 = insertvalue %T.CStr %t489, i64 %t485, 1
  ret %T.CStr %t490
}
define %T.CStr @wasm_lit() "wasm-export-name"="wasm_lit" {
entry:
  %t491 = call %T.Str @snake_fn_wasm_lit()
  %t492 = extractvalue %T.Str %t491, 0
  %t493 = extractvalue %T.Str %t491, 1
  %t494 = extractvalue %T.Str %t491, 2
  br i1 %t494, label %export_owned191, label %export_clone192
export_owned191:
  br label %export_done193
export_clone192:
  %t495 = call ptr @snake_str_clone(ptr %t492, i64 %t493)
  br label %export_done193
export_done193:
  %t496 = phi ptr [ %t492, %export_owned191 ], [ %t495, %export_clone192 ]
  %t497 = insertvalue %T.CStr undef, ptr %t496, 0
  %t498 = insertvalue %T.CStr %t497, i64 %t493, 1
  ret %T.CStr %t498
}
define zeroext i1 @wasm_eq(%T.CStr %arg0, %T.CStr %arg1) "wasm-export-name"="wasm_eq" {
entry:
  %t499 = extractvalue %T.CStr %arg0, 0
  %t500 = extractvalue %T.CStr %arg0, 1
  %t501 = insertvalue %T.Str undef, ptr %t499, 0
  %t502 = insertvalue %T.Str %t501, i64 %t500, 1
  %t503 = insertvalue %T.Str %t502, i1 false, 2
  %t504 = extractvalue %T.CStr %arg1, 0
  %t505 = extractvalue %T.CStr %arg1, 1
  %t506 = insertvalue %T.Str undef, ptr %t504, 0
  %t507 = insertvalue %T.Str %t506, i64 %t505, 1
  %t508 = insertvalue %T.Str %t507, i1 false, 2
  %t509 = call zeroext i1 @snake_fn_wasm_eq(%T.Str %t503, %T.Str %t508)
  ret i1 %t509
}
define i64 @wasm_overflow(i64 %arg0) "wasm-export-name"="wasm_overflow" {
entry:
  %t510 = call i64 @snake_fn_wasm_overflow(i64 %arg0)
  ret i64 %t510
}
define i64 @wasm_sum(%T.CList %arg0) "wasm-export-name"="wasm_sum" {
entry:
  %t511 = extractvalue %T.CList %arg0, 0
  %t512 = extractvalue %T.CList %arg0, 1
  %t513 = insertvalue %T.L_Int undef, ptr %t511, 0
  %t514 = insertvalue %T.L_Int %t513, i64 %t512, 1
  %t515 = call i64 @snake_fn_wasm_sum(%T.L_Int %t514)
  ret i64 %t515
}
define %T.CList @wasm_twice(%T.CList %arg0) "wasm-export-name"="wasm_twice" {
entry:
  %t516 = extractvalue %T.CList %arg0, 0
  %t517 = extractvalue %T.CList %arg0, 1
  %t518 = insertvalue %T.L_Int undef, ptr %t516, 0
  %t519 = insertvalue %T.L_Int %t518, i64 %t517, 1
  %t520 = call %T.L_Int @snake_fn_wasm_twice(%T.L_Int %t519)
  %t521 = extractvalue %T.L_Int %t520, 0
  %t522 = extractvalue %T.L_Int %t520, 1
  %t523 = insertvalue %T.CList undef, ptr %t521, 0
  %t524 = insertvalue %T.CList %t523, i64 %t522, 1
  ret %T.CList %t524
}
define i64 @wasm_count_true(%T.CList %arg0) "wasm-export-name"="wasm_count_true" {
entry:
  %t525 = extractvalue %T.CList %arg0, 0
  %t526 = extractvalue %T.CList %arg0, 1
  %t527 = insertvalue %T.L_Bool undef, ptr %t525, 0
  %t528 = insertvalue %T.L_Bool %t527, i64 %t526, 1
  %t529 = call i64 @snake_fn_wasm_count_true(%T.L_Bool %t528)
  ret i64 %t529
}
define %T.CList @wasm_invert(%T.CList %arg0) "wasm-export-name"="wasm_invert" {
entry:
  %t530 = extractvalue %T.CList %arg0, 0
  %t531 = extractvalue %T.CList %arg0, 1
  %t532 = insertvalue %T.L_Bool undef, ptr %t530, 0
  %t533 = insertvalue %T.L_Bool %t532, i64 %t531, 1
  %t534 = call %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %t533)
  %t535 = extractvalue %T.L_Bool %t534, 0
  %t536 = extractvalue %T.L_Bool %t534, 1
  %t537 = insertvalue %T.CList undef, ptr %t535, 0
  %t538 = insertvalue %T.CList %t537, i64 %t536, 1
  ret %T.CList %t538
}
define %T.CStr @wasm_join_strs(%T.CList %arg0) "wasm-export-name"="wasm_join_strs" {
entry:
  %t539 = extractvalue %T.CList %arg0, 0
  %t540 = extractvalue %T.CList %arg0, 1
  %t541 = getelementptr %T.Str, ptr null, i64 %t540
  %t542 = ptrtoint ptr %t541 to i64
  %t543 = call ptr @snake_alloc(i64 %t542)
  br label %snake_list_pre194
snake_list_pre194:
  br label %snake_list_loop195
snake_list_loop195:
  %t544 = phi i64 [ 0, %snake_list_pre194 ], [ %t545, %snake_list_merge198 ]
  %t546 = icmp slt i64 %t544, %t540
  br i1 %t546, label %snake_list_body196, label %snake_list_done197
snake_list_body196:
  %t547 = getelementptr %T.CStr, ptr %t539, i64 %t544
  %t548 = load %T.CStr, ptr %t547
  %t549 = extractvalue %T.CStr %t548, 0
  %t550 = extractvalue %T.CStr %t548, 1
  %t551 = insertvalue %T.Str undef, ptr %t549, 0
  %t552 = insertvalue %T.Str %t551, i64 %t550, 1
  %t553 = insertvalue %T.Str %t552, i1 true, 2
  br label %snake_list_merge198
snake_list_merge198:
  %t554 = getelementptr %T.Str, ptr %t543, i64 %t544
  store %T.Str %t553, ptr %t554
  %t545 = add i64 %t544, 1
  br label %snake_list_loop195
snake_list_done197:
  call void @snake_free(ptr %t539)
  %t555 = insertvalue %T.L_Str undef, ptr %t543, 0
  %t556 = insertvalue %T.L_Str %t555, i64 %t540, 1
  %t557 = call %T.Str @snake_fn_wasm_join_strs(%T.L_Str %t556)
  %t558 = extractvalue %T.Str %t557, 0
  %t559 = extractvalue %T.Str %t557, 1
  %t560 = extractvalue %T.Str %t557, 2
  br i1 %t560, label %export_owned199, label %export_clone200
export_owned199:
  br label %export_done201
export_clone200:
  %t561 = call ptr @snake_str_clone(ptr %t558, i64 %t559)
  br label %export_done201
export_done201:
  %t562 = phi ptr [ %t558, %export_owned199 ], [ %t561, %export_clone200 ]
  %t563 = insertvalue %T.CStr undef, ptr %t562, 0
  %t564 = insertvalue %T.CStr %t563, i64 %t559, 1
  ret %T.CStr %t564
}
define %T.CList @wasm_echo_strs(%T.CList %arg0) "wasm-export-name"="wasm_echo_strs" {
entry:
  %t565 = extractvalue %T.CList %arg0, 0
  %t566 = extractvalue %T.CList %arg0, 1
  %t567 = getelementptr %T.Str, ptr null, i64 %t566
  %t568 = ptrtoint ptr %t567 to i64
  %t569 = call ptr @snake_alloc(i64 %t568)
  br label %snake_list_pre202
snake_list_pre202:
  br label %snake_list_loop203
snake_list_loop203:
  %t570 = phi i64 [ 0, %snake_list_pre202 ], [ %t571, %snake_list_merge206 ]
  %t572 = icmp slt i64 %t570, %t566
  br i1 %t572, label %snake_list_body204, label %snake_list_done205
snake_list_body204:
  %t573 = getelementptr %T.CStr, ptr %t565, i64 %t570
  %t574 = load %T.CStr, ptr %t573
  %t575 = extractvalue %T.CStr %t574, 0
  %t576 = extractvalue %T.CStr %t574, 1
  %t577 = insertvalue %T.Str undef, ptr %t575, 0
  %t578 = insertvalue %T.Str %t577, i64 %t576, 1
  %t579 = insertvalue %T.Str %t578, i1 true, 2
  br label %snake_list_merge206
snake_list_merge206:
  %t580 = getelementptr %T.Str, ptr %t569, i64 %t570
  store %T.Str %t579, ptr %t580
  %t571 = add i64 %t570, 1
  br label %snake_list_loop203
snake_list_done205:
  call void @snake_free(ptr %t565)
  %t581 = insertvalue %T.L_Str undef, ptr %t569, 0
  %t582 = insertvalue %T.L_Str %t581, i64 %t566, 1
  %t583 = call %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %t582)
  %t584 = extractvalue %T.L_Str %t583, 0
  %t585 = extractvalue %T.L_Str %t583, 1
  %t586 = getelementptr %T.CStr, ptr null, i64 %t585
  %t587 = ptrtoint ptr %t586 to i64
  %t588 = call ptr @snake_alloc(i64 %t587)
  br label %cabi_list_pre207
cabi_list_pre207:
  br label %cabi_list_loop208
cabi_list_loop208:
  %t589 = phi i64 [ 0, %cabi_list_pre207 ], [ %t590, %cabi_list_merge211 ]
  %t591 = icmp slt i64 %t589, %t585
  br i1 %t591, label %cabi_list_body209, label %cabi_list_done210
cabi_list_body209:
  %t592 = getelementptr %T.Str, ptr %t584, i64 %t589
  %t593 = load %T.Str, ptr %t592
  %t594 = extractvalue %T.Str %t593, 0
  %t595 = extractvalue %T.Str %t593, 1
  %t596 = extractvalue %T.Str %t593, 2
  br i1 %t596, label %cabi_str_owned212, label %cabi_str_clone213
cabi_str_owned212:
  br label %cabi_list_merge211
cabi_str_clone213:
  %t597 = call ptr @snake_str_clone(ptr %t594, i64 %t595)
  br label %cabi_list_merge211
cabi_list_merge211:
  %t598 = phi ptr [ %t594, %cabi_str_owned212 ], [ %t597, %cabi_str_clone213 ]
  %t599 = insertvalue %T.CStr undef, ptr %t598, 0
  %t600 = insertvalue %T.CStr %t599, i64 %t595, 1
  %t601 = getelementptr %T.CStr, ptr %t588, i64 %t589
  store %T.CStr %t600, ptr %t601
  %t590 = add i64 %t589, 1
  br label %cabi_list_loop208
cabi_list_done210:
  call void @snake_free(ptr %t584)
  %t602 = insertvalue %T.CList undef, ptr %t588, 0
  %t603 = insertvalue %T.CList %t602, i64 %t585, 1
  ret %T.CList %t603
}
define %T.CList @wasm_make_strs(%T.CStr %arg0) "wasm-export-name"="wasm_make_strs" {
entry:
  %t604 = extractvalue %T.CStr %arg0, 0
  %t605 = extractvalue %T.CStr %arg0, 1
  %t606 = insertvalue %T.Str undef, ptr %t604, 0
  %t607 = insertvalue %T.Str %t606, i64 %t605, 1
  %t608 = insertvalue %T.Str %t607, i1 false, 2
  %t609 = call %T.L_Str @snake_fn_wasm_make_strs(%T.Str %t608)
  %t610 = extractvalue %T.L_Str %t609, 0
  %t611 = extractvalue %T.L_Str %t609, 1
  %t612 = getelementptr %T.CStr, ptr null, i64 %t611
  %t613 = ptrtoint ptr %t612 to i64
  %t614 = call ptr @snake_alloc(i64 %t613)
  br label %cabi_list_pre214
cabi_list_pre214:
  br label %cabi_list_loop215
cabi_list_loop215:
  %t615 = phi i64 [ 0, %cabi_list_pre214 ], [ %t616, %cabi_list_merge218 ]
  %t617 = icmp slt i64 %t615, %t611
  br i1 %t617, label %cabi_list_body216, label %cabi_list_done217
cabi_list_body216:
  %t618 = getelementptr %T.Str, ptr %t610, i64 %t615
  %t619 = load %T.Str, ptr %t618
  %t620 = extractvalue %T.Str %t619, 0
  %t621 = extractvalue %T.Str %t619, 1
  %t622 = extractvalue %T.Str %t619, 2
  br i1 %t622, label %cabi_str_owned219, label %cabi_str_clone220
cabi_str_owned219:
  br label %cabi_list_merge218
cabi_str_clone220:
  %t623 = call ptr @snake_str_clone(ptr %t620, i64 %t621)
  br label %cabi_list_merge218
cabi_list_merge218:
  %t624 = phi ptr [ %t620, %cabi_str_owned219 ], [ %t623, %cabi_str_clone220 ]
  %t625 = insertvalue %T.CStr undef, ptr %t624, 0
  %t626 = insertvalue %T.CStr %t625, i64 %t621, 1
  %t627 = getelementptr %T.CStr, ptr %t614, i64 %t615
  store %T.CStr %t626, ptr %t627
  %t616 = add i64 %t615, 1
  br label %cabi_list_loop215
cabi_list_done217:
  call void @snake_free(ptr %t610)
  %t628 = insertvalue %T.CList undef, ptr %t614, 0
  %t629 = insertvalue %T.CList %t628, i64 %t611, 1
  ret %T.CList %t629
}
define i64 @wasm_nested_sum(%T.CList %arg0) "wasm-export-name"="wasm_nested_sum" {
entry:
  %t630 = extractvalue %T.CList %arg0, 0
  %t631 = extractvalue %T.CList %arg0, 1
  %t632 = getelementptr %T.L_Int, ptr null, i64 %t631
  %t633 = ptrtoint ptr %t632 to i64
  %t634 = call ptr @snake_alloc(i64 %t633)
  br label %snake_list_pre221
snake_list_pre221:
  br label %snake_list_loop222
snake_list_loop222:
  %t635 = phi i64 [ 0, %snake_list_pre221 ], [ %t636, %snake_list_merge225 ]
  %t637 = icmp slt i64 %t635, %t631
  br i1 %t637, label %snake_list_body223, label %snake_list_done224
snake_list_body223:
  %t638 = getelementptr %T.CList, ptr %t630, i64 %t635
  %t639 = load %T.CList, ptr %t638
  %t640 = extractvalue %T.CList %t639, 0
  %t641 = extractvalue %T.CList %t639, 1
  %t642 = insertvalue %T.L_Int undef, ptr %t640, 0
  %t643 = insertvalue %T.L_Int %t642, i64 %t641, 1
  br label %snake_list_merge225
snake_list_merge225:
  %t644 = getelementptr %T.L_Int, ptr %t634, i64 %t635
  store %T.L_Int %t643, ptr %t644
  %t636 = add i64 %t635, 1
  br label %snake_list_loop222
snake_list_done224:
  call void @snake_free(ptr %t630)
  %t645 = insertvalue %T.L_L_Int undef, ptr %t634, 0
  %t646 = insertvalue %T.L_L_Int %t645, i64 %t631, 1
  %t647 = call i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %t646)
  ret i64 %t647
}
define %T.CList @wasm_nested_make() "wasm-export-name"="wasm_nested_make" {
entry:
  %t648 = call %T.L_L_Int @snake_fn_wasm_nested_make()
  %t649 = extractvalue %T.L_L_Int %t648, 0
  %t650 = extractvalue %T.L_L_Int %t648, 1
  %t651 = getelementptr %T.CList, ptr null, i64 %t650
  %t652 = ptrtoint ptr %t651 to i64
  %t653 = call ptr @snake_alloc(i64 %t652)
  br label %cabi_list_pre226
cabi_list_pre226:
  br label %cabi_list_loop227
cabi_list_loop227:
  %t654 = phi i64 [ 0, %cabi_list_pre226 ], [ %t655, %cabi_list_merge230 ]
  %t656 = icmp slt i64 %t654, %t650
  br i1 %t656, label %cabi_list_body228, label %cabi_list_done229
cabi_list_body228:
  %t657 = getelementptr %T.L_Int, ptr %t649, i64 %t654
  %t658 = load %T.L_Int, ptr %t657
  %t659 = extractvalue %T.L_Int %t658, 0
  %t660 = extractvalue %T.L_Int %t658, 1
  %t661 = insertvalue %T.CList undef, ptr %t659, 0
  %t662 = insertvalue %T.CList %t661, i64 %t660, 1
  br label %cabi_list_merge230
cabi_list_merge230:
  %t663 = getelementptr %T.CList, ptr %t653, i64 %t654
  store %T.CList %t662, ptr %t663
  %t655 = add i64 %t654, 1
  br label %cabi_list_loop227
cabi_list_done229:
  call void @snake_free(ptr %t649)
  %t664 = insertvalue %T.CList undef, ptr %t653, 0
  %t665 = insertvalue %T.CList %t664, i64 %t650, 1
  ret %T.CList %t665
}
define %T.CList @wasm_nested_str_make() "wasm-export-name"="wasm_nested_str_make" {
entry:
  %t666 = call %T.L_L_Str @snake_fn_wasm_nested_str_make()
  %t667 = extractvalue %T.L_L_Str %t666, 0
  %t668 = extractvalue %T.L_L_Str %t666, 1
  %t669 = getelementptr %T.CList, ptr null, i64 %t668
  %t670 = ptrtoint ptr %t669 to i64
  %t671 = call ptr @snake_alloc(i64 %t670)
  br label %cabi_list_pre231
cabi_list_pre231:
  br label %cabi_list_loop232
cabi_list_loop232:
  %t672 = phi i64 [ 0, %cabi_list_pre231 ], [ %t673, %cabi_list_merge235 ]
  %t674 = icmp slt i64 %t672, %t668
  br i1 %t674, label %cabi_list_body233, label %cabi_list_done234
cabi_list_body233:
  %t675 = getelementptr %T.L_Str, ptr %t667, i64 %t672
  %t676 = load %T.L_Str, ptr %t675
  %t677 = extractvalue %T.L_Str %t676, 0
  %t678 = extractvalue %T.L_Str %t676, 1
  %t679 = getelementptr %T.CStr, ptr null, i64 %t678
  %t680 = ptrtoint ptr %t679 to i64
  %t681 = call ptr @snake_alloc(i64 %t680)
  br label %cabi_list_pre236
cabi_list_pre236:
  br label %cabi_list_loop237
cabi_list_loop237:
  %t682 = phi i64 [ 0, %cabi_list_pre236 ], [ %t683, %cabi_list_merge240 ]
  %t684 = icmp slt i64 %t682, %t678
  br i1 %t684, label %cabi_list_body238, label %cabi_list_done239
cabi_list_body238:
  %t685 = getelementptr %T.Str, ptr %t677, i64 %t682
  %t686 = load %T.Str, ptr %t685
  %t687 = extractvalue %T.Str %t686, 0
  %t688 = extractvalue %T.Str %t686, 1
  %t689 = extractvalue %T.Str %t686, 2
  br i1 %t689, label %cabi_str_owned241, label %cabi_str_clone242
cabi_str_owned241:
  br label %cabi_list_merge240
cabi_str_clone242:
  %t690 = call ptr @snake_str_clone(ptr %t687, i64 %t688)
  br label %cabi_list_merge240
cabi_list_merge240:
  %t691 = phi ptr [ %t687, %cabi_str_owned241 ], [ %t690, %cabi_str_clone242 ]
  %t692 = insertvalue %T.CStr undef, ptr %t691, 0
  %t693 = insertvalue %T.CStr %t692, i64 %t688, 1
  %t694 = getelementptr %T.CStr, ptr %t681, i64 %t682
  store %T.CStr %t693, ptr %t694
  %t683 = add i64 %t682, 1
  br label %cabi_list_loop237
cabi_list_done239:
  call void @snake_free(ptr %t677)
  %t695 = insertvalue %T.CList undef, ptr %t681, 0
  %t696 = insertvalue %T.CList %t695, i64 %t678, 1
  br label %cabi_list_merge235
cabi_list_merge235:
  %t697 = getelementptr %T.CList, ptr %t671, i64 %t672
  store %T.CList %t696, ptr %t697
  %t673 = add i64 %t672, 1
  br label %cabi_list_loop232
cabi_list_done234:
  call void @snake_free(ptr %t667)
  %t698 = insertvalue %T.CList undef, ptr %t671, 0
  %t699 = insertvalue %T.CList %t698, i64 %t668, 1
  ret %T.CList %t699
}
define %T.CStr @wasm_nested_str_join(%T.CList %arg0) "wasm-export-name"="wasm_nested_str_join" {
entry:
  %t700 = extractvalue %T.CList %arg0, 0
  %t701 = extractvalue %T.CList %arg0, 1
  %t702 = getelementptr %T.L_Str, ptr null, i64 %t701
  %t703 = ptrtoint ptr %t702 to i64
  %t704 = call ptr @snake_alloc(i64 %t703)
  br label %snake_list_pre243
snake_list_pre243:
  br label %snake_list_loop244
snake_list_loop244:
  %t705 = phi i64 [ 0, %snake_list_pre243 ], [ %t706, %snake_list_merge247 ]
  %t707 = icmp slt i64 %t705, %t701
  br i1 %t707, label %snake_list_body245, label %snake_list_done246
snake_list_body245:
  %t708 = getelementptr %T.CList, ptr %t700, i64 %t705
  %t709 = load %T.CList, ptr %t708
  %t710 = extractvalue %T.CList %t709, 0
  %t711 = extractvalue %T.CList %t709, 1
  %t712 = getelementptr %T.Str, ptr null, i64 %t711
  %t713 = ptrtoint ptr %t712 to i64
  %t714 = call ptr @snake_alloc(i64 %t713)
  br label %snake_list_pre248
snake_list_pre248:
  br label %snake_list_loop249
snake_list_loop249:
  %t715 = phi i64 [ 0, %snake_list_pre248 ], [ %t716, %snake_list_merge252 ]
  %t717 = icmp slt i64 %t715, %t711
  br i1 %t717, label %snake_list_body250, label %snake_list_done251
snake_list_body250:
  %t718 = getelementptr %T.CStr, ptr %t710, i64 %t715
  %t719 = load %T.CStr, ptr %t718
  %t720 = extractvalue %T.CStr %t719, 0
  %t721 = extractvalue %T.CStr %t719, 1
  %t722 = insertvalue %T.Str undef, ptr %t720, 0
  %t723 = insertvalue %T.Str %t722, i64 %t721, 1
  %t724 = insertvalue %T.Str %t723, i1 true, 2
  br label %snake_list_merge252
snake_list_merge252:
  %t725 = getelementptr %T.Str, ptr %t714, i64 %t715
  store %T.Str %t724, ptr %t725
  %t716 = add i64 %t715, 1
  br label %snake_list_loop249
snake_list_done251:
  call void @snake_free(ptr %t710)
  %t726 = insertvalue %T.L_Str undef, ptr %t714, 0
  %t727 = insertvalue %T.L_Str %t726, i64 %t711, 1
  br label %snake_list_merge247
snake_list_merge247:
  %t728 = getelementptr %T.L_Str, ptr %t704, i64 %t705
  store %T.L_Str %t727, ptr %t728
  %t706 = add i64 %t705, 1
  br label %snake_list_loop244
snake_list_done246:
  call void @snake_free(ptr %t700)
  %t729 = insertvalue %T.L_L_Str undef, ptr %t704, 0
  %t730 = insertvalue %T.L_L_Str %t729, i64 %t701, 1
  %t731 = call %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %t730)
  %t732 = extractvalue %T.Str %t731, 0
  %t733 = extractvalue %T.Str %t731, 1
  %t734 = extractvalue %T.Str %t731, 2
  br i1 %t734, label %export_owned253, label %export_clone254
export_owned253:
  br label %export_done255
export_clone254:
  %t735 = call ptr @snake_str_clone(ptr %t732, i64 %t733)
  br label %export_done255
export_done255:
  %t736 = phi ptr [ %t732, %export_owned253 ], [ %t735, %export_clone254 ]
  %t737 = insertvalue %T.CStr undef, ptr %t736, 0
  %t738 = insertvalue %T.CStr %t737, i64 %t733, 1
  ret %T.CStr %t738
}
