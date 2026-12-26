; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.L_Int = type { ptr, i64 }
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

@.trap.0 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:16:23: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:15: runtime error: list index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:19: runtime error: integer overflow in `*`", align 1
@.trap.5 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:26: runtime error: list index out of bounds", align 1
@.trap.6 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:30: runtime error: integer overflow in `*`", align 1
@.trap.7 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:27:18: runtime error: list index out of bounds", align 1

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
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t212 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t212
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t213 = extractvalue %T.CStr %arg0, 0
  %t214 = extractvalue %T.CStr %arg0, 1
  %t215 = insertvalue %T.Str undef, ptr %t213, 0
  %t216 = insertvalue %T.Str %t215, i64 %t214, 1
  %t217 = insertvalue %T.Str %t216, i1 false, 2
  %t218 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t217)
  %t219 = extractvalue %T.Str %t218, 0
  %t220 = extractvalue %T.Str %t218, 1
  %t221 = extractvalue %T.Str %t218, 2
  br i1 %t221, label %export_owned83, label %export_clone84
export_owned83:
  br label %export_done85
export_clone84:
  %t222 = call ptr @snake_str_clone(ptr %t219, i64 %t220)
  br label %export_done85
export_done85:
  %t223 = phi ptr [ %t219, %export_owned83 ], [ %t222, %export_clone84 ]
  %t224 = insertvalue %T.CStr undef, ptr %t223, 0
  %t225 = insertvalue %T.CStr %t224, i64 %t220, 1
  ret %T.CStr %t225
}
define %T.CStr @lib_a_lit() {
entry:
  %t226 = call %T.Str @snake_fn_lib_a_lit()
  %t227 = extractvalue %T.Str %t226, 0
  %t228 = extractvalue %T.Str %t226, 1
  %t229 = extractvalue %T.Str %t226, 2
  br i1 %t229, label %export_owned86, label %export_clone87
export_owned86:
  br label %export_done88
export_clone87:
  %t230 = call ptr @snake_str_clone(ptr %t227, i64 %t228)
  br label %export_done88
export_done88:
  %t231 = phi ptr [ %t227, %export_owned86 ], [ %t230, %export_clone87 ]
  %t232 = insertvalue %T.CStr undef, ptr %t231, 0
  %t233 = insertvalue %T.CStr %t232, i64 %t228, 1
  ret %T.CStr %t233
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t234 = extractvalue %T.CList %arg0, 0
  %t235 = extractvalue %T.CList %arg0, 1
  %t236 = insertvalue %T.L_Int undef, ptr %t234, 0
  %t237 = insertvalue %T.L_Int %t236, i64 %t235, 1
  %t238 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t237)
  ret i64 %t238
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t239 = extractvalue %T.CList %arg0, 0
  %t240 = extractvalue %T.CList %arg0, 1
  %t241 = insertvalue %T.L_Int undef, ptr %t239, 0
  %t242 = insertvalue %T.L_Int %t241, i64 %t240, 1
  %t243 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t242)
  %t244 = extractvalue %T.L_Int %t243, 0
  %t245 = extractvalue %T.L_Int %t243, 1
  %t246 = insertvalue %T.CList undef, ptr %t244, 0
  %t247 = insertvalue %T.CList %t246, i64 %t245, 1
  ret %T.CList %t247
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t248 = extractvalue %T.CList %arg0, 0
  %t249 = extractvalue %T.CList %arg0, 1
  %t250 = getelementptr %T.Str, ptr null, i64 %t249
  %t251 = ptrtoint ptr %t250 to i64
  %t252 = call ptr @snake_alloc(i64 %t251)
  br label %snake_str_list_pre89
snake_str_list_pre89:
  br label %snake_str_list_loop90
snake_str_list_loop90:
  %t253 = phi i64 [ 0, %snake_str_list_pre89 ], [ %t254, %snake_str_list_body91 ]
  %t255 = icmp slt i64 %t253, %t249
  br i1 %t255, label %snake_str_list_body91, label %snake_str_list_done92
snake_str_list_body91:
  %t256 = getelementptr %T.CStr, ptr %t248, i64 %t253
  %t257 = load %T.CStr, ptr %t256
  %t258 = extractvalue %T.CStr %t257, 0
  %t259 = extractvalue %T.CStr %t257, 1
  %t260 = insertvalue %T.Str undef, ptr %t258, 0
  %t261 = insertvalue %T.Str %t260, i64 %t259, 1
  %t262 = insertvalue %T.Str %t261, i1 true, 2
  %t263 = getelementptr %T.Str, ptr %t252, i64 %t253
  store %T.Str %t262, ptr %t263
  %t254 = add i64 %t253, 1
  br label %snake_str_list_loop90
snake_str_list_done92:
  call void @snake_free(ptr %t248)
  %t264 = insertvalue %T.L_Str undef, ptr %t252, 0
  %t265 = insertvalue %T.L_Str %t264, i64 %t249, 1
  %t266 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t265)
  %t267 = extractvalue %T.Str %t266, 0
  %t268 = extractvalue %T.Str %t266, 1
  %t269 = extractvalue %T.Str %t266, 2
  br i1 %t269, label %export_owned93, label %export_clone94
export_owned93:
  br label %export_done95
export_clone94:
  %t270 = call ptr @snake_str_clone(ptr %t267, i64 %t268)
  br label %export_done95
export_done95:
  %t271 = phi ptr [ %t267, %export_owned93 ], [ %t270, %export_clone94 ]
  %t272 = insertvalue %T.CStr undef, ptr %t271, 0
  %t273 = insertvalue %T.CStr %t272, i64 %t268, 1
  ret %T.CStr %t273
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t274 = extractvalue %T.CList %arg0, 0
  %t275 = extractvalue %T.CList %arg0, 1
  %t276 = getelementptr %T.Str, ptr null, i64 %t275
  %t277 = ptrtoint ptr %t276 to i64
  %t278 = call ptr @snake_alloc(i64 %t277)
  br label %snake_str_list_pre96
snake_str_list_pre96:
  br label %snake_str_list_loop97
snake_str_list_loop97:
  %t279 = phi i64 [ 0, %snake_str_list_pre96 ], [ %t280, %snake_str_list_body98 ]
  %t281 = icmp slt i64 %t279, %t275
  br i1 %t281, label %snake_str_list_body98, label %snake_str_list_done99
snake_str_list_body98:
  %t282 = getelementptr %T.CStr, ptr %t274, i64 %t279
  %t283 = load %T.CStr, ptr %t282
  %t284 = extractvalue %T.CStr %t283, 0
  %t285 = extractvalue %T.CStr %t283, 1
  %t286 = insertvalue %T.Str undef, ptr %t284, 0
  %t287 = insertvalue %T.Str %t286, i64 %t285, 1
  %t288 = insertvalue %T.Str %t287, i1 true, 2
  %t289 = getelementptr %T.Str, ptr %t278, i64 %t279
  store %T.Str %t288, ptr %t289
  %t280 = add i64 %t279, 1
  br label %snake_str_list_loop97
snake_str_list_done99:
  call void @snake_free(ptr %t274)
  %t290 = insertvalue %T.L_Str undef, ptr %t278, 0
  %t291 = insertvalue %T.L_Str %t290, i64 %t275, 1
  %t292 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t291)
  %t293 = extractvalue %T.L_Str %t292, 0
  %t294 = extractvalue %T.L_Str %t292, 1
  %t295 = getelementptr %T.CStr, ptr null, i64 %t294
  %t296 = ptrtoint ptr %t295 to i64
  %t297 = call ptr @snake_alloc(i64 %t296)
  br label %cabi_str_list_pre100
cabi_str_list_pre100:
  br label %cabi_str_list_loop101
cabi_str_list_loop101:
  %t298 = phi i64 [ 0, %cabi_str_list_pre100 ], [ %t299, %cabi_str_merge106 ]
  %t300 = icmp slt i64 %t298, %t294
  br i1 %t300, label %cabi_str_list_body102, label %cabi_str_list_done103
cabi_str_list_body102:
  %t301 = getelementptr %T.Str, ptr %t293, i64 %t298
  %t302 = load %T.Str, ptr %t301
  %t303 = extractvalue %T.Str %t302, 0
  %t304 = extractvalue %T.Str %t302, 1
  %t305 = extractvalue %T.Str %t302, 2
  br i1 %t305, label %cabi_str_owned104, label %cabi_str_clone105
cabi_str_owned104:
  br label %cabi_str_merge106
cabi_str_clone105:
  %t306 = call ptr @snake_str_clone(ptr %t303, i64 %t304)
  br label %cabi_str_merge106
cabi_str_merge106:
  %t307 = phi ptr [ %t303, %cabi_str_owned104 ], [ %t306, %cabi_str_clone105 ]
  %t308 = getelementptr %T.CStr, ptr %t297, i64 %t298
  %t309 = insertvalue %T.CStr undef, ptr %t307, 0
  %t310 = insertvalue %T.CStr %t309, i64 %t304, 1
  store %T.CStr %t310, ptr %t308
  %t299 = add i64 %t298, 1
  br label %cabi_str_list_loop101
cabi_str_list_done103:
  call void @snake_free(ptr %t293)
  %t311 = insertvalue %T.CList undef, ptr %t297, 0
  %t312 = insertvalue %T.CList %t311, i64 %t294, 1
  ret %T.CList %t312
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t313 = extractvalue %T.CStr %arg0, 0
  %t314 = extractvalue %T.CStr %arg0, 1
  %t315 = insertvalue %T.Str undef, ptr %t313, 0
  %t316 = insertvalue %T.Str %t315, i64 %t314, 1
  %t317 = insertvalue %T.Str %t316, i1 false, 2
  %t318 = extractvalue %T.CStr %arg1, 0
  %t319 = extractvalue %T.CStr %arg1, 1
  %t320 = insertvalue %T.Str undef, ptr %t318, 0
  %t321 = insertvalue %T.Str %t320, i64 %t319, 1
  %t322 = insertvalue %T.Str %t321, i1 false, 2
  %t323 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t317, %T.Str %t322)
  %t324 = extractvalue %T.L_Str %t323, 0
  %t325 = extractvalue %T.L_Str %t323, 1
  %t326 = getelementptr %T.CStr, ptr null, i64 %t325
  %t327 = ptrtoint ptr %t326 to i64
  %t328 = call ptr @snake_alloc(i64 %t327)
  br label %cabi_str_list_pre107
cabi_str_list_pre107:
  br label %cabi_str_list_loop108
cabi_str_list_loop108:
  %t329 = phi i64 [ 0, %cabi_str_list_pre107 ], [ %t330, %cabi_str_merge113 ]
  %t331 = icmp slt i64 %t329, %t325
  br i1 %t331, label %cabi_str_list_body109, label %cabi_str_list_done110
cabi_str_list_body109:
  %t332 = getelementptr %T.Str, ptr %t324, i64 %t329
  %t333 = load %T.Str, ptr %t332
  %t334 = extractvalue %T.Str %t333, 0
  %t335 = extractvalue %T.Str %t333, 1
  %t336 = extractvalue %T.Str %t333, 2
  br i1 %t336, label %cabi_str_owned111, label %cabi_str_clone112
cabi_str_owned111:
  br label %cabi_str_merge113
cabi_str_clone112:
  %t337 = call ptr @snake_str_clone(ptr %t334, i64 %t335)
  br label %cabi_str_merge113
cabi_str_merge113:
  %t338 = phi ptr [ %t334, %cabi_str_owned111 ], [ %t337, %cabi_str_clone112 ]
  %t339 = getelementptr %T.CStr, ptr %t328, i64 %t329
  %t340 = insertvalue %T.CStr undef, ptr %t338, 0
  %t341 = insertvalue %T.CStr %t340, i64 %t335, 1
  store %T.CStr %t341, ptr %t339
  %t330 = add i64 %t329, 1
  br label %cabi_str_list_loop108
cabi_str_list_done110:
  call void @snake_free(ptr %t324)
  %t342 = insertvalue %T.CList undef, ptr %t328, 0
  %t343 = insertvalue %T.CList %t342, i64 %t325, 1
  ret %T.CList %t343
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t344 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t345 = extractvalue %T.L_Str %t344, 0
  %t346 = extractvalue %T.L_Str %t344, 1
  %t347 = getelementptr %T.CStr, ptr null, i64 %t346
  %t348 = ptrtoint ptr %t347 to i64
  %t349 = call ptr @snake_alloc(i64 %t348)
  br label %cabi_str_list_pre114
cabi_str_list_pre114:
  br label %cabi_str_list_loop115
cabi_str_list_loop115:
  %t350 = phi i64 [ 0, %cabi_str_list_pre114 ], [ %t351, %cabi_str_merge120 ]
  %t352 = icmp slt i64 %t350, %t346
  br i1 %t352, label %cabi_str_list_body116, label %cabi_str_list_done117
cabi_str_list_body116:
  %t353 = getelementptr %T.Str, ptr %t345, i64 %t350
  %t354 = load %T.Str, ptr %t353
  %t355 = extractvalue %T.Str %t354, 0
  %t356 = extractvalue %T.Str %t354, 1
  %t357 = extractvalue %T.Str %t354, 2
  br i1 %t357, label %cabi_str_owned118, label %cabi_str_clone119
cabi_str_owned118:
  br label %cabi_str_merge120
cabi_str_clone119:
  %t358 = call ptr @snake_str_clone(ptr %t355, i64 %t356)
  br label %cabi_str_merge120
cabi_str_merge120:
  %t359 = phi ptr [ %t355, %cabi_str_owned118 ], [ %t358, %cabi_str_clone119 ]
  %t360 = getelementptr %T.CStr, ptr %t349, i64 %t350
  %t361 = insertvalue %T.CStr undef, ptr %t359, 0
  %t362 = insertvalue %T.CStr %t361, i64 %t356, 1
  store %T.CStr %t362, ptr %t360
  %t351 = add i64 %t350, 1
  br label %cabi_str_list_loop115
cabi_str_list_done117:
  call void @snake_free(ptr %t345)
  %t363 = insertvalue %T.CList undef, ptr %t349, 0
  %t364 = insertvalue %T.CList %t363, i64 %t346, 1
  ret %T.CList %t364
}
