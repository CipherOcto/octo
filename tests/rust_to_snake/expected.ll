; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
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

@.trap.0 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:16:23: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:15: runtime error: list index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:19: runtime error: integer overflow in `*`", align 1
@.trap.5 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:26: runtime error: list index out of bounds", align 1
@.trap.6 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:30: runtime error: integer overflow in `*`", align 1
@.trap.7 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:27:18: runtime error: list index out of bounds", align 1
@.trap.8 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:51:17: runtime error: list index out of bounds", align 1
@.trap.9 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:53:23: runtime error: list index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:59:27: runtime error: integer overflow in `+`", align 1
@.trap.11 = private unnamed_addr constant [79 x i8] c"tests/rust_to_snake/a.snake:75:20: runtime error: integer overflow in unary `-`", align 1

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
  call void @snake_abort(ptr @.trap.0, i64 72)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_lib_a_add(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store i64 %arg0, ptr %l0
  %t6 = load i64, ptr %l0
  %t7 = call i64 @snake_fn_helper(i64 %t6)
  store i64 %t7, ptr %l1
  %t8 = load i64, ptr %l1
  %t9 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 10)
  %t10 = extractvalue { i64, i1 } %t9, 0
  %t11 = extractvalue { i64, i1 } %t9, 1
  br i1 %t11, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 72)
  unreachable
ok3:
  store i64 %t10, ptr %l2
  %t12 = load i64, ptr %l2
  store i64 %t12, ptr %l3
  %t13 = load i64, ptr %l3
  ret i64 %t13
}
define internal %T.Str @snake_fn_lib_a_greet(%T.Str %arg0) {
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
  %t14 = load %T.Str, ptr @.str.val.0
  %t15 = load %T.Str, ptr %l0
  %t16 = extractvalue %T.Str %t14, 0
  %t17 = extractvalue %T.Str %t14, 1
  %t18 = extractvalue %T.Str %t15, 0
  %t19 = extractvalue %T.Str %t15, 1
  %t20 = add i64 %t17, %t19
  %t21 = call ptr @snake_str_concat(ptr %t16, i64 %t17, ptr %t18, i64 %t19)
  %t22 = insertvalue %T.Str undef, ptr %t21, 0
  %t23 = insertvalue %T.Str %t22, i64 %t20, 1
  %t24 = insertvalue %T.Str %t23, i1 true, 2
  %t25 = load i1, ptr %d1
  br i1 %t25, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t26 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t26)
  br label %drop_done5
drop_done5:
  store %T.Str %t24, ptr %l1
  store i1 true, ptr %d1
  %t27 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t28 = load i1, ptr %d2
  br i1 %t28, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t29 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t29)
  br label %drop_done7
drop_done7:
  store %T.Str %t27, ptr %l2
  store i1 true, ptr %d2
  %t30 = load i1, ptr %d1
  br i1 %t30, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t31 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t31)
  br label %drop_done9
drop_done9:
  %t32 = load i1, ptr %d0
  br i1 %t32, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t33 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t33)
  br label %drop_done11
drop_done11:
  %t34 = load %T.Str, ptr %l2
  ret %T.Str %t34
}
define internal %T.Str @snake_fn_lib_a_lit() {
entry:
  %l0 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %t35 = load %T.Str, ptr @.str.val.1
  %t36 = load i1, ptr %d0
  br i1 %t36, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t37 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t37)
  br label %drop_done13
drop_done13:
  store %T.Str %t35, ptr %l0
  store i1 true, ptr %d0
  %t38 = load %T.Str, ptr %l0
  ret %T.Str %t38
}
define internal i64 @snake_fn_lib_a_sum(%T.L_Int %arg0) {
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
  %t39 = load %T.L_Int, ptr %l0
  %t40 = extractvalue %T.L_Int %t39, 0
  %t41 = extractvalue %T.L_Int %t39, 1
  store i64 0, ptr %fl0
  br label %forl_cond14
forl_cond14:
  %t42 = load i64, ptr %fl0
  %t43 = icmp slt i64 %t42, %t41
  br i1 %t43, label %forl_body15, label %forl_end17
forl_body15:
  %t44 = getelementptr i64, ptr %t40, i64 %t42
  %t45 = load i64, ptr %t44
  store i64 %t45, ptr %l2
  %t46 = load i64, ptr %l1
  %t47 = load i64, ptr %l2
  %t48 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t46, i64 %t47)
  %t49 = extractvalue { i64, i1 } %t48, 0
  %t50 = extractvalue { i64, i1 } %t48, 1
  br i1 %t50, label %trap18, label %ok19
trap18:
  call void @snake_abort(ptr @.trap.2, i64 73)
  unreachable
ok19:
  store i64 %t49, ptr %l3
  %t51 = load i64, ptr %l3
  store i64 %t51, ptr %l1
  br label %forl_step16
forl_step16:
  %t52 = load i64, ptr %fl0
  %t53 = add i64 %t52, 1
  store i64 %t53, ptr %fl0
  br label %forl_cond14
forl_end17:
  %t54 = load i64, ptr %l1
  store i64 %t54, ptr %l4
  %t55 = load i1, ptr %d0
  br i1 %t55, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d0
  %t56 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t56)
  br label %drop_done21
drop_done21:
  %t57 = load i64, ptr %l4
  ret i64 %t57
}
define internal %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %arg0) {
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
  %t58 = load %T.L_Int, ptr %l0
  %t59 = extractvalue %T.L_Int %t58, 0
  %t60 = extractvalue %T.L_Int %t58, 1
  %t61 = icmp ult i64 0, %t60
  br i1 %t61, label %bounds_ok23, label %bounds_trap22
bounds_trap22:
  call void @snake_abort(ptr @.trap.3, i64 74)
  unreachable
bounds_ok23:
  %t62 = getelementptr i64, ptr %t59, i64 0
  %t63 = load i64, ptr %t62
  store i64 %t63, ptr %l1
  %t64 = load i64, ptr %l1
  %t65 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t64, i64 2)
  %t66 = extractvalue { i64, i1 } %t65, 0
  %t67 = extractvalue { i64, i1 } %t65, 1
  br i1 %t67, label %trap24, label %ok25
trap24:
  call void @snake_abort(ptr @.trap.4, i64 73)
  unreachable
ok25:
  store i64 %t66, ptr %l2
  %t68 = load %T.L_Int, ptr %l0
  %t69 = extractvalue %T.L_Int %t68, 0
  %t70 = extractvalue %T.L_Int %t68, 1
  %t71 = icmp ult i64 1, %t70
  br i1 %t71, label %bounds_ok27, label %bounds_trap26
bounds_trap26:
  call void @snake_abort(ptr @.trap.5, i64 74)
  unreachable
bounds_ok27:
  %t72 = getelementptr i64, ptr %t69, i64 1
  %t73 = load i64, ptr %t72
  store i64 %t73, ptr %l3
  %t74 = load i64, ptr %l3
  %t75 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t74, i64 2)
  %t76 = extractvalue { i64, i1 } %t75, 0
  %t77 = extractvalue { i64, i1 } %t75, 1
  br i1 %t77, label %trap28, label %ok29
trap28:
  call void @snake_abort(ptr @.trap.6, i64 73)
  unreachable
ok29:
  store i64 %t76, ptr %l4
  %t78 = getelementptr i64, ptr null, i64 2
  %t79 = ptrtoint ptr %t78 to i64
  %t80 = call ptr @snake_alloc(i64 %t79)
  %t81 = load i64, ptr %l2
  %t82 = getelementptr i64, ptr %t80, i64 0
  store i64 %t81, ptr %t82
  %t83 = load i64, ptr %l4
  %t84 = getelementptr i64, ptr %t80, i64 1
  store i64 %t83, ptr %t84
  %t85 = insertvalue %T.L_Int undef, ptr %t80, 0
  %t86 = insertvalue %T.L_Int %t85, i64 2, 1
  %t87 = load i1, ptr %d5
  br i1 %t87, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d5
  %t88 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t88)
  br label %drop_done31
drop_done31:
  store %T.L_Int %t86, ptr %l5
  store i1 true, ptr %d5
  %t89 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t90 = load i1, ptr %d6
  br i1 %t90, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d6
  %t91 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t91)
  br label %drop_done33
drop_done33:
  store %T.L_Int %t89, ptr %l6
  store i1 true, ptr %d6
  %t92 = load i1, ptr %d5
  br i1 %t92, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d5
  %t93 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t93)
  br label %drop_done35
drop_done35:
  %t94 = load i1, ptr %d0
  br i1 %t94, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d0
  %t95 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t95)
  br label %drop_done37
drop_done37:
  %t96 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t96
}
define internal %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %arg0) {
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
  %t97 = load %T.Str, ptr @.str.val.2
  %t98 = load i1, ptr %d1
  br i1 %t98, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d1
  %t99 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t99)
  br label %drop_done39
drop_done39:
  store %T.Str %t97, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l3
  %t100 = load %T.L_Str, ptr %l0
  %t101 = extractvalue %T.L_Str %t100, 1
  store i64 %t101, ptr %l4
  %t102 = load i64, ptr %l4
  store i64 %t102, ptr %l5
  %t103 = load i64, ptr %l3
  %t104 = load i64, ptr %l5
  store i64 %t103, ptr %l2
  store i64 %t103, ptr %fl0
  br label %for_cond40
for_cond40:
  %t105 = load i64, ptr %fl0
  %t106 = icmp slt i64 %t105, %t104
  br i1 %t106, label %for_body41, label %for_end43
for_body41:
  store i64 %t105, ptr %l2
  %t107 = load i64, ptr %l2
  %t108 = icmp sgt i64 %t107, 0
  store i1 %t108, ptr %l6
  %t109 = load i1, ptr %l6
  store i1 %t109, ptr %l7
  %t110 = load i1, ptr %l7
  br i1 %t110, label %if_then44, label %if_else45
if_then44:
  %t111 = load %T.Str, ptr @.str.val.3
  %t112 = load %T.Str, ptr %l1
  %t113 = extractvalue %T.Str %t112, 0
  %t114 = extractvalue %T.Str %t112, 1
  %t115 = extractvalue %T.Str %t111, 0
  %t116 = extractvalue %T.Str %t111, 1
  %t117 = add i64 %t114, %t116
  %t118 = call ptr @snake_str_concat(ptr %t113, i64 %t114, ptr %t115, i64 %t116)
  %t119 = insertvalue %T.Str undef, ptr %t118, 0
  %t120 = insertvalue %T.Str %t119, i64 %t117, 1
  %t121 = insertvalue %T.Str %t120, i1 true, 2
  call void @snake_drop_Str(%T.Str %t112)
  store %T.Str %t121, ptr %l1
  br label %if_end46
if_else45:
  br label %if_end46
if_end46:
  %t122 = load %T.L_Str, ptr %l0
  %t123 = extractvalue %T.L_Str %t122, 0
  %t124 = extractvalue %T.L_Str %t122, 1
  %t125 = load i64, ptr %l2
  %t126 = icmp ult i64 %t125, %t124
  br i1 %t126, label %bounds_ok48, label %bounds_trap47
bounds_trap47:
  call void @snake_abort(ptr @.trap.7, i64 74)
  unreachable
bounds_ok48:
  %t127 = getelementptr %T.Str, ptr %t123, i64 %t125
  %t128 = load %T.Str, ptr %t127
  %t129 = call %T.Str @snake_clone_Str(%T.Str %t128)
  %t130 = load i1, ptr %d8
  br i1 %t130, label %drop49, label %drop_done50
drop49:
  store i1 false, ptr %d8
  %t131 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t131)
  br label %drop_done50
drop_done50:
  store %T.Str %t129, ptr %l8
  store i1 true, ptr %d8
  %t132 = load %T.Str, ptr %l8
  %t133 = load %T.Str, ptr %l1
  %t134 = extractvalue %T.Str %t133, 0
  %t135 = extractvalue %T.Str %t133, 1
  %t136 = extractvalue %T.Str %t132, 0
  %t137 = extractvalue %T.Str %t132, 1
  %t138 = add i64 %t135, %t137
  %t139 = call ptr @snake_str_concat(ptr %t134, i64 %t135, ptr %t136, i64 %t137)
  %t140 = insertvalue %T.Str undef, ptr %t139, 0
  %t141 = insertvalue %T.Str %t140, i64 %t138, 1
  %t142 = insertvalue %T.Str %t141, i1 true, 2
  call void @snake_drop_Str(%T.Str %t133)
  store %T.Str %t142, ptr %l1
  %t143 = load i1, ptr %d8
  br i1 %t143, label %drop51, label %drop_done52
drop51:
  store i1 false, ptr %d8
  %t144 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t144)
  br label %drop_done52
drop_done52:
  br label %for_step42
for_step42:
  %t145 = load i64, ptr %fl0
  %t146 = add i64 %t145, 1
  store i64 %t146, ptr %fl0
  br label %for_cond40
for_end43:
  %t147 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t148 = load i1, ptr %d9
  br i1 %t148, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d9
  %t149 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t149)
  br label %drop_done54
drop_done54:
  store %T.Str %t147, ptr %l9
  store i1 true, ptr %d9
  %t150 = load i1, ptr %d1
  br i1 %t150, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d1
  %t151 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t151)
  br label %drop_done56
drop_done56:
  %t152 = load i1, ptr %d0
  br i1 %t152, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d0
  %t153 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t153)
  br label %drop_done58
drop_done58:
  %t154 = load %T.Str, ptr %l9
  ret %T.Str %t154
}
define internal %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t155 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t156 = load i1, ptr %d1
  br i1 %t156, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d1
  %t157 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t157)
  br label %drop_done60
drop_done60:
  store %T.L_Str %t155, ptr %l1
  store i1 true, ptr %d1
  %t158 = load i1, ptr %d0
  br i1 %t158, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d0
  %t159 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t159)
  br label %drop_done62
drop_done62:
  %t160 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t160
}
define internal %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %l3 = alloca %T.L_Str
  %l4 = alloca %T.L_Str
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
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t161 = load %T.Str, ptr %l0
  %t162 = load %T.Str, ptr @.str.val.4
  %t163 = extractvalue %T.Str %t161, 0
  %t164 = extractvalue %T.Str %t161, 1
  %t165 = extractvalue %T.Str %t162, 0
  %t166 = extractvalue %T.Str %t162, 1
  %t167 = add i64 %t164, %t166
  %t168 = call ptr @snake_str_concat(ptr %t163, i64 %t164, ptr %t165, i64 %t166)
  %t169 = insertvalue %T.Str undef, ptr %t168, 0
  %t170 = insertvalue %T.Str %t169, i64 %t167, 1
  %t171 = insertvalue %T.Str %t170, i1 true, 2
  %t172 = load i1, ptr %d2
  br i1 %t172, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d2
  %t173 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t173)
  br label %drop_done64
drop_done64:
  store %T.Str %t171, ptr %l2
  store i1 true, ptr %d2
  %t174 = getelementptr %T.Str, ptr null, i64 3
  %t175 = ptrtoint ptr %t174 to i64
  %t176 = call ptr @snake_alloc(i64 %t175)
  %t177 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t178 = getelementptr %T.Str, ptr %t176, i64 0
  store %T.Str %t177, ptr %t178
  %t179 = load %T.Str, ptr @.str.val.5
  %t180 = getelementptr %T.Str, ptr %t176, i64 1
  store %T.Str %t179, ptr %t180
  %t181 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t182 = getelementptr %T.Str, ptr %t176, i64 2
  store %T.Str %t181, ptr %t182
  %t183 = insertvalue %T.L_Str undef, ptr %t176, 0
  %t184 = insertvalue %T.L_Str %t183, i64 3, 1
  %t185 = load i1, ptr %d3
  br i1 %t185, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d3
  %t186 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t186)
  br label %drop_done66
drop_done66:
  store %T.L_Str %t184, ptr %l3
  store i1 true, ptr %d3
  %t187 = load %T.L_Str, ptr %l3
  store i1 false, ptr %d3
  %t188 = load i1, ptr %d4
  br i1 %t188, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d4
  %t189 = load %T.L_Str, ptr %l4
  call void @snake_drop_L_Str(%T.L_Str %t189)
  br label %drop_done68
drop_done68:
  store %T.L_Str %t187, ptr %l4
  store i1 true, ptr %d4
  %t190 = load i1, ptr %d3
  br i1 %t190, label %drop69, label %drop_done70
drop69:
  store i1 false, ptr %d3
  %t191 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t191)
  br label %drop_done70
drop_done70:
  %t192 = load i1, ptr %d2
  br i1 %t192, label %drop71, label %drop_done72
drop71:
  store i1 false, ptr %d2
  %t193 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t193)
  br label %drop_done72
drop_done72:
  %t194 = load i1, ptr %d1
  br i1 %t194, label %drop73, label %drop_done74
drop73:
  store i1 false, ptr %d1
  %t195 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t195)
  br label %drop_done74
drop_done74:
  %t196 = load i1, ptr %d0
  br i1 %t196, label %drop75, label %drop_done76
drop75:
  store i1 false, ptr %d0
  %t197 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t197)
  br label %drop_done76
drop_done76:
  %t198 = load %T.L_Str, ptr %l4
  ret %T.L_Str %t198
}
define internal %T.L_Str @snake_fn_lib_a_empty_strs() {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t199 = getelementptr %T.Str, ptr null, i64 0
  %t200 = ptrtoint ptr %t199 to i64
  %t201 = call ptr @snake_alloc(i64 %t200)
  %t202 = insertvalue %T.L_Str undef, ptr %t201, 0
  %t203 = insertvalue %T.L_Str %t202, i64 0, 1
  %t204 = load i1, ptr %d0
  br i1 %t204, label %drop77, label %drop_done78
drop77:
  store i1 false, ptr %d0
  %t205 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t205)
  br label %drop_done78
drop_done78:
  store %T.L_Str %t203, ptr %l0
  store i1 true, ptr %d0
  %t206 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t207 = load i1, ptr %d1
  br i1 %t207, label %drop79, label %drop_done80
drop79:
  store i1 false, ptr %d1
  %t208 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t208)
  br label %drop_done80
drop_done80:
  store %T.L_Str %t206, ptr %l1
  store i1 true, ptr %d1
  %t209 = load i1, ptr %d0
  br i1 %t209, label %drop81, label %drop_done82
drop81:
  store i1 false, ptr %d0
  %t210 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t210)
  br label %drop_done82
drop_done82:
  %t211 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t211
}
define internal %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %arg0) {
entry:
  %l0 = alloca %T.L_L_Int
  %l1 = alloca %T.L_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t212 = load %T.L_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t213 = load i1, ptr %d1
  br i1 %t213, label %drop83, label %drop_done84
drop83:
  store i1 false, ptr %d1
  %t214 = load %T.L_L_Int, ptr %l1
  call void @snake_drop_L_L_Int(%T.L_L_Int %t214)
  br label %drop_done84
drop_done84:
  store %T.L_L_Int %t212, ptr %l1
  store i1 true, ptr %d1
  %t215 = load i1, ptr %d0
  br i1 %t215, label %drop85, label %drop_done86
drop85:
  store i1 false, ptr %d0
  %t216 = load %T.L_L_Int, ptr %l0
  call void @snake_drop_L_L_Int(%T.L_L_Int %t216)
  br label %drop_done86
drop_done86:
  %t217 = load %T.L_L_Int, ptr %l1
  ret %T.L_L_Int %t217
}
define internal %T.L_L_Int @snake_fn_lib_a_nested_make() {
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
  %t218 = getelementptr i64, ptr null, i64 2
  %t219 = ptrtoint ptr %t218 to i64
  %t220 = call ptr @snake_alloc(i64 %t219)
  %t221 = getelementptr i64, ptr %t220, i64 0
  store i64 1, ptr %t221
  %t222 = getelementptr i64, ptr %t220, i64 1
  store i64 2, ptr %t222
  %t223 = insertvalue %T.L_Int undef, ptr %t220, 0
  %t224 = insertvalue %T.L_Int %t223, i64 2, 1
  %t225 = load i1, ptr %d0
  br i1 %t225, label %drop87, label %drop_done88
drop87:
  store i1 false, ptr %d0
  %t226 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t226)
  br label %drop_done88
drop_done88:
  store %T.L_Int %t224, ptr %l0
  store i1 true, ptr %d0
  %t227 = getelementptr i64, ptr null, i64 1
  %t228 = ptrtoint ptr %t227 to i64
  %t229 = call ptr @snake_alloc(i64 %t228)
  %t230 = getelementptr i64, ptr %t229, i64 0
  store i64 3, ptr %t230
  %t231 = insertvalue %T.L_Int undef, ptr %t229, 0
  %t232 = insertvalue %T.L_Int %t231, i64 1, 1
  %t233 = load i1, ptr %d1
  br i1 %t233, label %drop89, label %drop_done90
drop89:
  store i1 false, ptr %d1
  %t234 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t234)
  br label %drop_done90
drop_done90:
  store %T.L_Int %t232, ptr %l1
  store i1 true, ptr %d1
  %t235 = getelementptr %T.L_Int, ptr null, i64 2
  %t236 = ptrtoint ptr %t235 to i64
  %t237 = call ptr @snake_alloc(i64 %t236)
  %t238 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t239 = getelementptr %T.L_Int, ptr %t237, i64 0
  store %T.L_Int %t238, ptr %t239
  %t240 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t241 = getelementptr %T.L_Int, ptr %t237, i64 1
  store %T.L_Int %t240, ptr %t241
  %t242 = insertvalue %T.L_L_Int undef, ptr %t237, 0
  %t243 = insertvalue %T.L_L_Int %t242, i64 2, 1
  %t244 = load i1, ptr %d2
  br i1 %t244, label %drop91, label %drop_done92
drop91:
  store i1 false, ptr %d2
  %t245 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t245)
  br label %drop_done92
drop_done92:
  store %T.L_L_Int %t243, ptr %l2
  store i1 true, ptr %d2
  %t246 = load %T.L_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t247 = load i1, ptr %d3
  br i1 %t247, label %drop93, label %drop_done94
drop93:
  store i1 false, ptr %d3
  %t248 = load %T.L_L_Int, ptr %l3
  call void @snake_drop_L_L_Int(%T.L_L_Int %t248)
  br label %drop_done94
drop_done94:
  store %T.L_L_Int %t246, ptr %l3
  store i1 true, ptr %d3
  %t249 = load i1, ptr %d2
  br i1 %t249, label %drop95, label %drop_done96
drop95:
  store i1 false, ptr %d2
  %t250 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t250)
  br label %drop_done96
drop_done96:
  %t251 = load i1, ptr %d1
  br i1 %t251, label %drop97, label %drop_done98
drop97:
  store i1 false, ptr %d1
  %t252 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t252)
  br label %drop_done98
drop_done98:
  %t253 = load i1, ptr %d0
  br i1 %t253, label %drop99, label %drop_done100
drop99:
  store i1 false, ptr %d0
  %t254 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t254)
  br label %drop_done100
drop_done100:
  %t255 = load %T.L_L_Int, ptr %l3
  ret %T.L_L_Int %t255
}
define internal %T.L_L_Str @snake_fn_lib_a_nested_str_make() {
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
  %t256 = getelementptr %T.Str, ptr null, i64 2
  %t257 = ptrtoint ptr %t256 to i64
  %t258 = call ptr @snake_alloc(i64 %t257)
  %t259 = load %T.Str, ptr @.str.val.6
  %t260 = getelementptr %T.Str, ptr %t258, i64 0
  store %T.Str %t259, ptr %t260
  %t261 = load %T.Str, ptr @.str.val.7
  %t262 = getelementptr %T.Str, ptr %t258, i64 1
  store %T.Str %t261, ptr %t262
  %t263 = insertvalue %T.L_Str undef, ptr %t258, 0
  %t264 = insertvalue %T.L_Str %t263, i64 2, 1
  %t265 = load i1, ptr %d0
  br i1 %t265, label %drop101, label %drop_done102
drop101:
  store i1 false, ptr %d0
  %t266 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t266)
  br label %drop_done102
drop_done102:
  store %T.L_Str %t264, ptr %l0
  store i1 true, ptr %d0
  %t267 = getelementptr %T.Str, ptr null, i64 1
  %t268 = ptrtoint ptr %t267 to i64
  %t269 = call ptr @snake_alloc(i64 %t268)
  %t270 = load %T.Str, ptr @.str.val.8
  %t271 = getelementptr %T.Str, ptr %t269, i64 0
  store %T.Str %t270, ptr %t271
  %t272 = insertvalue %T.L_Str undef, ptr %t269, 0
  %t273 = insertvalue %T.L_Str %t272, i64 1, 1
  %t274 = load i1, ptr %d1
  br i1 %t274, label %drop103, label %drop_done104
drop103:
  store i1 false, ptr %d1
  %t275 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t275)
  br label %drop_done104
drop_done104:
  store %T.L_Str %t273, ptr %l1
  store i1 true, ptr %d1
  %t276 = getelementptr %T.L_Str, ptr null, i64 2
  %t277 = ptrtoint ptr %t276 to i64
  %t278 = call ptr @snake_alloc(i64 %t277)
  %t279 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t280 = getelementptr %T.L_Str, ptr %t278, i64 0
  store %T.L_Str %t279, ptr %t280
  %t281 = load %T.L_Str, ptr %l1
  store i1 false, ptr %d1
  %t282 = getelementptr %T.L_Str, ptr %t278, i64 1
  store %T.L_Str %t281, ptr %t282
  %t283 = insertvalue %T.L_L_Str undef, ptr %t278, 0
  %t284 = insertvalue %T.L_L_Str %t283, i64 2, 1
  %t285 = load i1, ptr %d2
  br i1 %t285, label %drop105, label %drop_done106
drop105:
  store i1 false, ptr %d2
  %t286 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t286)
  br label %drop_done106
drop_done106:
  store %T.L_L_Str %t284, ptr %l2
  store i1 true, ptr %d2
  %t287 = load %T.L_L_Str, ptr %l2
  store i1 false, ptr %d2
  %t288 = load i1, ptr %d3
  br i1 %t288, label %drop107, label %drop_done108
drop107:
  store i1 false, ptr %d3
  %t289 = load %T.L_L_Str, ptr %l3
  call void @snake_drop_L_L_Str(%T.L_L_Str %t289)
  br label %drop_done108
drop_done108:
  store %T.L_L_Str %t287, ptr %l3
  store i1 true, ptr %d3
  %t290 = load i1, ptr %d2
  br i1 %t290, label %drop109, label %drop_done110
drop109:
  store i1 false, ptr %d2
  %t291 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t291)
  br label %drop_done110
drop_done110:
  %t292 = load i1, ptr %d1
  br i1 %t292, label %drop111, label %drop_done112
drop111:
  store i1 false, ptr %d1
  %t293 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t293)
  br label %drop_done112
drop_done112:
  %t294 = load i1, ptr %d0
  br i1 %t294, label %drop113, label %drop_done114
drop113:
  store i1 false, ptr %d0
  %t295 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t295)
  br label %drop_done114
drop_done114:
  %t296 = load %T.L_L_Str, ptr %l3
  ret %T.L_L_Str %t296
}
define internal %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %arg0) {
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
  %t297 = load %T.Str, ptr @.str.val.2
  %t298 = load i1, ptr %d1
  br i1 %t298, label %drop115, label %drop_done116
drop115:
  store i1 false, ptr %d1
  %t299 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t299)
  br label %drop_done116
drop_done116:
  store %T.Str %t297, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l5
  %t300 = load %T.L_L_Str, ptr %l0
  %t301 = extractvalue %T.L_L_Str %t300, 1
  store i64 %t301, ptr %l6
  %t302 = load i64, ptr %l6
  store i64 %t302, ptr %l7
  %t303 = load i64, ptr %l5
  %t304 = load i64, ptr %l7
  store i64 %t303, ptr %l2
  store i64 %t303, ptr %fl1
  br label %for_cond117
for_cond117:
  %t305 = load i64, ptr %fl1
  %t306 = icmp slt i64 %t305, %t304
  br i1 %t306, label %for_body118, label %for_end120
for_body118:
  store i64 %t305, ptr %l2
  %t307 = load %T.L_L_Str, ptr %l0
  %t308 = extractvalue %T.L_L_Str %t307, 0
  %t309 = extractvalue %T.L_L_Str %t307, 1
  %t310 = load i64, ptr %l2
  %t311 = icmp ult i64 %t310, %t309
  br i1 %t311, label %bounds_ok122, label %bounds_trap121
bounds_trap121:
  call void @snake_abort(ptr @.trap.8, i64 74)
  unreachable
bounds_ok122:
  %t312 = getelementptr %T.L_Str, ptr %t308, i64 %t310
  %t313 = load %T.L_Str, ptr %t312
  %t314 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %t313)
  %t315 = load i1, ptr %d8
  br i1 %t315, label %drop123, label %drop_done124
drop123:
  store i1 false, ptr %d8
  %t316 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t316)
  br label %drop_done124
drop_done124:
  store %T.L_Str %t314, ptr %l8
  store i1 true, ptr %d8
  %t317 = load %T.L_Str, ptr %l8
  store i1 false, ptr %d8
  %t318 = load i1, ptr %d3
  br i1 %t318, label %drop125, label %drop_done126
drop125:
  store i1 false, ptr %d3
  %t319 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t319)
  br label %drop_done126
drop_done126:
  store %T.L_Str %t317, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t320 = load %T.L_Str, ptr %l3
  %t321 = extractvalue %T.L_Str %t320, 1
  store i64 %t321, ptr %l10
  %t322 = load i64, ptr %l10
  store i64 %t322, ptr %l11
  %t323 = load i64, ptr %l9
  %t324 = load i64, ptr %l11
  store i64 %t323, ptr %l4
  store i64 %t323, ptr %fl0
  br label %for_cond127
for_cond127:
  %t325 = load i64, ptr %fl0
  %t326 = icmp slt i64 %t325, %t324
  br i1 %t326, label %for_body128, label %for_end130
for_body128:
  store i64 %t325, ptr %l4
  %t327 = load %T.L_Str, ptr %l3
  %t328 = extractvalue %T.L_Str %t327, 0
  %t329 = extractvalue %T.L_Str %t327, 1
  %t330 = load i64, ptr %l4
  %t331 = icmp ult i64 %t330, %t329
  br i1 %t331, label %bounds_ok132, label %bounds_trap131
bounds_trap131:
  call void @snake_abort(ptr @.trap.9, i64 74)
  unreachable
bounds_ok132:
  %t332 = getelementptr %T.Str, ptr %t328, i64 %t330
  %t333 = load %T.Str, ptr %t332
  %t334 = call %T.Str @snake_clone_Str(%T.Str %t333)
  %t335 = load i1, ptr %d12
  br i1 %t335, label %drop133, label %drop_done134
drop133:
  store i1 false, ptr %d12
  %t336 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t336)
  br label %drop_done134
drop_done134:
  store %T.Str %t334, ptr %l12
  store i1 true, ptr %d12
  %t337 = load %T.Str, ptr %l12
  %t338 = load %T.Str, ptr %l1
  %t339 = extractvalue %T.Str %t338, 0
  %t340 = extractvalue %T.Str %t338, 1
  %t341 = extractvalue %T.Str %t337, 0
  %t342 = extractvalue %T.Str %t337, 1
  %t343 = add i64 %t340, %t342
  %t344 = call ptr @snake_str_concat(ptr %t339, i64 %t340, ptr %t341, i64 %t342)
  %t345 = insertvalue %T.Str undef, ptr %t344, 0
  %t346 = insertvalue %T.Str %t345, i64 %t343, 1
  %t347 = insertvalue %T.Str %t346, i1 true, 2
  call void @snake_drop_Str(%T.Str %t338)
  store %T.Str %t347, ptr %l1
  %t348 = load i1, ptr %d12
  br i1 %t348, label %drop135, label %drop_done136
drop135:
  store i1 false, ptr %d12
  %t349 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t349)
  br label %drop_done136
drop_done136:
  br label %for_step129
for_step129:
  %t350 = load i64, ptr %fl0
  %t351 = add i64 %t350, 1
  store i64 %t351, ptr %fl0
  br label %for_cond127
for_end130:
  %t352 = load i1, ptr %d8
  br i1 %t352, label %drop137, label %drop_done138
drop137:
  store i1 false, ptr %d8
  %t353 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t353)
  br label %drop_done138
drop_done138:
  %t354 = load i1, ptr %d3
  br i1 %t354, label %drop139, label %drop_done140
drop139:
  store i1 false, ptr %d3
  %t355 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t355)
  br label %drop_done140
drop_done140:
  br label %for_step119
for_step119:
  %t356 = load i64, ptr %fl1
  %t357 = add i64 %t356, 1
  store i64 %t357, ptr %fl1
  br label %for_cond117
for_end120:
  %t358 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t359 = load i1, ptr %d13
  br i1 %t359, label %drop141, label %drop_done142
drop141:
  store i1 false, ptr %d13
  %t360 = load %T.Str, ptr %l13
  call void @snake_drop_Str(%T.Str %t360)
  br label %drop_done142
drop_done142:
  store %T.Str %t358, ptr %l13
  store i1 true, ptr %d13
  %t361 = load i1, ptr %d1
  br i1 %t361, label %drop143, label %drop_done144
drop143:
  store i1 false, ptr %d1
  %t362 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t362)
  br label %drop_done144
drop_done144:
  %t363 = load i1, ptr %d0
  br i1 %t363, label %drop145, label %drop_done146
drop145:
  store i1 false, ptr %d0
  %t364 = load %T.L_L_Str, ptr %l0
  call void @snake_drop_L_L_Str(%T.L_L_Str %t364)
  br label %drop_done146
drop_done146:
  %t365 = load %T.Str, ptr %l13
  ret %T.Str %t365
}
define internal %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %arg0) {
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
  %t366 = load %T.O_Int, ptr %l0
  store %T.O_Int %t366, ptr %l2
  %t367 = load %T.O_Int, ptr %l2
  %t368 = extractvalue %T.O_Int %t367, 0
  %t369 = icmp eq i64 %t368, 0
  br i1 %t369, label %match_arm148, label %match_next149
match_arm148:
  %t370 = extractvalue %T.O_Int %t367, 1
  %t371 = extractvalue %T.P_O_Int_0 %t370, 0
  store i64 %t371, ptr %l1
  %t372 = load i64, ptr %l1
  %t373 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t372, i64 1)
  %t374 = extractvalue { i64, i1 } %t373, 0
  %t375 = extractvalue { i64, i1 } %t373, 1
  br i1 %t375, label %trap150, label %ok151
trap150:
  call void @snake_abort(ptr @.trap.10, i64 73)
  unreachable
ok151:
  store i64 %t374, ptr %l3
  %t376 = load i64, ptr %l3
  %t377 = insertvalue %T.P_O_Int_0 undef, i64 %t376, 0
  %t378 = insertvalue %T.O_Int undef, i64 0, 0
  %t379 = insertvalue %T.O_Int %t378, %T.P_O_Int_0 %t377, 1
  store %T.O_Int %t379, ptr %l4
  %t380 = load %T.O_Int, ptr %l4
  store %T.O_Int %t380, ptr %l5
  %t381 = load %T.O_Int, ptr %l5
  ret %T.O_Int %t381
match_next149:
  br label %match_arm152
match_arm152:
  %t382 = insertvalue %T.O_Int undef, i64 1, 0
  store %T.O_Int %t382, ptr %l6
  %t383 = load %T.O_Int, ptr %l6
  store %T.O_Int %t383, ptr %l7
  %t384 = load %T.O_Int, ptr %l7
  ret %T.O_Int %t384
}
define internal %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %arg0) {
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
  %t385 = load %T.O_Bool, ptr %l0
  store %T.O_Bool %t385, ptr %l2
  %t386 = load %T.O_Bool, ptr %l2
  %t387 = extractvalue %T.O_Bool %t386, 0
  %t388 = icmp eq i64 %t387, 0
  br i1 %t388, label %match_arm154, label %match_next155
match_arm154:
  %t389 = extractvalue %T.O_Bool %t386, 1
  %t390 = extractvalue %T.P_O_Bool_0 %t389, 0
  store i1 %t390, ptr %l1
  %t391 = load i1, ptr %l1
  %t392 = xor i1 %t391, true
  store i1 %t392, ptr %l3
  %t393 = load i1, ptr %l3
  %t394 = insertvalue %T.P_O_Bool_0 undef, i1 %t393, 0
  %t395 = insertvalue %T.O_Bool undef, i64 0, 0
  %t396 = insertvalue %T.O_Bool %t395, %T.P_O_Bool_0 %t394, 1
  store %T.O_Bool %t396, ptr %l4
  %t397 = load %T.O_Bool, ptr %l4
  store %T.O_Bool %t397, ptr %l5
  %t398 = load %T.O_Bool, ptr %l5
  ret %T.O_Bool %t398
match_next155:
  br label %match_arm156
match_arm156:
  %t399 = insertvalue %T.O_Bool undef, i64 1, 0
  store %T.O_Bool %t399, ptr %l6
  %t400 = load %T.O_Bool, ptr %l6
  store %T.O_Bool %t400, ptr %l7
  %t401 = load %T.O_Bool, ptr %l7
  ret %T.O_Bool %t401
}
define internal i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %arg0) {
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
  %t402 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t403 = load i1, ptr %d2
  br i1 %t403, label %drop157, label %drop_done158
drop157:
  store i1 false, ptr %d2
  %t404 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t404)
  br label %drop_done158
drop_done158:
  store %T.O_Str %t402, ptr %l2
  store i1 true, ptr %d2
  %t405 = load %T.O_Str, ptr %l2
  %t406 = extractvalue %T.O_Str %t405, 0
  %t407 = icmp eq i64 %t406, 0
  br i1 %t407, label %match_arm160, label %match_next161
match_arm160:
  %t408 = extractvalue %T.O_Str %t405, 1
  %t409 = extractvalue %T.P_O_Str_0 %t408, 0
  store %T.Str %t409, ptr %l1
  store i1 true, ptr %d1
  %t410 = load %T.Str, ptr %l1
  %t411 = extractvalue %T.Str %t410, 1
  store i64 %t411, ptr %l3
  %t412 = load i64, ptr %l3
  store i64 %t412, ptr %l4
  %t413 = load i1, ptr %d1
  br i1 %t413, label %drop162, label %drop_done163
drop162:
  store i1 false, ptr %d1
  %t414 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t414)
  br label %drop_done163
drop_done163:
  %t415 = load i1, ptr %d0
  br i1 %t415, label %drop164, label %drop_done165
drop164:
  store i1 false, ptr %d0
  %t416 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t416)
  br label %drop_done165
drop_done165:
  %t417 = load i64, ptr %l4
  ret i64 %t417
match_next161:
  br label %match_arm166
match_arm166:
  %t418 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t419 = extractvalue { i64, i1 } %t418, 0
  %t420 = extractvalue { i64, i1 } %t418, 1
  br i1 %t420, label %trap167, label %ok168
trap167:
  call void @snake_abort(ptr @.trap.11, i64 79)
  unreachable
ok168:
  store i64 %t419, ptr %l5
  %t421 = load i64, ptr %l5
  store i64 %t421, ptr %l6
  %t422 = load i1, ptr %d0
  br i1 %t422, label %drop169, label %drop_done170
drop169:
  store i1 false, ptr %d0
  %t423 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t423)
  br label %drop_done170
drop_done170:
  %t424 = load i64, ptr %l6
  ret i64 %t424
}
define internal %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %arg0) {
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
  %t425 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t426 = load i1, ptr %d2
  br i1 %t426, label %drop171, label %drop_done172
drop171:
  store i1 false, ptr %d2
  %t427 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t427)
  br label %drop_done172
drop_done172:
  store %T.O_Str %t425, ptr %l2
  store i1 true, ptr %d2
  %t428 = load %T.O_Str, ptr %l2
  %t429 = extractvalue %T.O_Str %t428, 0
  %t430 = icmp eq i64 %t429, 0
  br i1 %t430, label %match_arm174, label %match_next175
match_arm174:
  %t431 = extractvalue %T.O_Str %t428, 1
  %t432 = extractvalue %T.P_O_Str_0 %t431, 0
  store %T.Str %t432, ptr %l1
  store i1 true, ptr %d1
  %t433 = load %T.Str, ptr @.str.val.9
  %t434 = load %T.Str, ptr %l1
  %t435 = extractvalue %T.Str %t433, 0
  %t436 = extractvalue %T.Str %t433, 1
  %t437 = extractvalue %T.Str %t434, 0
  %t438 = extractvalue %T.Str %t434, 1
  %t439 = add i64 %t436, %t438
  %t440 = call ptr @snake_str_concat(ptr %t435, i64 %t436, ptr %t437, i64 %t438)
  %t441 = insertvalue %T.Str undef, ptr %t440, 0
  %t442 = insertvalue %T.Str %t441, i64 %t439, 1
  %t443 = insertvalue %T.Str %t442, i1 true, 2
  %t444 = load i1, ptr %d3
  br i1 %t444, label %drop176, label %drop_done177
drop176:
  store i1 false, ptr %d3
  %t445 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t445)
  br label %drop_done177
drop_done177:
  store %T.Str %t443, ptr %l3
  store i1 true, ptr %d3
  %t446 = load %T.Str, ptr %l3
  %t447 = load %T.Str, ptr @.str.val.10
  %t448 = extractvalue %T.Str %t446, 0
  %t449 = extractvalue %T.Str %t446, 1
  %t450 = extractvalue %T.Str %t447, 0
  %t451 = extractvalue %T.Str %t447, 1
  %t452 = add i64 %t449, %t451
  %t453 = call ptr @snake_str_concat(ptr %t448, i64 %t449, ptr %t450, i64 %t451)
  %t454 = insertvalue %T.Str undef, ptr %t453, 0
  %t455 = insertvalue %T.Str %t454, i64 %t452, 1
  %t456 = insertvalue %T.Str %t455, i1 true, 2
  %t457 = load i1, ptr %d4
  br i1 %t457, label %drop178, label %drop_done179
drop178:
  store i1 false, ptr %d4
  %t458 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t458)
  br label %drop_done179
drop_done179:
  store %T.Str %t456, ptr %l4
  store i1 true, ptr %d4
  %t459 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t460 = insertvalue %T.P_O_Str_0 undef, %T.Str %t459, 0
  %t461 = insertvalue %T.O_Str undef, i64 0, 0
  %t462 = insertvalue %T.O_Str %t461, %T.P_O_Str_0 %t460, 1
  %t463 = load i1, ptr %d5
  br i1 %t463, label %drop180, label %drop_done181
drop180:
  store i1 false, ptr %d5
  %t464 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t464)
  br label %drop_done181
drop_done181:
  store %T.O_Str %t462, ptr %l5
  store i1 true, ptr %d5
  %t465 = load %T.O_Str, ptr %l5
  store i1 false, ptr %d5
  %t466 = load i1, ptr %d6
  br i1 %t466, label %drop182, label %drop_done183
drop182:
  store i1 false, ptr %d6
  %t467 = load %T.O_Str, ptr %l6
  call void @snake_drop_O_Str(%T.O_Str %t467)
  br label %drop_done183
drop_done183:
  store %T.O_Str %t465, ptr %l6
  store i1 true, ptr %d6
  %t468 = load i1, ptr %d5
  br i1 %t468, label %drop184, label %drop_done185
drop184:
  store i1 false, ptr %d5
  %t469 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t469)
  br label %drop_done185
drop_done185:
  %t470 = load i1, ptr %d4
  br i1 %t470, label %drop186, label %drop_done187
drop186:
  store i1 false, ptr %d4
  %t471 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t471)
  br label %drop_done187
drop_done187:
  %t472 = load i1, ptr %d3
  br i1 %t472, label %drop188, label %drop_done189
drop188:
  store i1 false, ptr %d3
  %t473 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t473)
  br label %drop_done189
drop_done189:
  %t474 = load i1, ptr %d1
  br i1 %t474, label %drop190, label %drop_done191
drop190:
  store i1 false, ptr %d1
  %t475 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t475)
  br label %drop_done191
drop_done191:
  %t476 = load i1, ptr %d0
  br i1 %t476, label %drop192, label %drop_done193
drop192:
  store i1 false, ptr %d0
  %t477 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t477)
  br label %drop_done193
drop_done193:
  %t478 = load %T.O_Str, ptr %l6
  ret %T.O_Str %t478
match_next175:
  br label %match_arm194
match_arm194:
  %t479 = insertvalue %T.O_Str undef, i64 1, 0
  %t480 = load i1, ptr %d7
  br i1 %t480, label %drop195, label %drop_done196
drop195:
  store i1 false, ptr %d7
  %t481 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t481)
  br label %drop_done196
drop_done196:
  store %T.O_Str %t479, ptr %l7
  store i1 true, ptr %d7
  %t482 = load %T.O_Str, ptr %l7
  store i1 false, ptr %d7
  %t483 = load i1, ptr %d8
  br i1 %t483, label %drop197, label %drop_done198
drop197:
  store i1 false, ptr %d8
  %t484 = load %T.O_Str, ptr %l8
  call void @snake_drop_O_Str(%T.O_Str %t484)
  br label %drop_done198
drop_done198:
  store %T.O_Str %t482, ptr %l8
  store i1 true, ptr %d8
  %t485 = load i1, ptr %d7
  br i1 %t485, label %drop199, label %drop_done200
drop199:
  store i1 false, ptr %d7
  %t486 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t486)
  br label %drop_done200
drop_done200:
  %t487 = load i1, ptr %d0
  br i1 %t487, label %drop201, label %drop_done202
drop201:
  store i1 false, ptr %d0
  %t488 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t488)
  br label %drop_done202
drop_done202:
  %t489 = load %T.O_Str, ptr %l8
  ret %T.O_Str %t489
}
define internal %T.O_Str @snake_fn_lib_a_opt_str_lit() {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t490 = load %T.Str, ptr @.str.val.1
  %t491 = insertvalue %T.P_O_Str_0 undef, %T.Str %t490, 0
  %t492 = insertvalue %T.O_Str undef, i64 0, 0
  %t493 = insertvalue %T.O_Str %t492, %T.P_O_Str_0 %t491, 1
  %t494 = load i1, ptr %d0
  br i1 %t494, label %drop203, label %drop_done204
drop203:
  store i1 false, ptr %d0
  %t495 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t495)
  br label %drop_done204
drop_done204:
  store %T.O_Str %t493, ptr %l0
  store i1 true, ptr %d0
  %t496 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t497 = load i1, ptr %d1
  br i1 %t497, label %drop205, label %drop_done206
drop205:
  store i1 false, ptr %d1
  %t498 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t498)
  br label %drop_done206
drop_done206:
  store %T.O_Str %t496, ptr %l1
  store i1 true, ptr %d1
  %t499 = load i1, ptr %d0
  br i1 %t499, label %drop207, label %drop_done208
drop207:
  store i1 false, ptr %d0
  %t500 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t500)
  br label %drop_done208
drop_done208:
  %t501 = load %T.O_Str, ptr %l1
  ret %T.O_Str %t501
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t502 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t502
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t503 = extractvalue %T.CStr %arg0, 0
  %t504 = extractvalue %T.CStr %arg0, 1
  %t505 = insertvalue %T.Str undef, ptr %t503, 0
  %t506 = insertvalue %T.Str %t505, i64 %t504, 1
  %t507 = insertvalue %T.Str %t506, i1 false, 2
  %t508 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t507)
  %t509 = extractvalue %T.Str %t508, 0
  %t510 = extractvalue %T.Str %t508, 1
  %t511 = extractvalue %T.Str %t508, 2
  br i1 %t511, label %export_owned209, label %export_clone210
export_owned209:
  br label %export_done211
export_clone210:
  %t512 = call ptr @snake_str_clone(ptr %t509, i64 %t510)
  br label %export_done211
export_done211:
  %t513 = phi ptr [ %t509, %export_owned209 ], [ %t512, %export_clone210 ]
  %t514 = insertvalue %T.CStr undef, ptr %t513, 0
  %t515 = insertvalue %T.CStr %t514, i64 %t510, 1
  ret %T.CStr %t515
}
define %T.CStr @lib_a_lit() {
entry:
  %t516 = call %T.Str @snake_fn_lib_a_lit()
  %t517 = extractvalue %T.Str %t516, 0
  %t518 = extractvalue %T.Str %t516, 1
  %t519 = extractvalue %T.Str %t516, 2
  br i1 %t519, label %export_owned212, label %export_clone213
export_owned212:
  br label %export_done214
export_clone213:
  %t520 = call ptr @snake_str_clone(ptr %t517, i64 %t518)
  br label %export_done214
export_done214:
  %t521 = phi ptr [ %t517, %export_owned212 ], [ %t520, %export_clone213 ]
  %t522 = insertvalue %T.CStr undef, ptr %t521, 0
  %t523 = insertvalue %T.CStr %t522, i64 %t518, 1
  ret %T.CStr %t523
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t524 = extractvalue %T.CList %arg0, 0
  %t525 = extractvalue %T.CList %arg0, 1
  %t526 = insertvalue %T.L_Int undef, ptr %t524, 0
  %t527 = insertvalue %T.L_Int %t526, i64 %t525, 1
  %t528 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t527)
  ret i64 %t528
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t529 = extractvalue %T.CList %arg0, 0
  %t530 = extractvalue %T.CList %arg0, 1
  %t531 = insertvalue %T.L_Int undef, ptr %t529, 0
  %t532 = insertvalue %T.L_Int %t531, i64 %t530, 1
  %t533 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t532)
  %t534 = extractvalue %T.L_Int %t533, 0
  %t535 = extractvalue %T.L_Int %t533, 1
  %t536 = insertvalue %T.CList undef, ptr %t534, 0
  %t537 = insertvalue %T.CList %t536, i64 %t535, 1
  ret %T.CList %t537
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t538 = extractvalue %T.CList %arg0, 0
  %t539 = extractvalue %T.CList %arg0, 1
  %t540 = getelementptr %T.Str, ptr null, i64 %t539
  %t541 = ptrtoint ptr %t540 to i64
  %t542 = call ptr @snake_alloc(i64 %t541)
  br label %snake_list_pre215
snake_list_pre215:
  br label %snake_list_loop216
snake_list_loop216:
  %t543 = phi i64 [ 0, %snake_list_pre215 ], [ %t544, %snake_list_merge219 ]
  %t545 = icmp slt i64 %t543, %t539
  br i1 %t545, label %snake_list_body217, label %snake_list_done218
snake_list_body217:
  %t546 = getelementptr %T.CStr, ptr %t538, i64 %t543
  %t547 = load %T.CStr, ptr %t546
  %t548 = extractvalue %T.CStr %t547, 0
  %t549 = extractvalue %T.CStr %t547, 1
  %t550 = insertvalue %T.Str undef, ptr %t548, 0
  %t551 = insertvalue %T.Str %t550, i64 %t549, 1
  %t552 = insertvalue %T.Str %t551, i1 true, 2
  br label %snake_list_merge219
snake_list_merge219:
  %t553 = getelementptr %T.Str, ptr %t542, i64 %t543
  store %T.Str %t552, ptr %t553
  %t544 = add i64 %t543, 1
  br label %snake_list_loop216
snake_list_done218:
  call void @snake_free(ptr %t538)
  %t554 = insertvalue %T.L_Str undef, ptr %t542, 0
  %t555 = insertvalue %T.L_Str %t554, i64 %t539, 1
  %t556 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t555)
  %t557 = extractvalue %T.Str %t556, 0
  %t558 = extractvalue %T.Str %t556, 1
  %t559 = extractvalue %T.Str %t556, 2
  br i1 %t559, label %export_owned220, label %export_clone221
export_owned220:
  br label %export_done222
export_clone221:
  %t560 = call ptr @snake_str_clone(ptr %t557, i64 %t558)
  br label %export_done222
export_done222:
  %t561 = phi ptr [ %t557, %export_owned220 ], [ %t560, %export_clone221 ]
  %t562 = insertvalue %T.CStr undef, ptr %t561, 0
  %t563 = insertvalue %T.CStr %t562, i64 %t558, 1
  ret %T.CStr %t563
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t564 = extractvalue %T.CList %arg0, 0
  %t565 = extractvalue %T.CList %arg0, 1
  %t566 = getelementptr %T.Str, ptr null, i64 %t565
  %t567 = ptrtoint ptr %t566 to i64
  %t568 = call ptr @snake_alloc(i64 %t567)
  br label %snake_list_pre223
snake_list_pre223:
  br label %snake_list_loop224
snake_list_loop224:
  %t569 = phi i64 [ 0, %snake_list_pre223 ], [ %t570, %snake_list_merge227 ]
  %t571 = icmp slt i64 %t569, %t565
  br i1 %t571, label %snake_list_body225, label %snake_list_done226
snake_list_body225:
  %t572 = getelementptr %T.CStr, ptr %t564, i64 %t569
  %t573 = load %T.CStr, ptr %t572
  %t574 = extractvalue %T.CStr %t573, 0
  %t575 = extractvalue %T.CStr %t573, 1
  %t576 = insertvalue %T.Str undef, ptr %t574, 0
  %t577 = insertvalue %T.Str %t576, i64 %t575, 1
  %t578 = insertvalue %T.Str %t577, i1 true, 2
  br label %snake_list_merge227
snake_list_merge227:
  %t579 = getelementptr %T.Str, ptr %t568, i64 %t569
  store %T.Str %t578, ptr %t579
  %t570 = add i64 %t569, 1
  br label %snake_list_loop224
snake_list_done226:
  call void @snake_free(ptr %t564)
  %t580 = insertvalue %T.L_Str undef, ptr %t568, 0
  %t581 = insertvalue %T.L_Str %t580, i64 %t565, 1
  %t582 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t581)
  %t583 = extractvalue %T.L_Str %t582, 0
  %t584 = extractvalue %T.L_Str %t582, 1
  %t585 = getelementptr %T.CStr, ptr null, i64 %t584
  %t586 = ptrtoint ptr %t585 to i64
  %t587 = call ptr @snake_alloc(i64 %t586)
  br label %cabi_list_pre228
cabi_list_pre228:
  br label %cabi_list_loop229
cabi_list_loop229:
  %t588 = phi i64 [ 0, %cabi_list_pre228 ], [ %t589, %cabi_list_merge232 ]
  %t590 = icmp slt i64 %t588, %t584
  br i1 %t590, label %cabi_list_body230, label %cabi_list_done231
cabi_list_body230:
  %t591 = getelementptr %T.Str, ptr %t583, i64 %t588
  %t592 = load %T.Str, ptr %t591
  %t593 = extractvalue %T.Str %t592, 0
  %t594 = extractvalue %T.Str %t592, 1
  %t595 = extractvalue %T.Str %t592, 2
  br i1 %t595, label %cabi_str_owned233, label %cabi_str_clone234
cabi_str_owned233:
  br label %cabi_list_merge232
cabi_str_clone234:
  %t596 = call ptr @snake_str_clone(ptr %t593, i64 %t594)
  br label %cabi_list_merge232
cabi_list_merge232:
  %t597 = phi ptr [ %t593, %cabi_str_owned233 ], [ %t596, %cabi_str_clone234 ]
  %t598 = insertvalue %T.CStr undef, ptr %t597, 0
  %t599 = insertvalue %T.CStr %t598, i64 %t594, 1
  %t600 = getelementptr %T.CStr, ptr %t587, i64 %t588
  store %T.CStr %t599, ptr %t600
  %t589 = add i64 %t588, 1
  br label %cabi_list_loop229
cabi_list_done231:
  call void @snake_free(ptr %t583)
  %t601 = insertvalue %T.CList undef, ptr %t587, 0
  %t602 = insertvalue %T.CList %t601, i64 %t584, 1
  ret %T.CList %t602
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t603 = extractvalue %T.CStr %arg0, 0
  %t604 = extractvalue %T.CStr %arg0, 1
  %t605 = insertvalue %T.Str undef, ptr %t603, 0
  %t606 = insertvalue %T.Str %t605, i64 %t604, 1
  %t607 = insertvalue %T.Str %t606, i1 false, 2
  %t608 = extractvalue %T.CStr %arg1, 0
  %t609 = extractvalue %T.CStr %arg1, 1
  %t610 = insertvalue %T.Str undef, ptr %t608, 0
  %t611 = insertvalue %T.Str %t610, i64 %t609, 1
  %t612 = insertvalue %T.Str %t611, i1 false, 2
  %t613 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t607, %T.Str %t612)
  %t614 = extractvalue %T.L_Str %t613, 0
  %t615 = extractvalue %T.L_Str %t613, 1
  %t616 = getelementptr %T.CStr, ptr null, i64 %t615
  %t617 = ptrtoint ptr %t616 to i64
  %t618 = call ptr @snake_alloc(i64 %t617)
  br label %cabi_list_pre235
cabi_list_pre235:
  br label %cabi_list_loop236
cabi_list_loop236:
  %t619 = phi i64 [ 0, %cabi_list_pre235 ], [ %t620, %cabi_list_merge239 ]
  %t621 = icmp slt i64 %t619, %t615
  br i1 %t621, label %cabi_list_body237, label %cabi_list_done238
cabi_list_body237:
  %t622 = getelementptr %T.Str, ptr %t614, i64 %t619
  %t623 = load %T.Str, ptr %t622
  %t624 = extractvalue %T.Str %t623, 0
  %t625 = extractvalue %T.Str %t623, 1
  %t626 = extractvalue %T.Str %t623, 2
  br i1 %t626, label %cabi_str_owned240, label %cabi_str_clone241
cabi_str_owned240:
  br label %cabi_list_merge239
cabi_str_clone241:
  %t627 = call ptr @snake_str_clone(ptr %t624, i64 %t625)
  br label %cabi_list_merge239
cabi_list_merge239:
  %t628 = phi ptr [ %t624, %cabi_str_owned240 ], [ %t627, %cabi_str_clone241 ]
  %t629 = insertvalue %T.CStr undef, ptr %t628, 0
  %t630 = insertvalue %T.CStr %t629, i64 %t625, 1
  %t631 = getelementptr %T.CStr, ptr %t618, i64 %t619
  store %T.CStr %t630, ptr %t631
  %t620 = add i64 %t619, 1
  br label %cabi_list_loop236
cabi_list_done238:
  call void @snake_free(ptr %t614)
  %t632 = insertvalue %T.CList undef, ptr %t618, 0
  %t633 = insertvalue %T.CList %t632, i64 %t615, 1
  ret %T.CList %t633
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t634 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t635 = extractvalue %T.L_Str %t634, 0
  %t636 = extractvalue %T.L_Str %t634, 1
  %t637 = getelementptr %T.CStr, ptr null, i64 %t636
  %t638 = ptrtoint ptr %t637 to i64
  %t639 = call ptr @snake_alloc(i64 %t638)
  br label %cabi_list_pre242
cabi_list_pre242:
  br label %cabi_list_loop243
cabi_list_loop243:
  %t640 = phi i64 [ 0, %cabi_list_pre242 ], [ %t641, %cabi_list_merge246 ]
  %t642 = icmp slt i64 %t640, %t636
  br i1 %t642, label %cabi_list_body244, label %cabi_list_done245
cabi_list_body244:
  %t643 = getelementptr %T.Str, ptr %t635, i64 %t640
  %t644 = load %T.Str, ptr %t643
  %t645 = extractvalue %T.Str %t644, 0
  %t646 = extractvalue %T.Str %t644, 1
  %t647 = extractvalue %T.Str %t644, 2
  br i1 %t647, label %cabi_str_owned247, label %cabi_str_clone248
cabi_str_owned247:
  br label %cabi_list_merge246
cabi_str_clone248:
  %t648 = call ptr @snake_str_clone(ptr %t645, i64 %t646)
  br label %cabi_list_merge246
cabi_list_merge246:
  %t649 = phi ptr [ %t645, %cabi_str_owned247 ], [ %t648, %cabi_str_clone248 ]
  %t650 = insertvalue %T.CStr undef, ptr %t649, 0
  %t651 = insertvalue %T.CStr %t650, i64 %t646, 1
  %t652 = getelementptr %T.CStr, ptr %t639, i64 %t640
  store %T.CStr %t651, ptr %t652
  %t641 = add i64 %t640, 1
  br label %cabi_list_loop243
cabi_list_done245:
  call void @snake_free(ptr %t635)
  %t653 = insertvalue %T.CList undef, ptr %t639, 0
  %t654 = insertvalue %T.CList %t653, i64 %t636, 1
  ret %T.CList %t654
}
define %T.CList @lib_a_nested_echo(%T.CList %arg0) {
entry:
  %t655 = extractvalue %T.CList %arg0, 0
  %t656 = extractvalue %T.CList %arg0, 1
  %t657 = getelementptr %T.L_Int, ptr null, i64 %t656
  %t658 = ptrtoint ptr %t657 to i64
  %t659 = call ptr @snake_alloc(i64 %t658)
  br label %snake_list_pre249
snake_list_pre249:
  br label %snake_list_loop250
snake_list_loop250:
  %t660 = phi i64 [ 0, %snake_list_pre249 ], [ %t661, %snake_list_merge253 ]
  %t662 = icmp slt i64 %t660, %t656
  br i1 %t662, label %snake_list_body251, label %snake_list_done252
snake_list_body251:
  %t663 = getelementptr %T.CList, ptr %t655, i64 %t660
  %t664 = load %T.CList, ptr %t663
  %t665 = extractvalue %T.CList %t664, 0
  %t666 = extractvalue %T.CList %t664, 1
  %t667 = insertvalue %T.L_Int undef, ptr %t665, 0
  %t668 = insertvalue %T.L_Int %t667, i64 %t666, 1
  br label %snake_list_merge253
snake_list_merge253:
  %t669 = getelementptr %T.L_Int, ptr %t659, i64 %t660
  store %T.L_Int %t668, ptr %t669
  %t661 = add i64 %t660, 1
  br label %snake_list_loop250
snake_list_done252:
  call void @snake_free(ptr %t655)
  %t670 = insertvalue %T.L_L_Int undef, ptr %t659, 0
  %t671 = insertvalue %T.L_L_Int %t670, i64 %t656, 1
  %t672 = call %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %t671)
  %t673 = extractvalue %T.L_L_Int %t672, 0
  %t674 = extractvalue %T.L_L_Int %t672, 1
  %t675 = getelementptr %T.CList, ptr null, i64 %t674
  %t676 = ptrtoint ptr %t675 to i64
  %t677 = call ptr @snake_alloc(i64 %t676)
  br label %cabi_list_pre254
cabi_list_pre254:
  br label %cabi_list_loop255
cabi_list_loop255:
  %t678 = phi i64 [ 0, %cabi_list_pre254 ], [ %t679, %cabi_list_merge258 ]
  %t680 = icmp slt i64 %t678, %t674
  br i1 %t680, label %cabi_list_body256, label %cabi_list_done257
cabi_list_body256:
  %t681 = getelementptr %T.L_Int, ptr %t673, i64 %t678
  %t682 = load %T.L_Int, ptr %t681
  %t683 = extractvalue %T.L_Int %t682, 0
  %t684 = extractvalue %T.L_Int %t682, 1
  %t685 = insertvalue %T.CList undef, ptr %t683, 0
  %t686 = insertvalue %T.CList %t685, i64 %t684, 1
  br label %cabi_list_merge258
cabi_list_merge258:
  %t687 = getelementptr %T.CList, ptr %t677, i64 %t678
  store %T.CList %t686, ptr %t687
  %t679 = add i64 %t678, 1
  br label %cabi_list_loop255
cabi_list_done257:
  call void @snake_free(ptr %t673)
  %t688 = insertvalue %T.CList undef, ptr %t677, 0
  %t689 = insertvalue %T.CList %t688, i64 %t674, 1
  ret %T.CList %t689
}
define %T.CList @lib_a_nested_make() {
entry:
  %t690 = call %T.L_L_Int @snake_fn_lib_a_nested_make()
  %t691 = extractvalue %T.L_L_Int %t690, 0
  %t692 = extractvalue %T.L_L_Int %t690, 1
  %t693 = getelementptr %T.CList, ptr null, i64 %t692
  %t694 = ptrtoint ptr %t693 to i64
  %t695 = call ptr @snake_alloc(i64 %t694)
  br label %cabi_list_pre259
cabi_list_pre259:
  br label %cabi_list_loop260
cabi_list_loop260:
  %t696 = phi i64 [ 0, %cabi_list_pre259 ], [ %t697, %cabi_list_merge263 ]
  %t698 = icmp slt i64 %t696, %t692
  br i1 %t698, label %cabi_list_body261, label %cabi_list_done262
cabi_list_body261:
  %t699 = getelementptr %T.L_Int, ptr %t691, i64 %t696
  %t700 = load %T.L_Int, ptr %t699
  %t701 = extractvalue %T.L_Int %t700, 0
  %t702 = extractvalue %T.L_Int %t700, 1
  %t703 = insertvalue %T.CList undef, ptr %t701, 0
  %t704 = insertvalue %T.CList %t703, i64 %t702, 1
  br label %cabi_list_merge263
cabi_list_merge263:
  %t705 = getelementptr %T.CList, ptr %t695, i64 %t696
  store %T.CList %t704, ptr %t705
  %t697 = add i64 %t696, 1
  br label %cabi_list_loop260
cabi_list_done262:
  call void @snake_free(ptr %t691)
  %t706 = insertvalue %T.CList undef, ptr %t695, 0
  %t707 = insertvalue %T.CList %t706, i64 %t692, 1
  ret %T.CList %t707
}
define %T.CList @lib_a_nested_str_make() {
entry:
  %t708 = call %T.L_L_Str @snake_fn_lib_a_nested_str_make()
  %t709 = extractvalue %T.L_L_Str %t708, 0
  %t710 = extractvalue %T.L_L_Str %t708, 1
  %t711 = getelementptr %T.CList, ptr null, i64 %t710
  %t712 = ptrtoint ptr %t711 to i64
  %t713 = call ptr @snake_alloc(i64 %t712)
  br label %cabi_list_pre264
cabi_list_pre264:
  br label %cabi_list_loop265
cabi_list_loop265:
  %t714 = phi i64 [ 0, %cabi_list_pre264 ], [ %t715, %cabi_list_merge268 ]
  %t716 = icmp slt i64 %t714, %t710
  br i1 %t716, label %cabi_list_body266, label %cabi_list_done267
cabi_list_body266:
  %t717 = getelementptr %T.L_Str, ptr %t709, i64 %t714
  %t718 = load %T.L_Str, ptr %t717
  %t719 = extractvalue %T.L_Str %t718, 0
  %t720 = extractvalue %T.L_Str %t718, 1
  %t721 = getelementptr %T.CStr, ptr null, i64 %t720
  %t722 = ptrtoint ptr %t721 to i64
  %t723 = call ptr @snake_alloc(i64 %t722)
  br label %cabi_list_pre269
cabi_list_pre269:
  br label %cabi_list_loop270
cabi_list_loop270:
  %t724 = phi i64 [ 0, %cabi_list_pre269 ], [ %t725, %cabi_list_merge273 ]
  %t726 = icmp slt i64 %t724, %t720
  br i1 %t726, label %cabi_list_body271, label %cabi_list_done272
cabi_list_body271:
  %t727 = getelementptr %T.Str, ptr %t719, i64 %t724
  %t728 = load %T.Str, ptr %t727
  %t729 = extractvalue %T.Str %t728, 0
  %t730 = extractvalue %T.Str %t728, 1
  %t731 = extractvalue %T.Str %t728, 2
  br i1 %t731, label %cabi_str_owned274, label %cabi_str_clone275
cabi_str_owned274:
  br label %cabi_list_merge273
cabi_str_clone275:
  %t732 = call ptr @snake_str_clone(ptr %t729, i64 %t730)
  br label %cabi_list_merge273
cabi_list_merge273:
  %t733 = phi ptr [ %t729, %cabi_str_owned274 ], [ %t732, %cabi_str_clone275 ]
  %t734 = insertvalue %T.CStr undef, ptr %t733, 0
  %t735 = insertvalue %T.CStr %t734, i64 %t730, 1
  %t736 = getelementptr %T.CStr, ptr %t723, i64 %t724
  store %T.CStr %t735, ptr %t736
  %t725 = add i64 %t724, 1
  br label %cabi_list_loop270
cabi_list_done272:
  call void @snake_free(ptr %t719)
  %t737 = insertvalue %T.CList undef, ptr %t723, 0
  %t738 = insertvalue %T.CList %t737, i64 %t720, 1
  br label %cabi_list_merge268
cabi_list_merge268:
  %t739 = getelementptr %T.CList, ptr %t713, i64 %t714
  store %T.CList %t738, ptr %t739
  %t715 = add i64 %t714, 1
  br label %cabi_list_loop265
cabi_list_done267:
  call void @snake_free(ptr %t709)
  %t740 = insertvalue %T.CList undef, ptr %t713, 0
  %t741 = insertvalue %T.CList %t740, i64 %t710, 1
  ret %T.CList %t741
}
define %T.CStr @lib_a_nested_str_join(%T.CList %arg0) {
entry:
  %t742 = extractvalue %T.CList %arg0, 0
  %t743 = extractvalue %T.CList %arg0, 1
  %t744 = getelementptr %T.L_Str, ptr null, i64 %t743
  %t745 = ptrtoint ptr %t744 to i64
  %t746 = call ptr @snake_alloc(i64 %t745)
  br label %snake_list_pre276
snake_list_pre276:
  br label %snake_list_loop277
snake_list_loop277:
  %t747 = phi i64 [ 0, %snake_list_pre276 ], [ %t748, %snake_list_merge280 ]
  %t749 = icmp slt i64 %t747, %t743
  br i1 %t749, label %snake_list_body278, label %snake_list_done279
snake_list_body278:
  %t750 = getelementptr %T.CList, ptr %t742, i64 %t747
  %t751 = load %T.CList, ptr %t750
  %t752 = extractvalue %T.CList %t751, 0
  %t753 = extractvalue %T.CList %t751, 1
  %t754 = getelementptr %T.Str, ptr null, i64 %t753
  %t755 = ptrtoint ptr %t754 to i64
  %t756 = call ptr @snake_alloc(i64 %t755)
  br label %snake_list_pre281
snake_list_pre281:
  br label %snake_list_loop282
snake_list_loop282:
  %t757 = phi i64 [ 0, %snake_list_pre281 ], [ %t758, %snake_list_merge285 ]
  %t759 = icmp slt i64 %t757, %t753
  br i1 %t759, label %snake_list_body283, label %snake_list_done284
snake_list_body283:
  %t760 = getelementptr %T.CStr, ptr %t752, i64 %t757
  %t761 = load %T.CStr, ptr %t760
  %t762 = extractvalue %T.CStr %t761, 0
  %t763 = extractvalue %T.CStr %t761, 1
  %t764 = insertvalue %T.Str undef, ptr %t762, 0
  %t765 = insertvalue %T.Str %t764, i64 %t763, 1
  %t766 = insertvalue %T.Str %t765, i1 true, 2
  br label %snake_list_merge285
snake_list_merge285:
  %t767 = getelementptr %T.Str, ptr %t756, i64 %t757
  store %T.Str %t766, ptr %t767
  %t758 = add i64 %t757, 1
  br label %snake_list_loop282
snake_list_done284:
  call void @snake_free(ptr %t752)
  %t768 = insertvalue %T.L_Str undef, ptr %t756, 0
  %t769 = insertvalue %T.L_Str %t768, i64 %t753, 1
  br label %snake_list_merge280
snake_list_merge280:
  %t770 = getelementptr %T.L_Str, ptr %t746, i64 %t747
  store %T.L_Str %t769, ptr %t770
  %t748 = add i64 %t747, 1
  br label %snake_list_loop277
snake_list_done279:
  call void @snake_free(ptr %t742)
  %t771 = insertvalue %T.L_L_Str undef, ptr %t746, 0
  %t772 = insertvalue %T.L_L_Str %t771, i64 %t743, 1
  %t773 = call %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %t772)
  %t774 = extractvalue %T.Str %t773, 0
  %t775 = extractvalue %T.Str %t773, 1
  %t776 = extractvalue %T.Str %t773, 2
  br i1 %t776, label %export_owned286, label %export_clone287
export_owned286:
  br label %export_done288
export_clone287:
  %t777 = call ptr @snake_str_clone(ptr %t774, i64 %t775)
  br label %export_done288
export_done288:
  %t778 = phi ptr [ %t774, %export_owned286 ], [ %t777, %export_clone287 ]
  %t779 = insertvalue %T.CStr undef, ptr %t778, 0
  %t780 = insertvalue %T.CStr %t779, i64 %t775, 1
  ret %T.CStr %t780
}
define %T.COption @lib_a_opt_inc(%T.COption %arg0) {
entry:
  %t781 = extractvalue %T.COption %arg0, 0
  %t782 = extractvalue %T.COption %arg0, 1
  %t783 = icmp eq i64 %t781, 0
  %t784 = select i1 %t783, i64 0, i64 1
  %t785 = select i1 %t783, i64 %t782, i64 0
  %t786 = insertvalue %T.P_O_Int_0 undef, i64 %t785, 0
  %t787 = insertvalue %T.O_Int undef, i64 %t784, 0
  %t788 = insertvalue %T.O_Int %t787, %T.P_O_Int_0 %t786, 1
  %t789 = call %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %t788)
  %t790 = extractvalue %T.O_Int %t789, 0
  %t791 = extractvalue %T.O_Int %t789, 1
  %t792 = extractvalue %T.P_O_Int_0 %t791, 0
  %t793 = icmp eq i64 %t790, 0
  %t794 = select i1 %t793, i64 0, i64 1
  %t795 = select i1 %t793, i64 %t792, i64 0
  %t796 = insertvalue %T.COption undef, i64 %t794, 0
  %t797 = insertvalue %T.COption %t796, i64 %t795, 1
  ret %T.COption %t797
}
define %T.COption @lib_a_opt_not(%T.COption %arg0) {
entry:
  %t798 = extractvalue %T.COption %arg0, 0
  %t799 = extractvalue %T.COption %arg0, 1
  %t800 = icmp eq i64 %t798, 0
  %t801 = select i1 %t800, i64 0, i64 1
  %t802 = select i1 %t800, i64 %t799, i64 0
  %t803 = icmp ne i64 %t802, 0
  %t804 = insertvalue %T.P_O_Bool_0 undef, i1 %t803, 0
  %t805 = insertvalue %T.O_Bool undef, i64 %t801, 0
  %t806 = insertvalue %T.O_Bool %t805, %T.P_O_Bool_0 %t804, 1
  %t807 = call %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %t806)
  %t808 = extractvalue %T.O_Bool %t807, 0
  %t809 = extractvalue %T.O_Bool %t807, 1
  %t810 = extractvalue %T.P_O_Bool_0 %t809, 0
  %t811 = zext i1 %t810 to i64
  %t812 = icmp eq i64 %t808, 0
  %t813 = select i1 %t812, i64 0, i64 1
  %t814 = select i1 %t812, i64 %t811, i64 0
  %t815 = insertvalue %T.COption undef, i64 %t813, 0
  %t816 = insertvalue %T.COption %t815, i64 %t814, 1
  ret %T.COption %t816
}
define i64 @lib_a_opt_str_len(ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t817 = load %T.COptionStr, ptr %arg0
  %t818 = extractvalue %T.COptionStr %t817, 0
  %t819 = extractvalue %T.COptionStr %t817, 1
  %t820 = extractvalue %T.CStr %t819, 0
  %t821 = extractvalue %T.CStr %t819, 1
  %t822 = icmp eq i64 %t818, 0
  %t823 = select i1 %t822, i64 0, i64 1
  %t824 = select i1 %t822, ptr %t820, ptr null
  %t825 = select i1 %t822, i64 %t821, i64 0
  %t826 = insertvalue %T.Str undef, ptr %t824, 0
  %t827 = insertvalue %T.Str %t826, i64 %t825, 1
  %t828 = insertvalue %T.Str %t827, i1 %t822, 2
  %t829 = insertvalue %T.P_O_Str_0 undef, %T.Str %t828, 0
  %t830 = insertvalue %T.O_Str undef, i64 %t823, 0
  %t831 = insertvalue %T.O_Str %t830, %T.P_O_Str_0 %t829, 1
  %t832 = call i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %t831)
  ret i64 %t832
}
define void @lib_a_opt_str_wrap(ptr sret(%T.COptionStr) align 8 %sret, ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t833 = load %T.COptionStr, ptr %arg0
  %t834 = extractvalue %T.COptionStr %t833, 0
  %t835 = extractvalue %T.COptionStr %t833, 1
  %t836 = extractvalue %T.CStr %t835, 0
  %t837 = extractvalue %T.CStr %t835, 1
  %t838 = icmp eq i64 %t834, 0
  %t839 = select i1 %t838, i64 0, i64 1
  %t840 = select i1 %t838, ptr %t836, ptr null
  %t841 = select i1 %t838, i64 %t837, i64 0
  %t842 = insertvalue %T.Str undef, ptr %t840, 0
  %t843 = insertvalue %T.Str %t842, i64 %t841, 1
  %t844 = insertvalue %T.Str %t843, i1 %t838, 2
  %t845 = insertvalue %T.P_O_Str_0 undef, %T.Str %t844, 0
  %t846 = insertvalue %T.O_Str undef, i64 %t839, 0
  %t847 = insertvalue %T.O_Str %t846, %T.P_O_Str_0 %t845, 1
  %t848 = call %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %t847)
  %t849 = extractvalue %T.O_Str %t848, 0
  %t850 = extractvalue %T.O_Str %t848, 1
  %t851 = extractvalue %T.P_O_Str_0 %t850, 0
  %t852 = extractvalue %T.Str %t851, 0
  %t853 = extractvalue %T.Str %t851, 1
  %t854 = extractvalue %T.Str %t851, 2
  %t855 = icmp eq i64 %t849, 0
  br i1 %t855, label %cabi_optstr_some289, label %cabi_optstr_none290
cabi_optstr_some289:
  br i1 %t854, label %cabi_optstr_owned291, label %cabi_optstr_clone292
cabi_optstr_owned291:
  br label %cabi_optstr_merge293
cabi_optstr_clone292:
  %t856 = call ptr @snake_str_clone(ptr %t852, i64 %t853)
  br label %cabi_optstr_merge293
cabi_optstr_none290:
  br label %cabi_optstr_merge293
cabi_optstr_merge293:
  %t857 = phi ptr [ %t852, %cabi_optstr_owned291 ], [ %t856, %cabi_optstr_clone292 ], [ null, %cabi_optstr_none290 ]
  %t858 = select i1 %t855, i64 %t853, i64 0
  %t859 = insertvalue %T.CStr undef, ptr %t857, 0
  %t860 = insertvalue %T.CStr %t859, i64 %t858, 1
  %t861 = select i1 %t855, i64 0, i64 1
  %t862 = insertvalue %T.COptionStr undef, i64 %t861, 0
  %t863 = insertvalue %T.COptionStr %t862, %T.CStr %t860, 1
  store %T.COptionStr %t863, ptr %sret
  ret void
}
define void @lib_a_opt_str_lit(ptr sret(%T.COptionStr) align 8 %sret) {
entry:
  %t864 = call %T.O_Str @snake_fn_lib_a_opt_str_lit()
  %t865 = extractvalue %T.O_Str %t864, 0
  %t866 = extractvalue %T.O_Str %t864, 1
  %t867 = extractvalue %T.P_O_Str_0 %t866, 0
  %t868 = extractvalue %T.Str %t867, 0
  %t869 = extractvalue %T.Str %t867, 1
  %t870 = extractvalue %T.Str %t867, 2
  %t871 = icmp eq i64 %t865, 0
  br i1 %t871, label %cabi_optstr_some294, label %cabi_optstr_none295
cabi_optstr_some294:
  br i1 %t870, label %cabi_optstr_owned296, label %cabi_optstr_clone297
cabi_optstr_owned296:
  br label %cabi_optstr_merge298
cabi_optstr_clone297:
  %t872 = call ptr @snake_str_clone(ptr %t868, i64 %t869)
  br label %cabi_optstr_merge298
cabi_optstr_none295:
  br label %cabi_optstr_merge298
cabi_optstr_merge298:
  %t873 = phi ptr [ %t868, %cabi_optstr_owned296 ], [ %t872, %cabi_optstr_clone297 ], [ null, %cabi_optstr_none295 ]
  %t874 = select i1 %t871, i64 %t869, i64 0
  %t875 = insertvalue %T.CStr undef, ptr %t873, 0
  %t876 = insertvalue %T.CStr %t875, i64 %t874, 1
  %t877 = select i1 %t871, i64 0, i64 1
  %t878 = insertvalue %T.COptionStr undef, i64 %t877, 0
  %t879 = insertvalue %T.COptionStr %t878, %T.CStr %t876, 1
  store %T.COptionStr %t879, ptr %sret
  ret void
}
