; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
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
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t402 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t402
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t403 = extractvalue %T.CStr %arg0, 0
  %t404 = extractvalue %T.CStr %arg0, 1
  %t405 = insertvalue %T.Str undef, ptr %t403, 0
  %t406 = insertvalue %T.Str %t405, i64 %t404, 1
  %t407 = insertvalue %T.Str %t406, i1 false, 2
  %t408 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t407)
  %t409 = extractvalue %T.Str %t408, 0
  %t410 = extractvalue %T.Str %t408, 1
  %t411 = extractvalue %T.Str %t408, 2
  br i1 %t411, label %export_owned157, label %export_clone158
export_owned157:
  br label %export_done159
export_clone158:
  %t412 = call ptr @snake_str_clone(ptr %t409, i64 %t410)
  br label %export_done159
export_done159:
  %t413 = phi ptr [ %t409, %export_owned157 ], [ %t412, %export_clone158 ]
  %t414 = insertvalue %T.CStr undef, ptr %t413, 0
  %t415 = insertvalue %T.CStr %t414, i64 %t410, 1
  ret %T.CStr %t415
}
define %T.CStr @lib_a_lit() {
entry:
  %t416 = call %T.Str @snake_fn_lib_a_lit()
  %t417 = extractvalue %T.Str %t416, 0
  %t418 = extractvalue %T.Str %t416, 1
  %t419 = extractvalue %T.Str %t416, 2
  br i1 %t419, label %export_owned160, label %export_clone161
export_owned160:
  br label %export_done162
export_clone161:
  %t420 = call ptr @snake_str_clone(ptr %t417, i64 %t418)
  br label %export_done162
export_done162:
  %t421 = phi ptr [ %t417, %export_owned160 ], [ %t420, %export_clone161 ]
  %t422 = insertvalue %T.CStr undef, ptr %t421, 0
  %t423 = insertvalue %T.CStr %t422, i64 %t418, 1
  ret %T.CStr %t423
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t424 = extractvalue %T.CList %arg0, 0
  %t425 = extractvalue %T.CList %arg0, 1
  %t426 = insertvalue %T.L_Int undef, ptr %t424, 0
  %t427 = insertvalue %T.L_Int %t426, i64 %t425, 1
  %t428 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t427)
  ret i64 %t428
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t429 = extractvalue %T.CList %arg0, 0
  %t430 = extractvalue %T.CList %arg0, 1
  %t431 = insertvalue %T.L_Int undef, ptr %t429, 0
  %t432 = insertvalue %T.L_Int %t431, i64 %t430, 1
  %t433 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t432)
  %t434 = extractvalue %T.L_Int %t433, 0
  %t435 = extractvalue %T.L_Int %t433, 1
  %t436 = insertvalue %T.CList undef, ptr %t434, 0
  %t437 = insertvalue %T.CList %t436, i64 %t435, 1
  ret %T.CList %t437
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t438 = extractvalue %T.CList %arg0, 0
  %t439 = extractvalue %T.CList %arg0, 1
  %t440 = getelementptr %T.Str, ptr null, i64 %t439
  %t441 = ptrtoint ptr %t440 to i64
  %t442 = call ptr @snake_alloc(i64 %t441)
  br label %snake_list_pre163
snake_list_pre163:
  br label %snake_list_loop164
snake_list_loop164:
  %t443 = phi i64 [ 0, %snake_list_pre163 ], [ %t444, %snake_list_merge167 ]
  %t445 = icmp slt i64 %t443, %t439
  br i1 %t445, label %snake_list_body165, label %snake_list_done166
snake_list_body165:
  %t446 = getelementptr %T.CStr, ptr %t438, i64 %t443
  %t447 = load %T.CStr, ptr %t446
  %t448 = extractvalue %T.CStr %t447, 0
  %t449 = extractvalue %T.CStr %t447, 1
  %t450 = insertvalue %T.Str undef, ptr %t448, 0
  %t451 = insertvalue %T.Str %t450, i64 %t449, 1
  %t452 = insertvalue %T.Str %t451, i1 true, 2
  br label %snake_list_merge167
snake_list_merge167:
  %t453 = getelementptr %T.Str, ptr %t442, i64 %t443
  store %T.Str %t452, ptr %t453
  %t444 = add i64 %t443, 1
  br label %snake_list_loop164
snake_list_done166:
  call void @snake_free(ptr %t438)
  %t454 = insertvalue %T.L_Str undef, ptr %t442, 0
  %t455 = insertvalue %T.L_Str %t454, i64 %t439, 1
  %t456 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t455)
  %t457 = extractvalue %T.Str %t456, 0
  %t458 = extractvalue %T.Str %t456, 1
  %t459 = extractvalue %T.Str %t456, 2
  br i1 %t459, label %export_owned168, label %export_clone169
export_owned168:
  br label %export_done170
export_clone169:
  %t460 = call ptr @snake_str_clone(ptr %t457, i64 %t458)
  br label %export_done170
export_done170:
  %t461 = phi ptr [ %t457, %export_owned168 ], [ %t460, %export_clone169 ]
  %t462 = insertvalue %T.CStr undef, ptr %t461, 0
  %t463 = insertvalue %T.CStr %t462, i64 %t458, 1
  ret %T.CStr %t463
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t464 = extractvalue %T.CList %arg0, 0
  %t465 = extractvalue %T.CList %arg0, 1
  %t466 = getelementptr %T.Str, ptr null, i64 %t465
  %t467 = ptrtoint ptr %t466 to i64
  %t468 = call ptr @snake_alloc(i64 %t467)
  br label %snake_list_pre171
snake_list_pre171:
  br label %snake_list_loop172
snake_list_loop172:
  %t469 = phi i64 [ 0, %snake_list_pre171 ], [ %t470, %snake_list_merge175 ]
  %t471 = icmp slt i64 %t469, %t465
  br i1 %t471, label %snake_list_body173, label %snake_list_done174
snake_list_body173:
  %t472 = getelementptr %T.CStr, ptr %t464, i64 %t469
  %t473 = load %T.CStr, ptr %t472
  %t474 = extractvalue %T.CStr %t473, 0
  %t475 = extractvalue %T.CStr %t473, 1
  %t476 = insertvalue %T.Str undef, ptr %t474, 0
  %t477 = insertvalue %T.Str %t476, i64 %t475, 1
  %t478 = insertvalue %T.Str %t477, i1 true, 2
  br label %snake_list_merge175
snake_list_merge175:
  %t479 = getelementptr %T.Str, ptr %t468, i64 %t469
  store %T.Str %t478, ptr %t479
  %t470 = add i64 %t469, 1
  br label %snake_list_loop172
snake_list_done174:
  call void @snake_free(ptr %t464)
  %t480 = insertvalue %T.L_Str undef, ptr %t468, 0
  %t481 = insertvalue %T.L_Str %t480, i64 %t465, 1
  %t482 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t481)
  %t483 = extractvalue %T.L_Str %t482, 0
  %t484 = extractvalue %T.L_Str %t482, 1
  %t485 = getelementptr %T.CStr, ptr null, i64 %t484
  %t486 = ptrtoint ptr %t485 to i64
  %t487 = call ptr @snake_alloc(i64 %t486)
  br label %cabi_list_pre176
cabi_list_pre176:
  br label %cabi_list_loop177
cabi_list_loop177:
  %t488 = phi i64 [ 0, %cabi_list_pre176 ], [ %t489, %cabi_list_merge180 ]
  %t490 = icmp slt i64 %t488, %t484
  br i1 %t490, label %cabi_list_body178, label %cabi_list_done179
cabi_list_body178:
  %t491 = getelementptr %T.Str, ptr %t483, i64 %t488
  %t492 = load %T.Str, ptr %t491
  %t493 = extractvalue %T.Str %t492, 0
  %t494 = extractvalue %T.Str %t492, 1
  %t495 = extractvalue %T.Str %t492, 2
  br i1 %t495, label %cabi_str_owned181, label %cabi_str_clone182
cabi_str_owned181:
  br label %cabi_list_merge180
cabi_str_clone182:
  %t496 = call ptr @snake_str_clone(ptr %t493, i64 %t494)
  br label %cabi_list_merge180
cabi_list_merge180:
  %t497 = phi ptr [ %t493, %cabi_str_owned181 ], [ %t496, %cabi_str_clone182 ]
  %t498 = insertvalue %T.CStr undef, ptr %t497, 0
  %t499 = insertvalue %T.CStr %t498, i64 %t494, 1
  %t500 = getelementptr %T.CStr, ptr %t487, i64 %t488
  store %T.CStr %t499, ptr %t500
  %t489 = add i64 %t488, 1
  br label %cabi_list_loop177
cabi_list_done179:
  call void @snake_free(ptr %t483)
  %t501 = insertvalue %T.CList undef, ptr %t487, 0
  %t502 = insertvalue %T.CList %t501, i64 %t484, 1
  ret %T.CList %t502
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t503 = extractvalue %T.CStr %arg0, 0
  %t504 = extractvalue %T.CStr %arg0, 1
  %t505 = insertvalue %T.Str undef, ptr %t503, 0
  %t506 = insertvalue %T.Str %t505, i64 %t504, 1
  %t507 = insertvalue %T.Str %t506, i1 false, 2
  %t508 = extractvalue %T.CStr %arg1, 0
  %t509 = extractvalue %T.CStr %arg1, 1
  %t510 = insertvalue %T.Str undef, ptr %t508, 0
  %t511 = insertvalue %T.Str %t510, i64 %t509, 1
  %t512 = insertvalue %T.Str %t511, i1 false, 2
  %t513 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t507, %T.Str %t512)
  %t514 = extractvalue %T.L_Str %t513, 0
  %t515 = extractvalue %T.L_Str %t513, 1
  %t516 = getelementptr %T.CStr, ptr null, i64 %t515
  %t517 = ptrtoint ptr %t516 to i64
  %t518 = call ptr @snake_alloc(i64 %t517)
  br label %cabi_list_pre183
cabi_list_pre183:
  br label %cabi_list_loop184
cabi_list_loop184:
  %t519 = phi i64 [ 0, %cabi_list_pre183 ], [ %t520, %cabi_list_merge187 ]
  %t521 = icmp slt i64 %t519, %t515
  br i1 %t521, label %cabi_list_body185, label %cabi_list_done186
cabi_list_body185:
  %t522 = getelementptr %T.Str, ptr %t514, i64 %t519
  %t523 = load %T.Str, ptr %t522
  %t524 = extractvalue %T.Str %t523, 0
  %t525 = extractvalue %T.Str %t523, 1
  %t526 = extractvalue %T.Str %t523, 2
  br i1 %t526, label %cabi_str_owned188, label %cabi_str_clone189
cabi_str_owned188:
  br label %cabi_list_merge187
cabi_str_clone189:
  %t527 = call ptr @snake_str_clone(ptr %t524, i64 %t525)
  br label %cabi_list_merge187
cabi_list_merge187:
  %t528 = phi ptr [ %t524, %cabi_str_owned188 ], [ %t527, %cabi_str_clone189 ]
  %t529 = insertvalue %T.CStr undef, ptr %t528, 0
  %t530 = insertvalue %T.CStr %t529, i64 %t525, 1
  %t531 = getelementptr %T.CStr, ptr %t518, i64 %t519
  store %T.CStr %t530, ptr %t531
  %t520 = add i64 %t519, 1
  br label %cabi_list_loop184
cabi_list_done186:
  call void @snake_free(ptr %t514)
  %t532 = insertvalue %T.CList undef, ptr %t518, 0
  %t533 = insertvalue %T.CList %t532, i64 %t515, 1
  ret %T.CList %t533
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t534 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t535 = extractvalue %T.L_Str %t534, 0
  %t536 = extractvalue %T.L_Str %t534, 1
  %t537 = getelementptr %T.CStr, ptr null, i64 %t536
  %t538 = ptrtoint ptr %t537 to i64
  %t539 = call ptr @snake_alloc(i64 %t538)
  br label %cabi_list_pre190
cabi_list_pre190:
  br label %cabi_list_loop191
cabi_list_loop191:
  %t540 = phi i64 [ 0, %cabi_list_pre190 ], [ %t541, %cabi_list_merge194 ]
  %t542 = icmp slt i64 %t540, %t536
  br i1 %t542, label %cabi_list_body192, label %cabi_list_done193
cabi_list_body192:
  %t543 = getelementptr %T.Str, ptr %t535, i64 %t540
  %t544 = load %T.Str, ptr %t543
  %t545 = extractvalue %T.Str %t544, 0
  %t546 = extractvalue %T.Str %t544, 1
  %t547 = extractvalue %T.Str %t544, 2
  br i1 %t547, label %cabi_str_owned195, label %cabi_str_clone196
cabi_str_owned195:
  br label %cabi_list_merge194
cabi_str_clone196:
  %t548 = call ptr @snake_str_clone(ptr %t545, i64 %t546)
  br label %cabi_list_merge194
cabi_list_merge194:
  %t549 = phi ptr [ %t545, %cabi_str_owned195 ], [ %t548, %cabi_str_clone196 ]
  %t550 = insertvalue %T.CStr undef, ptr %t549, 0
  %t551 = insertvalue %T.CStr %t550, i64 %t546, 1
  %t552 = getelementptr %T.CStr, ptr %t539, i64 %t540
  store %T.CStr %t551, ptr %t552
  %t541 = add i64 %t540, 1
  br label %cabi_list_loop191
cabi_list_done193:
  call void @snake_free(ptr %t535)
  %t553 = insertvalue %T.CList undef, ptr %t539, 0
  %t554 = insertvalue %T.CList %t553, i64 %t536, 1
  ret %T.CList %t554
}
define %T.CList @lib_a_nested_echo(%T.CList %arg0) {
entry:
  %t555 = extractvalue %T.CList %arg0, 0
  %t556 = extractvalue %T.CList %arg0, 1
  %t557 = getelementptr %T.L_Int, ptr null, i64 %t556
  %t558 = ptrtoint ptr %t557 to i64
  %t559 = call ptr @snake_alloc(i64 %t558)
  br label %snake_list_pre197
snake_list_pre197:
  br label %snake_list_loop198
snake_list_loop198:
  %t560 = phi i64 [ 0, %snake_list_pre197 ], [ %t561, %snake_list_merge201 ]
  %t562 = icmp slt i64 %t560, %t556
  br i1 %t562, label %snake_list_body199, label %snake_list_done200
snake_list_body199:
  %t563 = getelementptr %T.CList, ptr %t555, i64 %t560
  %t564 = load %T.CList, ptr %t563
  %t565 = extractvalue %T.CList %t564, 0
  %t566 = extractvalue %T.CList %t564, 1
  %t567 = insertvalue %T.L_Int undef, ptr %t565, 0
  %t568 = insertvalue %T.L_Int %t567, i64 %t566, 1
  br label %snake_list_merge201
snake_list_merge201:
  %t569 = getelementptr %T.L_Int, ptr %t559, i64 %t560
  store %T.L_Int %t568, ptr %t569
  %t561 = add i64 %t560, 1
  br label %snake_list_loop198
snake_list_done200:
  call void @snake_free(ptr %t555)
  %t570 = insertvalue %T.L_L_Int undef, ptr %t559, 0
  %t571 = insertvalue %T.L_L_Int %t570, i64 %t556, 1
  %t572 = call %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %t571)
  %t573 = extractvalue %T.L_L_Int %t572, 0
  %t574 = extractvalue %T.L_L_Int %t572, 1
  %t575 = getelementptr %T.CList, ptr null, i64 %t574
  %t576 = ptrtoint ptr %t575 to i64
  %t577 = call ptr @snake_alloc(i64 %t576)
  br label %cabi_list_pre202
cabi_list_pre202:
  br label %cabi_list_loop203
cabi_list_loop203:
  %t578 = phi i64 [ 0, %cabi_list_pre202 ], [ %t579, %cabi_list_merge206 ]
  %t580 = icmp slt i64 %t578, %t574
  br i1 %t580, label %cabi_list_body204, label %cabi_list_done205
cabi_list_body204:
  %t581 = getelementptr %T.L_Int, ptr %t573, i64 %t578
  %t582 = load %T.L_Int, ptr %t581
  %t583 = extractvalue %T.L_Int %t582, 0
  %t584 = extractvalue %T.L_Int %t582, 1
  %t585 = insertvalue %T.CList undef, ptr %t583, 0
  %t586 = insertvalue %T.CList %t585, i64 %t584, 1
  br label %cabi_list_merge206
cabi_list_merge206:
  %t587 = getelementptr %T.CList, ptr %t577, i64 %t578
  store %T.CList %t586, ptr %t587
  %t579 = add i64 %t578, 1
  br label %cabi_list_loop203
cabi_list_done205:
  call void @snake_free(ptr %t573)
  %t588 = insertvalue %T.CList undef, ptr %t577, 0
  %t589 = insertvalue %T.CList %t588, i64 %t574, 1
  ret %T.CList %t589
}
define %T.CList @lib_a_nested_make() {
entry:
  %t590 = call %T.L_L_Int @snake_fn_lib_a_nested_make()
  %t591 = extractvalue %T.L_L_Int %t590, 0
  %t592 = extractvalue %T.L_L_Int %t590, 1
  %t593 = getelementptr %T.CList, ptr null, i64 %t592
  %t594 = ptrtoint ptr %t593 to i64
  %t595 = call ptr @snake_alloc(i64 %t594)
  br label %cabi_list_pre207
cabi_list_pre207:
  br label %cabi_list_loop208
cabi_list_loop208:
  %t596 = phi i64 [ 0, %cabi_list_pre207 ], [ %t597, %cabi_list_merge211 ]
  %t598 = icmp slt i64 %t596, %t592
  br i1 %t598, label %cabi_list_body209, label %cabi_list_done210
cabi_list_body209:
  %t599 = getelementptr %T.L_Int, ptr %t591, i64 %t596
  %t600 = load %T.L_Int, ptr %t599
  %t601 = extractvalue %T.L_Int %t600, 0
  %t602 = extractvalue %T.L_Int %t600, 1
  %t603 = insertvalue %T.CList undef, ptr %t601, 0
  %t604 = insertvalue %T.CList %t603, i64 %t602, 1
  br label %cabi_list_merge211
cabi_list_merge211:
  %t605 = getelementptr %T.CList, ptr %t595, i64 %t596
  store %T.CList %t604, ptr %t605
  %t597 = add i64 %t596, 1
  br label %cabi_list_loop208
cabi_list_done210:
  call void @snake_free(ptr %t591)
  %t606 = insertvalue %T.CList undef, ptr %t595, 0
  %t607 = insertvalue %T.CList %t606, i64 %t592, 1
  ret %T.CList %t607
}
define %T.CList @lib_a_nested_str_make() {
entry:
  %t608 = call %T.L_L_Str @snake_fn_lib_a_nested_str_make()
  %t609 = extractvalue %T.L_L_Str %t608, 0
  %t610 = extractvalue %T.L_L_Str %t608, 1
  %t611 = getelementptr %T.CList, ptr null, i64 %t610
  %t612 = ptrtoint ptr %t611 to i64
  %t613 = call ptr @snake_alloc(i64 %t612)
  br label %cabi_list_pre212
cabi_list_pre212:
  br label %cabi_list_loop213
cabi_list_loop213:
  %t614 = phi i64 [ 0, %cabi_list_pre212 ], [ %t615, %cabi_list_merge216 ]
  %t616 = icmp slt i64 %t614, %t610
  br i1 %t616, label %cabi_list_body214, label %cabi_list_done215
cabi_list_body214:
  %t617 = getelementptr %T.L_Str, ptr %t609, i64 %t614
  %t618 = load %T.L_Str, ptr %t617
  %t619 = extractvalue %T.L_Str %t618, 0
  %t620 = extractvalue %T.L_Str %t618, 1
  %t621 = getelementptr %T.CStr, ptr null, i64 %t620
  %t622 = ptrtoint ptr %t621 to i64
  %t623 = call ptr @snake_alloc(i64 %t622)
  br label %cabi_list_pre217
cabi_list_pre217:
  br label %cabi_list_loop218
cabi_list_loop218:
  %t624 = phi i64 [ 0, %cabi_list_pre217 ], [ %t625, %cabi_list_merge221 ]
  %t626 = icmp slt i64 %t624, %t620
  br i1 %t626, label %cabi_list_body219, label %cabi_list_done220
cabi_list_body219:
  %t627 = getelementptr %T.Str, ptr %t619, i64 %t624
  %t628 = load %T.Str, ptr %t627
  %t629 = extractvalue %T.Str %t628, 0
  %t630 = extractvalue %T.Str %t628, 1
  %t631 = extractvalue %T.Str %t628, 2
  br i1 %t631, label %cabi_str_owned222, label %cabi_str_clone223
cabi_str_owned222:
  br label %cabi_list_merge221
cabi_str_clone223:
  %t632 = call ptr @snake_str_clone(ptr %t629, i64 %t630)
  br label %cabi_list_merge221
cabi_list_merge221:
  %t633 = phi ptr [ %t629, %cabi_str_owned222 ], [ %t632, %cabi_str_clone223 ]
  %t634 = insertvalue %T.CStr undef, ptr %t633, 0
  %t635 = insertvalue %T.CStr %t634, i64 %t630, 1
  %t636 = getelementptr %T.CStr, ptr %t623, i64 %t624
  store %T.CStr %t635, ptr %t636
  %t625 = add i64 %t624, 1
  br label %cabi_list_loop218
cabi_list_done220:
  call void @snake_free(ptr %t619)
  %t637 = insertvalue %T.CList undef, ptr %t623, 0
  %t638 = insertvalue %T.CList %t637, i64 %t620, 1
  br label %cabi_list_merge216
cabi_list_merge216:
  %t639 = getelementptr %T.CList, ptr %t613, i64 %t614
  store %T.CList %t638, ptr %t639
  %t615 = add i64 %t614, 1
  br label %cabi_list_loop213
cabi_list_done215:
  call void @snake_free(ptr %t609)
  %t640 = insertvalue %T.CList undef, ptr %t613, 0
  %t641 = insertvalue %T.CList %t640, i64 %t610, 1
  ret %T.CList %t641
}
define %T.CStr @lib_a_nested_str_join(%T.CList %arg0) {
entry:
  %t642 = extractvalue %T.CList %arg0, 0
  %t643 = extractvalue %T.CList %arg0, 1
  %t644 = getelementptr %T.L_Str, ptr null, i64 %t643
  %t645 = ptrtoint ptr %t644 to i64
  %t646 = call ptr @snake_alloc(i64 %t645)
  br label %snake_list_pre224
snake_list_pre224:
  br label %snake_list_loop225
snake_list_loop225:
  %t647 = phi i64 [ 0, %snake_list_pre224 ], [ %t648, %snake_list_merge228 ]
  %t649 = icmp slt i64 %t647, %t643
  br i1 %t649, label %snake_list_body226, label %snake_list_done227
snake_list_body226:
  %t650 = getelementptr %T.CList, ptr %t642, i64 %t647
  %t651 = load %T.CList, ptr %t650
  %t652 = extractvalue %T.CList %t651, 0
  %t653 = extractvalue %T.CList %t651, 1
  %t654 = getelementptr %T.Str, ptr null, i64 %t653
  %t655 = ptrtoint ptr %t654 to i64
  %t656 = call ptr @snake_alloc(i64 %t655)
  br label %snake_list_pre229
snake_list_pre229:
  br label %snake_list_loop230
snake_list_loop230:
  %t657 = phi i64 [ 0, %snake_list_pre229 ], [ %t658, %snake_list_merge233 ]
  %t659 = icmp slt i64 %t657, %t653
  br i1 %t659, label %snake_list_body231, label %snake_list_done232
snake_list_body231:
  %t660 = getelementptr %T.CStr, ptr %t652, i64 %t657
  %t661 = load %T.CStr, ptr %t660
  %t662 = extractvalue %T.CStr %t661, 0
  %t663 = extractvalue %T.CStr %t661, 1
  %t664 = insertvalue %T.Str undef, ptr %t662, 0
  %t665 = insertvalue %T.Str %t664, i64 %t663, 1
  %t666 = insertvalue %T.Str %t665, i1 true, 2
  br label %snake_list_merge233
snake_list_merge233:
  %t667 = getelementptr %T.Str, ptr %t656, i64 %t657
  store %T.Str %t666, ptr %t667
  %t658 = add i64 %t657, 1
  br label %snake_list_loop230
snake_list_done232:
  call void @snake_free(ptr %t652)
  %t668 = insertvalue %T.L_Str undef, ptr %t656, 0
  %t669 = insertvalue %T.L_Str %t668, i64 %t653, 1
  br label %snake_list_merge228
snake_list_merge228:
  %t670 = getelementptr %T.L_Str, ptr %t646, i64 %t647
  store %T.L_Str %t669, ptr %t670
  %t648 = add i64 %t647, 1
  br label %snake_list_loop225
snake_list_done227:
  call void @snake_free(ptr %t642)
  %t671 = insertvalue %T.L_L_Str undef, ptr %t646, 0
  %t672 = insertvalue %T.L_L_Str %t671, i64 %t643, 1
  %t673 = call %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %t672)
  %t674 = extractvalue %T.Str %t673, 0
  %t675 = extractvalue %T.Str %t673, 1
  %t676 = extractvalue %T.Str %t673, 2
  br i1 %t676, label %export_owned234, label %export_clone235
export_owned234:
  br label %export_done236
export_clone235:
  %t677 = call ptr @snake_str_clone(ptr %t674, i64 %t675)
  br label %export_done236
export_done236:
  %t678 = phi ptr [ %t674, %export_owned234 ], [ %t677, %export_clone235 ]
  %t679 = insertvalue %T.CStr undef, ptr %t678, 0
  %t680 = insertvalue %T.CStr %t679, i64 %t675, 1
  ret %T.CStr %t680
}
define %T.COption @lib_a_opt_inc(%T.COption %arg0) {
entry:
  %t681 = extractvalue %T.COption %arg0, 0
  %t682 = extractvalue %T.COption %arg0, 1
  %t683 = icmp eq i64 %t681, 0
  %t684 = select i1 %t683, i64 0, i64 1
  %t685 = select i1 %t683, i64 %t682, i64 0
  %t686 = insertvalue %T.P_O_Int_0 undef, i64 %t685, 0
  %t687 = insertvalue %T.O_Int undef, i64 %t684, 0
  %t688 = insertvalue %T.O_Int %t687, %T.P_O_Int_0 %t686, 1
  %t689 = call %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %t688)
  %t690 = extractvalue %T.O_Int %t689, 0
  %t691 = extractvalue %T.O_Int %t689, 1
  %t692 = extractvalue %T.P_O_Int_0 %t691, 0
  %t693 = icmp eq i64 %t690, 0
  %t694 = select i1 %t693, i64 0, i64 1
  %t695 = select i1 %t693, i64 %t692, i64 0
  %t696 = insertvalue %T.COption undef, i64 %t694, 0
  %t697 = insertvalue %T.COption %t696, i64 %t695, 1
  ret %T.COption %t697
}
define %T.COption @lib_a_opt_not(%T.COption %arg0) {
entry:
  %t698 = extractvalue %T.COption %arg0, 0
  %t699 = extractvalue %T.COption %arg0, 1
  %t700 = icmp eq i64 %t698, 0
  %t701 = select i1 %t700, i64 0, i64 1
  %t702 = select i1 %t700, i64 %t699, i64 0
  %t703 = icmp ne i64 %t702, 0
  %t704 = insertvalue %T.P_O_Bool_0 undef, i1 %t703, 0
  %t705 = insertvalue %T.O_Bool undef, i64 %t701, 0
  %t706 = insertvalue %T.O_Bool %t705, %T.P_O_Bool_0 %t704, 1
  %t707 = call %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %t706)
  %t708 = extractvalue %T.O_Bool %t707, 0
  %t709 = extractvalue %T.O_Bool %t707, 1
  %t710 = extractvalue %T.P_O_Bool_0 %t709, 0
  %t711 = zext i1 %t710 to i64
  %t712 = icmp eq i64 %t708, 0
  %t713 = select i1 %t712, i64 0, i64 1
  %t714 = select i1 %t712, i64 %t711, i64 0
  %t715 = insertvalue %T.COption undef, i64 %t713, 0
  %t716 = insertvalue %T.COption %t715, i64 %t714, 1
  ret %T.COption %t716
}
