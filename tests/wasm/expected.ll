; ModuleID = 'snake'
source_filename = "snake"

target triple = "wasm32-unknown-unknown"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
%T.L_Bool = type { ptr, i64 }
%T.L_Int = type { ptr, i64 }
%T.L_L_Int = type { ptr, i64 }
%T.L_L_Str = type { ptr, i64 }
%T.L_Str = type { ptr, i64 }
%T.P_O_Bool_0 = type { i1 }
%T.P_O_Bool_1 = type {}
%T.O_Bool = type { i64, %T.P_O_Bool_0, %T.P_O_Bool_1 }
%T.P_O_Int_0 = type { i64 }
%T.P_O_Int_1 = type {}
%T.O_Int = type { i64, %T.P_O_Int_0, %T.P_O_Int_1 }
%T.P_O_Str_0 = type { %T.Str }
%T.P_O_Str_1 = type {}
%T.O_Str = type { i64, %T.P_O_Str_0, %T.P_O_Str_1 }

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
@.str.9 = private unnamed_addr constant [1 x i8] c"[", align 1
@.str.val.9 = private unnamed_addr constant %T.Str { ptr @.str.9, i64 1, i1 false }, align 8
@.str.10 = private unnamed_addr constant [1 x i8] c"]", align 1
@.str.val.10 = private unnamed_addr constant %T.Str { ptr @.str.10, i64 1, i1 false }, align 8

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
@.trap.17 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:80:27: runtime error: integer overflow in `+`", align 1
@.trap.18 = private unnamed_addr constant [76 x i8] c"tests/wasm/library.snake:96:20: runtime error: integer overflow in unary `-`", align 1

@llvm.used = appending global [22 x ptr] [ptr @wasm_add, ptr @wasm_flag, ptr @wasm_greet, ptr @wasm_lit, ptr @wasm_eq, ptr @wasm_overflow, ptr @wasm_sum, ptr @wasm_twice, ptr @wasm_count_true, ptr @wasm_invert, ptr @wasm_join_strs, ptr @wasm_echo_strs, ptr @wasm_make_strs, ptr @wasm_nested_sum, ptr @wasm_nested_make, ptr @wasm_nested_str_make, ptr @wasm_nested_str_join, ptr @wasm_opt_inc, ptr @wasm_opt_not, ptr @wasm_opt_str_len, ptr @wasm_opt_str_wrap, ptr @wasm_opt_str_lit], section "llvm.metadata"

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
define internal void @snake_drop_O_Str(%T.O_Str %v) {
entry:
  %h0 = extractvalue %T.O_Str %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.O_Str %v, 1
  %h3 = extractvalue %T.P_O_Str_0 %h2, 0
  call void @snake_drop_Str(%T.Str %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.O_Str %v, 2
  br label %done0
done0:
  ret void
}
define internal %T.O_Str @snake_clone_O_Str(%T.O_Str %v) {
entry:
  %h0 = alloca %T.O_Str
  %h1 = extractvalue %T.O_Str %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.O_Str %v, 1
  %h4 = extractvalue %T.P_O_Str_0 %h3, 0
  %h5 = call %T.Str @snake_clone_Str(%T.Str %h4)
  %h6 = insertvalue %T.P_O_Str_0 undef, %T.Str %h5, 0
  %h7 = insertvalue %T.O_Str undef, i64 0, 0
  %h8 = insertvalue %T.O_Str %h7, %T.P_O_Str_0 %h6, 1
  store %T.O_Str %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = insertvalue %T.O_Str undef, i64 1, 0
  store %T.O_Str %h9, ptr %h0
  br label %done0
done0:
  %h10 = load %T.O_Str, ptr %h0
  ret %T.O_Str %h10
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
define internal %T.O_Int @snake_fn_wasm_opt_inc(%T.O_Int %arg0) {
entry:
  %l0 = alloca %T.O_Int
  %l1 = alloca i64
  %l2 = alloca %T.O_Int
  %l3 = alloca i64
  %l4 = alloca %T.O_Int
  %l5 = alloca %T.O_Int
  %l6 = alloca %T.O_Int
  %l7 = alloca %T.O_Int
  store %T.O_Int %arg0, ptr %l0
  %t476 = load %T.O_Int, ptr %l0
  store %T.O_Int %t476, ptr %l2
  %t477 = load %T.O_Int, ptr %l2
  %t478 = extractvalue %T.O_Int %t477, 0
  %t479 = icmp eq i64 %t478, 0
  br i1 %t479, label %match_arm189, label %match_next190
match_arm189:
  %t480 = extractvalue %T.O_Int %t477, 1
  %t481 = extractvalue %T.P_O_Int_0 %t480, 0
  store i64 %t481, ptr %l1
  %t482 = load i64, ptr %l1
  %t483 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t482, i64 1)
  %t484 = extractvalue { i64, i1 } %t483, 0
  %t485 = extractvalue { i64, i1 } %t483, 1
  br i1 %t485, label %trap191, label %ok192
trap191:
  call void @snake_abort(ptr @.trap.17, i64 70)
  unreachable
ok192:
  store i64 %t484, ptr %l3
  %t486 = load i64, ptr %l3
  %t487 = insertvalue %T.P_O_Int_0 undef, i64 %t486, 0
  %t488 = insertvalue %T.O_Int undef, i64 0, 0
  %t489 = insertvalue %T.O_Int %t488, %T.P_O_Int_0 %t487, 1
  store %T.O_Int %t489, ptr %l4
  %t490 = load %T.O_Int, ptr %l4
  store %T.O_Int %t490, ptr %l5
  %t491 = load %T.O_Int, ptr %l5
  ret %T.O_Int %t491
match_next190:
  br label %match_arm193
match_arm193:
  %t492 = insertvalue %T.O_Int undef, i64 1, 0
  store %T.O_Int %t492, ptr %l6
  %t493 = load %T.O_Int, ptr %l6
  store %T.O_Int %t493, ptr %l7
  %t494 = load %T.O_Int, ptr %l7
  ret %T.O_Int %t494
}
define internal %T.O_Bool @snake_fn_wasm_opt_not(%T.O_Bool %arg0) {
entry:
  %l0 = alloca %T.O_Bool
  %l1 = alloca i1
  %l2 = alloca %T.O_Bool
  %l3 = alloca i1
  %l4 = alloca %T.O_Bool
  %l5 = alloca %T.O_Bool
  %l6 = alloca %T.O_Bool
  %l7 = alloca %T.O_Bool
  store %T.O_Bool %arg0, ptr %l0
  %t495 = load %T.O_Bool, ptr %l0
  store %T.O_Bool %t495, ptr %l2
  %t496 = load %T.O_Bool, ptr %l2
  %t497 = extractvalue %T.O_Bool %t496, 0
  %t498 = icmp eq i64 %t497, 0
  br i1 %t498, label %match_arm195, label %match_next196
match_arm195:
  %t499 = extractvalue %T.O_Bool %t496, 1
  %t500 = extractvalue %T.P_O_Bool_0 %t499, 0
  store i1 %t500, ptr %l1
  %t501 = load i1, ptr %l1
  %t502 = xor i1 %t501, true
  store i1 %t502, ptr %l3
  %t503 = load i1, ptr %l3
  %t504 = insertvalue %T.P_O_Bool_0 undef, i1 %t503, 0
  %t505 = insertvalue %T.O_Bool undef, i64 0, 0
  %t506 = insertvalue %T.O_Bool %t505, %T.P_O_Bool_0 %t504, 1
  store %T.O_Bool %t506, ptr %l4
  %t507 = load %T.O_Bool, ptr %l4
  store %T.O_Bool %t507, ptr %l5
  %t508 = load %T.O_Bool, ptr %l5
  ret %T.O_Bool %t508
match_next196:
  br label %match_arm197
match_arm197:
  %t509 = insertvalue %T.O_Bool undef, i64 1, 0
  store %T.O_Bool %t509, ptr %l6
  %t510 = load %T.O_Bool, ptr %l6
  store %T.O_Bool %t510, ptr %l7
  %t511 = load %T.O_Bool, ptr %l7
  ret %T.O_Bool %t511
}
define internal i64 @snake_fn_wasm_opt_str_len(%T.O_Str %arg0) {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.O_Str
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.O_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t512 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t513 = load i1, ptr %d2
  br i1 %t513, label %drop198, label %drop_done199
drop198:
  store i1 false, ptr %d2
  %t514 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t514)
  br label %drop_done199
drop_done199:
  store %T.O_Str %t512, ptr %l2
  store i1 true, ptr %d2
  %t515 = load %T.O_Str, ptr %l2
  %t516 = extractvalue %T.O_Str %t515, 0
  %t517 = icmp eq i64 %t516, 0
  br i1 %t517, label %match_arm201, label %match_next202
match_arm201:
  %t518 = extractvalue %T.O_Str %t515, 1
  %t519 = extractvalue %T.P_O_Str_0 %t518, 0
  store %T.Str %t519, ptr %l1
  store i1 true, ptr %d1
  %t520 = load %T.Str, ptr %l1
  %t521 = extractvalue %T.Str %t520, 1
  store i64 %t521, ptr %l3
  %t522 = load i64, ptr %l3
  store i64 %t522, ptr %l4
  %t523 = load i1, ptr %d1
  br i1 %t523, label %drop203, label %drop_done204
drop203:
  store i1 false, ptr %d1
  %t524 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t524)
  br label %drop_done204
drop_done204:
  %t525 = load i1, ptr %d0
  br i1 %t525, label %drop205, label %drop_done206
drop205:
  store i1 false, ptr %d0
  %t526 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t526)
  br label %drop_done206
drop_done206:
  %t527 = load i64, ptr %l4
  ret i64 %t527
match_next202:
  br label %match_arm207
match_arm207:
  %t528 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t529 = extractvalue { i64, i1 } %t528, 0
  %t530 = extractvalue { i64, i1 } %t528, 1
  br i1 %t530, label %trap208, label %ok209
trap208:
  call void @snake_abort(ptr @.trap.18, i64 76)
  unreachable
ok209:
  store i64 %t529, ptr %l5
  %t531 = load i64, ptr %l5
  store i64 %t531, ptr %l6
  %t532 = load i1, ptr %d0
  br i1 %t532, label %drop210, label %drop_done211
drop210:
  store i1 false, ptr %d0
  %t533 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t533)
  br label %drop_done211
drop_done211:
  %t534 = load i64, ptr %l6
  ret i64 %t534
}
define internal %T.O_Str @snake_fn_wasm_opt_str_wrap(%T.O_Str %arg0) {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.O_Str
  %l3 = alloca %T.Str
  %l4 = alloca %T.Str
  %l5 = alloca %T.O_Str
  %l6 = alloca %T.O_Str
  %l7 = alloca %T.O_Str
  %l8 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d7 = alloca i1
  store i1 false, ptr %d7
  %d8 = alloca i1
  store i1 false, ptr %d8
  store %T.O_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t535 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t536 = load i1, ptr %d2
  br i1 %t536, label %drop212, label %drop_done213
drop212:
  store i1 false, ptr %d2
  %t537 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t537)
  br label %drop_done213
drop_done213:
  store %T.O_Str %t535, ptr %l2
  store i1 true, ptr %d2
  %t538 = load %T.O_Str, ptr %l2
  %t539 = extractvalue %T.O_Str %t538, 0
  %t540 = icmp eq i64 %t539, 0
  br i1 %t540, label %match_arm215, label %match_next216
match_arm215:
  %t541 = extractvalue %T.O_Str %t538, 1
  %t542 = extractvalue %T.P_O_Str_0 %t541, 0
  store %T.Str %t542, ptr %l1
  store i1 true, ptr %d1
  %t543 = load %T.Str, ptr @.str.val.9
  %t544 = load %T.Str, ptr %l1
  %t545 = extractvalue %T.Str %t543, 0
  %t546 = extractvalue %T.Str %t543, 1
  %t547 = extractvalue %T.Str %t544, 0
  %t548 = extractvalue %T.Str %t544, 1
  %t549 = add i64 %t546, %t548
  %t550 = call ptr @snake_str_concat(ptr %t545, i64 %t546, ptr %t547, i64 %t548)
  %t551 = insertvalue %T.Str undef, ptr %t550, 0
  %t552 = insertvalue %T.Str %t551, i64 %t549, 1
  %t553 = insertvalue %T.Str %t552, i1 true, 2
  %t554 = load i1, ptr %d3
  br i1 %t554, label %drop217, label %drop_done218
drop217:
  store i1 false, ptr %d3
  %t555 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t555)
  br label %drop_done218
drop_done218:
  store %T.Str %t553, ptr %l3
  store i1 true, ptr %d3
  %t556 = load %T.Str, ptr %l3
  %t557 = load %T.Str, ptr @.str.val.10
  %t558 = extractvalue %T.Str %t556, 0
  %t559 = extractvalue %T.Str %t556, 1
  %t560 = extractvalue %T.Str %t557, 0
  %t561 = extractvalue %T.Str %t557, 1
  %t562 = add i64 %t559, %t561
  %t563 = call ptr @snake_str_concat(ptr %t558, i64 %t559, ptr %t560, i64 %t561)
  %t564 = insertvalue %T.Str undef, ptr %t563, 0
  %t565 = insertvalue %T.Str %t564, i64 %t562, 1
  %t566 = insertvalue %T.Str %t565, i1 true, 2
  %t567 = load i1, ptr %d4
  br i1 %t567, label %drop219, label %drop_done220
drop219:
  store i1 false, ptr %d4
  %t568 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t568)
  br label %drop_done220
drop_done220:
  store %T.Str %t566, ptr %l4
  store i1 true, ptr %d4
  %t569 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t570 = insertvalue %T.P_O_Str_0 undef, %T.Str %t569, 0
  %t571 = insertvalue %T.O_Str undef, i64 0, 0
  %t572 = insertvalue %T.O_Str %t571, %T.P_O_Str_0 %t570, 1
  %t573 = load i1, ptr %d5
  br i1 %t573, label %drop221, label %drop_done222
drop221:
  store i1 false, ptr %d5
  %t574 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t574)
  br label %drop_done222
drop_done222:
  store %T.O_Str %t572, ptr %l5
  store i1 true, ptr %d5
  %t575 = load %T.O_Str, ptr %l5
  store i1 false, ptr %d5
  %t576 = load i1, ptr %d6
  br i1 %t576, label %drop223, label %drop_done224
drop223:
  store i1 false, ptr %d6
  %t577 = load %T.O_Str, ptr %l6
  call void @snake_drop_O_Str(%T.O_Str %t577)
  br label %drop_done224
drop_done224:
  store %T.O_Str %t575, ptr %l6
  store i1 true, ptr %d6
  %t578 = load i1, ptr %d5
  br i1 %t578, label %drop225, label %drop_done226
drop225:
  store i1 false, ptr %d5
  %t579 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t579)
  br label %drop_done226
drop_done226:
  %t580 = load i1, ptr %d4
  br i1 %t580, label %drop227, label %drop_done228
drop227:
  store i1 false, ptr %d4
  %t581 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t581)
  br label %drop_done228
drop_done228:
  %t582 = load i1, ptr %d3
  br i1 %t582, label %drop229, label %drop_done230
drop229:
  store i1 false, ptr %d3
  %t583 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t583)
  br label %drop_done230
drop_done230:
  %t584 = load i1, ptr %d1
  br i1 %t584, label %drop231, label %drop_done232
drop231:
  store i1 false, ptr %d1
  %t585 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t585)
  br label %drop_done232
drop_done232:
  %t586 = load i1, ptr %d0
  br i1 %t586, label %drop233, label %drop_done234
drop233:
  store i1 false, ptr %d0
  %t587 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t587)
  br label %drop_done234
drop_done234:
  %t588 = load %T.O_Str, ptr %l6
  ret %T.O_Str %t588
match_next216:
  br label %match_arm235
match_arm235:
  %t589 = insertvalue %T.O_Str undef, i64 1, 0
  %t590 = load i1, ptr %d7
  br i1 %t590, label %drop236, label %drop_done237
drop236:
  store i1 false, ptr %d7
  %t591 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t591)
  br label %drop_done237
drop_done237:
  store %T.O_Str %t589, ptr %l7
  store i1 true, ptr %d7
  %t592 = load %T.O_Str, ptr %l7
  store i1 false, ptr %d7
  %t593 = load i1, ptr %d8
  br i1 %t593, label %drop238, label %drop_done239
drop238:
  store i1 false, ptr %d8
  %t594 = load %T.O_Str, ptr %l8
  call void @snake_drop_O_Str(%T.O_Str %t594)
  br label %drop_done239
drop_done239:
  store %T.O_Str %t592, ptr %l8
  store i1 true, ptr %d8
  %t595 = load i1, ptr %d7
  br i1 %t595, label %drop240, label %drop_done241
drop240:
  store i1 false, ptr %d7
  %t596 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t596)
  br label %drop_done241
drop_done241:
  %t597 = load i1, ptr %d0
  br i1 %t597, label %drop242, label %drop_done243
drop242:
  store i1 false, ptr %d0
  %t598 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t598)
  br label %drop_done243
drop_done243:
  %t599 = load %T.O_Str, ptr %l8
  ret %T.O_Str %t599
}
define internal %T.O_Str @snake_fn_wasm_opt_str_lit() {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t600 = load %T.Str, ptr @.str.val.1
  %t601 = insertvalue %T.P_O_Str_0 undef, %T.Str %t600, 0
  %t602 = insertvalue %T.O_Str undef, i64 0, 0
  %t603 = insertvalue %T.O_Str %t602, %T.P_O_Str_0 %t601, 1
  %t604 = load i1, ptr %d0
  br i1 %t604, label %drop244, label %drop_done245
drop244:
  store i1 false, ptr %d0
  %t605 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t605)
  br label %drop_done245
drop_done245:
  store %T.O_Str %t603, ptr %l0
  store i1 true, ptr %d0
  %t606 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t607 = load i1, ptr %d1
  br i1 %t607, label %drop246, label %drop_done247
drop246:
  store i1 false, ptr %d1
  %t608 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t608)
  br label %drop_done247
drop_done247:
  store %T.O_Str %t606, ptr %l1
  store i1 true, ptr %d1
  %t609 = load i1, ptr %d0
  br i1 %t609, label %drop248, label %drop_done249
drop248:
  store i1 false, ptr %d0
  %t610 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t610)
  br label %drop_done249
drop_done249:
  %t611 = load %T.O_Str, ptr %l1
  ret %T.O_Str %t611
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @wasm_add(i64 %arg0, i64 %arg1) "wasm-export-name"="wasm_add" {
entry:
  %t612 = call i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1)
  ret i64 %t612
}
define zeroext i1 @wasm_flag(i1 zeroext %arg0) "wasm-export-name"="wasm_flag" {
entry:
  %t613 = call zeroext i1 @snake_fn_wasm_flag(i1 %arg0)
  ret i1 %t613
}
define %T.CStr @wasm_greet(%T.CStr %arg0) "wasm-export-name"="wasm_greet" {
entry:
  %t614 = extractvalue %T.CStr %arg0, 0
  %t615 = extractvalue %T.CStr %arg0, 1
  %t616 = insertvalue %T.Str undef, ptr %t614, 0
  %t617 = insertvalue %T.Str %t616, i64 %t615, 1
  %t618 = insertvalue %T.Str %t617, i1 false, 2
  %t619 = call %T.Str @snake_fn_wasm_greet(%T.Str %t618)
  %t620 = extractvalue %T.Str %t619, 0
  %t621 = extractvalue %T.Str %t619, 1
  %t622 = extractvalue %T.Str %t619, 2
  br i1 %t622, label %export_owned250, label %export_clone251
export_owned250:
  br label %export_done252
export_clone251:
  %t623 = call ptr @snake_str_clone(ptr %t620, i64 %t621)
  br label %export_done252
export_done252:
  %t624 = phi ptr [ %t620, %export_owned250 ], [ %t623, %export_clone251 ]
  %t625 = insertvalue %T.CStr undef, ptr %t624, 0
  %t626 = insertvalue %T.CStr %t625, i64 %t621, 1
  ret %T.CStr %t626
}
define %T.CStr @wasm_lit() "wasm-export-name"="wasm_lit" {
entry:
  %t627 = call %T.Str @snake_fn_wasm_lit()
  %t628 = extractvalue %T.Str %t627, 0
  %t629 = extractvalue %T.Str %t627, 1
  %t630 = extractvalue %T.Str %t627, 2
  br i1 %t630, label %export_owned253, label %export_clone254
export_owned253:
  br label %export_done255
export_clone254:
  %t631 = call ptr @snake_str_clone(ptr %t628, i64 %t629)
  br label %export_done255
export_done255:
  %t632 = phi ptr [ %t628, %export_owned253 ], [ %t631, %export_clone254 ]
  %t633 = insertvalue %T.CStr undef, ptr %t632, 0
  %t634 = insertvalue %T.CStr %t633, i64 %t629, 1
  ret %T.CStr %t634
}
define zeroext i1 @wasm_eq(%T.CStr %arg0, %T.CStr %arg1) "wasm-export-name"="wasm_eq" {
entry:
  %t635 = extractvalue %T.CStr %arg0, 0
  %t636 = extractvalue %T.CStr %arg0, 1
  %t637 = insertvalue %T.Str undef, ptr %t635, 0
  %t638 = insertvalue %T.Str %t637, i64 %t636, 1
  %t639 = insertvalue %T.Str %t638, i1 false, 2
  %t640 = extractvalue %T.CStr %arg1, 0
  %t641 = extractvalue %T.CStr %arg1, 1
  %t642 = insertvalue %T.Str undef, ptr %t640, 0
  %t643 = insertvalue %T.Str %t642, i64 %t641, 1
  %t644 = insertvalue %T.Str %t643, i1 false, 2
  %t645 = call zeroext i1 @snake_fn_wasm_eq(%T.Str %t639, %T.Str %t644)
  ret i1 %t645
}
define i64 @wasm_overflow(i64 %arg0) "wasm-export-name"="wasm_overflow" {
entry:
  %t646 = call i64 @snake_fn_wasm_overflow(i64 %arg0)
  ret i64 %t646
}
define i64 @wasm_sum(%T.CList %arg0) "wasm-export-name"="wasm_sum" {
entry:
  %t647 = extractvalue %T.CList %arg0, 0
  %t648 = extractvalue %T.CList %arg0, 1
  %t649 = insertvalue %T.L_Int undef, ptr %t647, 0
  %t650 = insertvalue %T.L_Int %t649, i64 %t648, 1
  %t651 = call i64 @snake_fn_wasm_sum(%T.L_Int %t650)
  ret i64 %t651
}
define %T.CList @wasm_twice(%T.CList %arg0) "wasm-export-name"="wasm_twice" {
entry:
  %t652 = extractvalue %T.CList %arg0, 0
  %t653 = extractvalue %T.CList %arg0, 1
  %t654 = insertvalue %T.L_Int undef, ptr %t652, 0
  %t655 = insertvalue %T.L_Int %t654, i64 %t653, 1
  %t656 = call %T.L_Int @snake_fn_wasm_twice(%T.L_Int %t655)
  %t657 = extractvalue %T.L_Int %t656, 0
  %t658 = extractvalue %T.L_Int %t656, 1
  %t659 = insertvalue %T.CList undef, ptr %t657, 0
  %t660 = insertvalue %T.CList %t659, i64 %t658, 1
  ret %T.CList %t660
}
define i64 @wasm_count_true(%T.CList %arg0) "wasm-export-name"="wasm_count_true" {
entry:
  %t661 = extractvalue %T.CList %arg0, 0
  %t662 = extractvalue %T.CList %arg0, 1
  %t663 = insertvalue %T.L_Bool undef, ptr %t661, 0
  %t664 = insertvalue %T.L_Bool %t663, i64 %t662, 1
  %t665 = call i64 @snake_fn_wasm_count_true(%T.L_Bool %t664)
  ret i64 %t665
}
define %T.CList @wasm_invert(%T.CList %arg0) "wasm-export-name"="wasm_invert" {
entry:
  %t666 = extractvalue %T.CList %arg0, 0
  %t667 = extractvalue %T.CList %arg0, 1
  %t668 = insertvalue %T.L_Bool undef, ptr %t666, 0
  %t669 = insertvalue %T.L_Bool %t668, i64 %t667, 1
  %t670 = call %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %t669)
  %t671 = extractvalue %T.L_Bool %t670, 0
  %t672 = extractvalue %T.L_Bool %t670, 1
  %t673 = insertvalue %T.CList undef, ptr %t671, 0
  %t674 = insertvalue %T.CList %t673, i64 %t672, 1
  ret %T.CList %t674
}
define %T.CStr @wasm_join_strs(%T.CList %arg0) "wasm-export-name"="wasm_join_strs" {
entry:
  %t675 = extractvalue %T.CList %arg0, 0
  %t676 = extractvalue %T.CList %arg0, 1
  %t677 = getelementptr %T.Str, ptr null, i64 %t676
  %t678 = ptrtoint ptr %t677 to i64
  %t679 = call ptr @snake_alloc(i64 %t678)
  br label %snake_list_pre256
snake_list_pre256:
  br label %snake_list_loop257
snake_list_loop257:
  %t680 = phi i64 [ 0, %snake_list_pre256 ], [ %t681, %snake_list_merge260 ]
  %t682 = icmp slt i64 %t680, %t676
  br i1 %t682, label %snake_list_body258, label %snake_list_done259
snake_list_body258:
  %t683 = getelementptr %T.CStr, ptr %t675, i64 %t680
  %t684 = load %T.CStr, ptr %t683
  %t685 = extractvalue %T.CStr %t684, 0
  %t686 = extractvalue %T.CStr %t684, 1
  %t687 = insertvalue %T.Str undef, ptr %t685, 0
  %t688 = insertvalue %T.Str %t687, i64 %t686, 1
  %t689 = insertvalue %T.Str %t688, i1 true, 2
  br label %snake_list_merge260
snake_list_merge260:
  %t690 = getelementptr %T.Str, ptr %t679, i64 %t680
  store %T.Str %t689, ptr %t690
  %t681 = add i64 %t680, 1
  br label %snake_list_loop257
snake_list_done259:
  call void @snake_free(ptr %t675)
  %t691 = insertvalue %T.L_Str undef, ptr %t679, 0
  %t692 = insertvalue %T.L_Str %t691, i64 %t676, 1
  %t693 = call %T.Str @snake_fn_wasm_join_strs(%T.L_Str %t692)
  %t694 = extractvalue %T.Str %t693, 0
  %t695 = extractvalue %T.Str %t693, 1
  %t696 = extractvalue %T.Str %t693, 2
  br i1 %t696, label %export_owned261, label %export_clone262
export_owned261:
  br label %export_done263
export_clone262:
  %t697 = call ptr @snake_str_clone(ptr %t694, i64 %t695)
  br label %export_done263
export_done263:
  %t698 = phi ptr [ %t694, %export_owned261 ], [ %t697, %export_clone262 ]
  %t699 = insertvalue %T.CStr undef, ptr %t698, 0
  %t700 = insertvalue %T.CStr %t699, i64 %t695, 1
  ret %T.CStr %t700
}
define %T.CList @wasm_echo_strs(%T.CList %arg0) "wasm-export-name"="wasm_echo_strs" {
entry:
  %t701 = extractvalue %T.CList %arg0, 0
  %t702 = extractvalue %T.CList %arg0, 1
  %t703 = getelementptr %T.Str, ptr null, i64 %t702
  %t704 = ptrtoint ptr %t703 to i64
  %t705 = call ptr @snake_alloc(i64 %t704)
  br label %snake_list_pre264
snake_list_pre264:
  br label %snake_list_loop265
snake_list_loop265:
  %t706 = phi i64 [ 0, %snake_list_pre264 ], [ %t707, %snake_list_merge268 ]
  %t708 = icmp slt i64 %t706, %t702
  br i1 %t708, label %snake_list_body266, label %snake_list_done267
snake_list_body266:
  %t709 = getelementptr %T.CStr, ptr %t701, i64 %t706
  %t710 = load %T.CStr, ptr %t709
  %t711 = extractvalue %T.CStr %t710, 0
  %t712 = extractvalue %T.CStr %t710, 1
  %t713 = insertvalue %T.Str undef, ptr %t711, 0
  %t714 = insertvalue %T.Str %t713, i64 %t712, 1
  %t715 = insertvalue %T.Str %t714, i1 true, 2
  br label %snake_list_merge268
snake_list_merge268:
  %t716 = getelementptr %T.Str, ptr %t705, i64 %t706
  store %T.Str %t715, ptr %t716
  %t707 = add i64 %t706, 1
  br label %snake_list_loop265
snake_list_done267:
  call void @snake_free(ptr %t701)
  %t717 = insertvalue %T.L_Str undef, ptr %t705, 0
  %t718 = insertvalue %T.L_Str %t717, i64 %t702, 1
  %t719 = call %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %t718)
  %t720 = extractvalue %T.L_Str %t719, 0
  %t721 = extractvalue %T.L_Str %t719, 1
  %t722 = getelementptr %T.CStr, ptr null, i64 %t721
  %t723 = ptrtoint ptr %t722 to i64
  %t724 = call ptr @snake_alloc(i64 %t723)
  br label %cabi_list_pre269
cabi_list_pre269:
  br label %cabi_list_loop270
cabi_list_loop270:
  %t725 = phi i64 [ 0, %cabi_list_pre269 ], [ %t726, %cabi_list_merge273 ]
  %t727 = icmp slt i64 %t725, %t721
  br i1 %t727, label %cabi_list_body271, label %cabi_list_done272
cabi_list_body271:
  %t728 = getelementptr %T.Str, ptr %t720, i64 %t725
  %t729 = load %T.Str, ptr %t728
  %t730 = extractvalue %T.Str %t729, 0
  %t731 = extractvalue %T.Str %t729, 1
  %t732 = extractvalue %T.Str %t729, 2
  br i1 %t732, label %cabi_str_owned274, label %cabi_str_clone275
cabi_str_owned274:
  br label %cabi_list_merge273
cabi_str_clone275:
  %t733 = call ptr @snake_str_clone(ptr %t730, i64 %t731)
  br label %cabi_list_merge273
cabi_list_merge273:
  %t734 = phi ptr [ %t730, %cabi_str_owned274 ], [ %t733, %cabi_str_clone275 ]
  %t735 = insertvalue %T.CStr undef, ptr %t734, 0
  %t736 = insertvalue %T.CStr %t735, i64 %t731, 1
  %t737 = getelementptr %T.CStr, ptr %t724, i64 %t725
  store %T.CStr %t736, ptr %t737
  %t726 = add i64 %t725, 1
  br label %cabi_list_loop270
cabi_list_done272:
  call void @snake_free(ptr %t720)
  %t738 = insertvalue %T.CList undef, ptr %t724, 0
  %t739 = insertvalue %T.CList %t738, i64 %t721, 1
  ret %T.CList %t739
}
define %T.CList @wasm_make_strs(%T.CStr %arg0) "wasm-export-name"="wasm_make_strs" {
entry:
  %t740 = extractvalue %T.CStr %arg0, 0
  %t741 = extractvalue %T.CStr %arg0, 1
  %t742 = insertvalue %T.Str undef, ptr %t740, 0
  %t743 = insertvalue %T.Str %t742, i64 %t741, 1
  %t744 = insertvalue %T.Str %t743, i1 false, 2
  %t745 = call %T.L_Str @snake_fn_wasm_make_strs(%T.Str %t744)
  %t746 = extractvalue %T.L_Str %t745, 0
  %t747 = extractvalue %T.L_Str %t745, 1
  %t748 = getelementptr %T.CStr, ptr null, i64 %t747
  %t749 = ptrtoint ptr %t748 to i64
  %t750 = call ptr @snake_alloc(i64 %t749)
  br label %cabi_list_pre276
cabi_list_pre276:
  br label %cabi_list_loop277
cabi_list_loop277:
  %t751 = phi i64 [ 0, %cabi_list_pre276 ], [ %t752, %cabi_list_merge280 ]
  %t753 = icmp slt i64 %t751, %t747
  br i1 %t753, label %cabi_list_body278, label %cabi_list_done279
cabi_list_body278:
  %t754 = getelementptr %T.Str, ptr %t746, i64 %t751
  %t755 = load %T.Str, ptr %t754
  %t756 = extractvalue %T.Str %t755, 0
  %t757 = extractvalue %T.Str %t755, 1
  %t758 = extractvalue %T.Str %t755, 2
  br i1 %t758, label %cabi_str_owned281, label %cabi_str_clone282
cabi_str_owned281:
  br label %cabi_list_merge280
cabi_str_clone282:
  %t759 = call ptr @snake_str_clone(ptr %t756, i64 %t757)
  br label %cabi_list_merge280
cabi_list_merge280:
  %t760 = phi ptr [ %t756, %cabi_str_owned281 ], [ %t759, %cabi_str_clone282 ]
  %t761 = insertvalue %T.CStr undef, ptr %t760, 0
  %t762 = insertvalue %T.CStr %t761, i64 %t757, 1
  %t763 = getelementptr %T.CStr, ptr %t750, i64 %t751
  store %T.CStr %t762, ptr %t763
  %t752 = add i64 %t751, 1
  br label %cabi_list_loop277
cabi_list_done279:
  call void @snake_free(ptr %t746)
  %t764 = insertvalue %T.CList undef, ptr %t750, 0
  %t765 = insertvalue %T.CList %t764, i64 %t747, 1
  ret %T.CList %t765
}
define i64 @wasm_nested_sum(%T.CList %arg0) "wasm-export-name"="wasm_nested_sum" {
entry:
  %t766 = extractvalue %T.CList %arg0, 0
  %t767 = extractvalue %T.CList %arg0, 1
  %t768 = getelementptr %T.L_Int, ptr null, i64 %t767
  %t769 = ptrtoint ptr %t768 to i64
  %t770 = call ptr @snake_alloc(i64 %t769)
  br label %snake_list_pre283
snake_list_pre283:
  br label %snake_list_loop284
snake_list_loop284:
  %t771 = phi i64 [ 0, %snake_list_pre283 ], [ %t772, %snake_list_merge287 ]
  %t773 = icmp slt i64 %t771, %t767
  br i1 %t773, label %snake_list_body285, label %snake_list_done286
snake_list_body285:
  %t774 = getelementptr %T.CList, ptr %t766, i64 %t771
  %t775 = load %T.CList, ptr %t774
  %t776 = extractvalue %T.CList %t775, 0
  %t777 = extractvalue %T.CList %t775, 1
  %t778 = insertvalue %T.L_Int undef, ptr %t776, 0
  %t779 = insertvalue %T.L_Int %t778, i64 %t777, 1
  br label %snake_list_merge287
snake_list_merge287:
  %t780 = getelementptr %T.L_Int, ptr %t770, i64 %t771
  store %T.L_Int %t779, ptr %t780
  %t772 = add i64 %t771, 1
  br label %snake_list_loop284
snake_list_done286:
  call void @snake_free(ptr %t766)
  %t781 = insertvalue %T.L_L_Int undef, ptr %t770, 0
  %t782 = insertvalue %T.L_L_Int %t781, i64 %t767, 1
  %t783 = call i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %t782)
  ret i64 %t783
}
define %T.CList @wasm_nested_make() "wasm-export-name"="wasm_nested_make" {
entry:
  %t784 = call %T.L_L_Int @snake_fn_wasm_nested_make()
  %t785 = extractvalue %T.L_L_Int %t784, 0
  %t786 = extractvalue %T.L_L_Int %t784, 1
  %t787 = getelementptr %T.CList, ptr null, i64 %t786
  %t788 = ptrtoint ptr %t787 to i64
  %t789 = call ptr @snake_alloc(i64 %t788)
  br label %cabi_list_pre288
cabi_list_pre288:
  br label %cabi_list_loop289
cabi_list_loop289:
  %t790 = phi i64 [ 0, %cabi_list_pre288 ], [ %t791, %cabi_list_merge292 ]
  %t792 = icmp slt i64 %t790, %t786
  br i1 %t792, label %cabi_list_body290, label %cabi_list_done291
cabi_list_body290:
  %t793 = getelementptr %T.L_Int, ptr %t785, i64 %t790
  %t794 = load %T.L_Int, ptr %t793
  %t795 = extractvalue %T.L_Int %t794, 0
  %t796 = extractvalue %T.L_Int %t794, 1
  %t797 = insertvalue %T.CList undef, ptr %t795, 0
  %t798 = insertvalue %T.CList %t797, i64 %t796, 1
  br label %cabi_list_merge292
cabi_list_merge292:
  %t799 = getelementptr %T.CList, ptr %t789, i64 %t790
  store %T.CList %t798, ptr %t799
  %t791 = add i64 %t790, 1
  br label %cabi_list_loop289
cabi_list_done291:
  call void @snake_free(ptr %t785)
  %t800 = insertvalue %T.CList undef, ptr %t789, 0
  %t801 = insertvalue %T.CList %t800, i64 %t786, 1
  ret %T.CList %t801
}
define %T.CList @wasm_nested_str_make() "wasm-export-name"="wasm_nested_str_make" {
entry:
  %t802 = call %T.L_L_Str @snake_fn_wasm_nested_str_make()
  %t803 = extractvalue %T.L_L_Str %t802, 0
  %t804 = extractvalue %T.L_L_Str %t802, 1
  %t805 = getelementptr %T.CList, ptr null, i64 %t804
  %t806 = ptrtoint ptr %t805 to i64
  %t807 = call ptr @snake_alloc(i64 %t806)
  br label %cabi_list_pre293
cabi_list_pre293:
  br label %cabi_list_loop294
cabi_list_loop294:
  %t808 = phi i64 [ 0, %cabi_list_pre293 ], [ %t809, %cabi_list_merge297 ]
  %t810 = icmp slt i64 %t808, %t804
  br i1 %t810, label %cabi_list_body295, label %cabi_list_done296
cabi_list_body295:
  %t811 = getelementptr %T.L_Str, ptr %t803, i64 %t808
  %t812 = load %T.L_Str, ptr %t811
  %t813 = extractvalue %T.L_Str %t812, 0
  %t814 = extractvalue %T.L_Str %t812, 1
  %t815 = getelementptr %T.CStr, ptr null, i64 %t814
  %t816 = ptrtoint ptr %t815 to i64
  %t817 = call ptr @snake_alloc(i64 %t816)
  br label %cabi_list_pre298
cabi_list_pre298:
  br label %cabi_list_loop299
cabi_list_loop299:
  %t818 = phi i64 [ 0, %cabi_list_pre298 ], [ %t819, %cabi_list_merge302 ]
  %t820 = icmp slt i64 %t818, %t814
  br i1 %t820, label %cabi_list_body300, label %cabi_list_done301
cabi_list_body300:
  %t821 = getelementptr %T.Str, ptr %t813, i64 %t818
  %t822 = load %T.Str, ptr %t821
  %t823 = extractvalue %T.Str %t822, 0
  %t824 = extractvalue %T.Str %t822, 1
  %t825 = extractvalue %T.Str %t822, 2
  br i1 %t825, label %cabi_str_owned303, label %cabi_str_clone304
cabi_str_owned303:
  br label %cabi_list_merge302
cabi_str_clone304:
  %t826 = call ptr @snake_str_clone(ptr %t823, i64 %t824)
  br label %cabi_list_merge302
cabi_list_merge302:
  %t827 = phi ptr [ %t823, %cabi_str_owned303 ], [ %t826, %cabi_str_clone304 ]
  %t828 = insertvalue %T.CStr undef, ptr %t827, 0
  %t829 = insertvalue %T.CStr %t828, i64 %t824, 1
  %t830 = getelementptr %T.CStr, ptr %t817, i64 %t818
  store %T.CStr %t829, ptr %t830
  %t819 = add i64 %t818, 1
  br label %cabi_list_loop299
cabi_list_done301:
  call void @snake_free(ptr %t813)
  %t831 = insertvalue %T.CList undef, ptr %t817, 0
  %t832 = insertvalue %T.CList %t831, i64 %t814, 1
  br label %cabi_list_merge297
cabi_list_merge297:
  %t833 = getelementptr %T.CList, ptr %t807, i64 %t808
  store %T.CList %t832, ptr %t833
  %t809 = add i64 %t808, 1
  br label %cabi_list_loop294
cabi_list_done296:
  call void @snake_free(ptr %t803)
  %t834 = insertvalue %T.CList undef, ptr %t807, 0
  %t835 = insertvalue %T.CList %t834, i64 %t804, 1
  ret %T.CList %t835
}
define %T.CStr @wasm_nested_str_join(%T.CList %arg0) "wasm-export-name"="wasm_nested_str_join" {
entry:
  %t836 = extractvalue %T.CList %arg0, 0
  %t837 = extractvalue %T.CList %arg0, 1
  %t838 = getelementptr %T.L_Str, ptr null, i64 %t837
  %t839 = ptrtoint ptr %t838 to i64
  %t840 = call ptr @snake_alloc(i64 %t839)
  br label %snake_list_pre305
snake_list_pre305:
  br label %snake_list_loop306
snake_list_loop306:
  %t841 = phi i64 [ 0, %snake_list_pre305 ], [ %t842, %snake_list_merge309 ]
  %t843 = icmp slt i64 %t841, %t837
  br i1 %t843, label %snake_list_body307, label %snake_list_done308
snake_list_body307:
  %t844 = getelementptr %T.CList, ptr %t836, i64 %t841
  %t845 = load %T.CList, ptr %t844
  %t846 = extractvalue %T.CList %t845, 0
  %t847 = extractvalue %T.CList %t845, 1
  %t848 = getelementptr %T.Str, ptr null, i64 %t847
  %t849 = ptrtoint ptr %t848 to i64
  %t850 = call ptr @snake_alloc(i64 %t849)
  br label %snake_list_pre310
snake_list_pre310:
  br label %snake_list_loop311
snake_list_loop311:
  %t851 = phi i64 [ 0, %snake_list_pre310 ], [ %t852, %snake_list_merge314 ]
  %t853 = icmp slt i64 %t851, %t847
  br i1 %t853, label %snake_list_body312, label %snake_list_done313
snake_list_body312:
  %t854 = getelementptr %T.CStr, ptr %t846, i64 %t851
  %t855 = load %T.CStr, ptr %t854
  %t856 = extractvalue %T.CStr %t855, 0
  %t857 = extractvalue %T.CStr %t855, 1
  %t858 = insertvalue %T.Str undef, ptr %t856, 0
  %t859 = insertvalue %T.Str %t858, i64 %t857, 1
  %t860 = insertvalue %T.Str %t859, i1 true, 2
  br label %snake_list_merge314
snake_list_merge314:
  %t861 = getelementptr %T.Str, ptr %t850, i64 %t851
  store %T.Str %t860, ptr %t861
  %t852 = add i64 %t851, 1
  br label %snake_list_loop311
snake_list_done313:
  call void @snake_free(ptr %t846)
  %t862 = insertvalue %T.L_Str undef, ptr %t850, 0
  %t863 = insertvalue %T.L_Str %t862, i64 %t847, 1
  br label %snake_list_merge309
snake_list_merge309:
  %t864 = getelementptr %T.L_Str, ptr %t840, i64 %t841
  store %T.L_Str %t863, ptr %t864
  %t842 = add i64 %t841, 1
  br label %snake_list_loop306
snake_list_done308:
  call void @snake_free(ptr %t836)
  %t865 = insertvalue %T.L_L_Str undef, ptr %t840, 0
  %t866 = insertvalue %T.L_L_Str %t865, i64 %t837, 1
  %t867 = call %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %t866)
  %t868 = extractvalue %T.Str %t867, 0
  %t869 = extractvalue %T.Str %t867, 1
  %t870 = extractvalue %T.Str %t867, 2
  br i1 %t870, label %export_owned315, label %export_clone316
export_owned315:
  br label %export_done317
export_clone316:
  %t871 = call ptr @snake_str_clone(ptr %t868, i64 %t869)
  br label %export_done317
export_done317:
  %t872 = phi ptr [ %t868, %export_owned315 ], [ %t871, %export_clone316 ]
  %t873 = insertvalue %T.CStr undef, ptr %t872, 0
  %t874 = insertvalue %T.CStr %t873, i64 %t869, 1
  ret %T.CStr %t874
}
define %T.COption @wasm_opt_inc(%T.COption %arg0) "wasm-export-name"="wasm_opt_inc" {
entry:
  %t875 = extractvalue %T.COption %arg0, 0
  %t876 = extractvalue %T.COption %arg0, 1
  %t877 = icmp eq i64 %t875, 0
  %t878 = select i1 %t877, i64 0, i64 1
  %t879 = select i1 %t877, i64 %t876, i64 0
  %t880 = insertvalue %T.P_O_Int_0 undef, i64 %t879, 0
  %t881 = insertvalue %T.O_Int undef, i64 %t878, 0
  %t882 = insertvalue %T.O_Int %t881, %T.P_O_Int_0 %t880, 1
  %t883 = call %T.O_Int @snake_fn_wasm_opt_inc(%T.O_Int %t882)
  %t884 = extractvalue %T.O_Int %t883, 0
  %t885 = extractvalue %T.O_Int %t883, 1
  %t886 = extractvalue %T.P_O_Int_0 %t885, 0
  %t887 = icmp eq i64 %t884, 0
  %t888 = select i1 %t887, i64 0, i64 1
  %t889 = select i1 %t887, i64 %t886, i64 0
  %t890 = insertvalue %T.COption undef, i64 %t888, 0
  %t891 = insertvalue %T.COption %t890, i64 %t889, 1
  ret %T.COption %t891
}
define %T.COption @wasm_opt_not(%T.COption %arg0) "wasm-export-name"="wasm_opt_not" {
entry:
  %t892 = extractvalue %T.COption %arg0, 0
  %t893 = extractvalue %T.COption %arg0, 1
  %t894 = icmp eq i64 %t892, 0
  %t895 = select i1 %t894, i64 0, i64 1
  %t896 = select i1 %t894, i64 %t893, i64 0
  %t897 = icmp ne i64 %t896, 0
  %t898 = insertvalue %T.P_O_Bool_0 undef, i1 %t897, 0
  %t899 = insertvalue %T.O_Bool undef, i64 %t895, 0
  %t900 = insertvalue %T.O_Bool %t899, %T.P_O_Bool_0 %t898, 1
  %t901 = call %T.O_Bool @snake_fn_wasm_opt_not(%T.O_Bool %t900)
  %t902 = extractvalue %T.O_Bool %t901, 0
  %t903 = extractvalue %T.O_Bool %t901, 1
  %t904 = extractvalue %T.P_O_Bool_0 %t903, 0
  %t905 = zext i1 %t904 to i64
  %t906 = icmp eq i64 %t902, 0
  %t907 = select i1 %t906, i64 0, i64 1
  %t908 = select i1 %t906, i64 %t905, i64 0
  %t909 = insertvalue %T.COption undef, i64 %t907, 0
  %t910 = insertvalue %T.COption %t909, i64 %t908, 1
  ret %T.COption %t910
}
define i64 @wasm_opt_str_len(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_len" {
entry:
  %t911 = extractvalue %T.COptionStr %arg0, 0
  %t912 = extractvalue %T.COptionStr %arg0, 1
  %t913 = extractvalue %T.CStr %t912, 0
  %t914 = extractvalue %T.CStr %t912, 1
  %t915 = icmp eq i64 %t911, 0
  %t916 = select i1 %t915, i64 0, i64 1
  %t917 = select i1 %t915, ptr %t913, ptr null
  %t918 = select i1 %t915, i64 %t914, i64 0
  %t919 = insertvalue %T.Str undef, ptr %t917, 0
  %t920 = insertvalue %T.Str %t919, i64 %t918, 1
  %t921 = insertvalue %T.Str %t920, i1 %t915, 2
  %t922 = insertvalue %T.P_O_Str_0 undef, %T.Str %t921, 0
  %t923 = insertvalue %T.O_Str undef, i64 %t916, 0
  %t924 = insertvalue %T.O_Str %t923, %T.P_O_Str_0 %t922, 1
  %t925 = call i64 @snake_fn_wasm_opt_str_len(%T.O_Str %t924)
  ret i64 %t925
}
define %T.COptionStr @wasm_opt_str_wrap(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_wrap" {
entry:
  %t926 = extractvalue %T.COptionStr %arg0, 0
  %t927 = extractvalue %T.COptionStr %arg0, 1
  %t928 = extractvalue %T.CStr %t927, 0
  %t929 = extractvalue %T.CStr %t927, 1
  %t930 = icmp eq i64 %t926, 0
  %t931 = select i1 %t930, i64 0, i64 1
  %t932 = select i1 %t930, ptr %t928, ptr null
  %t933 = select i1 %t930, i64 %t929, i64 0
  %t934 = insertvalue %T.Str undef, ptr %t932, 0
  %t935 = insertvalue %T.Str %t934, i64 %t933, 1
  %t936 = insertvalue %T.Str %t935, i1 %t930, 2
  %t937 = insertvalue %T.P_O_Str_0 undef, %T.Str %t936, 0
  %t938 = insertvalue %T.O_Str undef, i64 %t931, 0
  %t939 = insertvalue %T.O_Str %t938, %T.P_O_Str_0 %t937, 1
  %t940 = call %T.O_Str @snake_fn_wasm_opt_str_wrap(%T.O_Str %t939)
  %t941 = extractvalue %T.O_Str %t940, 0
  %t942 = extractvalue %T.O_Str %t940, 1
  %t943 = extractvalue %T.P_O_Str_0 %t942, 0
  %t944 = extractvalue %T.Str %t943, 0
  %t945 = extractvalue %T.Str %t943, 1
  %t946 = extractvalue %T.Str %t943, 2
  %t947 = icmp eq i64 %t941, 0
  br i1 %t947, label %cabi_optstr_some318, label %cabi_optstr_none319
cabi_optstr_some318:
  br i1 %t946, label %cabi_optstr_owned320, label %cabi_optstr_clone321
cabi_optstr_owned320:
  br label %cabi_optstr_merge322
cabi_optstr_clone321:
  %t948 = call ptr @snake_str_clone(ptr %t944, i64 %t945)
  br label %cabi_optstr_merge322
cabi_optstr_none319:
  br label %cabi_optstr_merge322
cabi_optstr_merge322:
  %t949 = phi ptr [ %t944, %cabi_optstr_owned320 ], [ %t948, %cabi_optstr_clone321 ], [ null, %cabi_optstr_none319 ]
  %t950 = select i1 %t947, i64 %t945, i64 0
  %t951 = insertvalue %T.CStr undef, ptr %t949, 0
  %t952 = insertvalue %T.CStr %t951, i64 %t950, 1
  %t953 = select i1 %t947, i64 0, i64 1
  %t954 = insertvalue %T.COptionStr undef, i64 %t953, 0
  %t955 = insertvalue %T.COptionStr %t954, %T.CStr %t952, 1
  ret %T.COptionStr %t955
}
define %T.COptionStr @wasm_opt_str_lit() "wasm-export-name"="wasm_opt_str_lit" {
entry:
  %t956 = call %T.O_Str @snake_fn_wasm_opt_str_lit()
  %t957 = extractvalue %T.O_Str %t956, 0
  %t958 = extractvalue %T.O_Str %t956, 1
  %t959 = extractvalue %T.P_O_Str_0 %t958, 0
  %t960 = extractvalue %T.Str %t959, 0
  %t961 = extractvalue %T.Str %t959, 1
  %t962 = extractvalue %T.Str %t959, 2
  %t963 = icmp eq i64 %t957, 0
  br i1 %t963, label %cabi_optstr_some323, label %cabi_optstr_none324
cabi_optstr_some323:
  br i1 %t962, label %cabi_optstr_owned325, label %cabi_optstr_clone326
cabi_optstr_owned325:
  br label %cabi_optstr_merge327
cabi_optstr_clone326:
  %t964 = call ptr @snake_str_clone(ptr %t960, i64 %t961)
  br label %cabi_optstr_merge327
cabi_optstr_none324:
  br label %cabi_optstr_merge327
cabi_optstr_merge327:
  %t965 = phi ptr [ %t960, %cabi_optstr_owned325 ], [ %t964, %cabi_optstr_clone326 ], [ null, %cabi_optstr_none324 ]
  %t966 = select i1 %t963, i64 %t961, i64 0
  %t967 = insertvalue %T.CStr undef, ptr %t965, 0
  %t968 = insertvalue %T.CStr %t967, i64 %t966, 1
  %t969 = select i1 %t963, i64 0, i64 1
  %t970 = insertvalue %T.COptionStr undef, i64 %t969, 0
  %t971 = insertvalue %T.COptionStr %t970, %T.CStr %t968, 1
  ret %T.COptionStr %t971
}
