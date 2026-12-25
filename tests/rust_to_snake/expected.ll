; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.L_Int = type { ptr, i64 }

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

@.trap.0 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:16:23: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:15: runtime error: list index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:19: runtime error: integer overflow in `*`", align 1
@.trap.5 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:26: runtime error: list index out of bounds", align 1
@.trap.6 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:30: runtime error: integer overflow in `*`", align 1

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
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t97 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t97
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t98 = extractvalue %T.CStr %arg0, 0
  %t99 = extractvalue %T.CStr %arg0, 1
  %t100 = insertvalue %T.Str undef, ptr %t98, 0
  %t101 = insertvalue %T.Str %t100, i64 %t99, 1
  %t102 = insertvalue %T.Str %t101, i1 false, 2
  %t103 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t102)
  %t104 = extractvalue %T.Str %t103, 0
  %t105 = extractvalue %T.Str %t103, 1
  %t106 = extractvalue %T.Str %t103, 2
  br i1 %t106, label %export_owned38, label %export_clone39
export_owned38:
  br label %export_done40
export_clone39:
  %t107 = call ptr @snake_str_clone(ptr %t104, i64 %t105)
  br label %export_done40
export_done40:
  %t108 = phi ptr [ %t104, %export_owned38 ], [ %t107, %export_clone39 ]
  %t109 = insertvalue %T.CStr undef, ptr %t108, 0
  %t110 = insertvalue %T.CStr %t109, i64 %t105, 1
  ret %T.CStr %t110
}
define %T.CStr @lib_a_lit() {
entry:
  %t111 = call %T.Str @snake_fn_lib_a_lit()
  %t112 = extractvalue %T.Str %t111, 0
  %t113 = extractvalue %T.Str %t111, 1
  %t114 = extractvalue %T.Str %t111, 2
  br i1 %t114, label %export_owned41, label %export_clone42
export_owned41:
  br label %export_done43
export_clone42:
  %t115 = call ptr @snake_str_clone(ptr %t112, i64 %t113)
  br label %export_done43
export_done43:
  %t116 = phi ptr [ %t112, %export_owned41 ], [ %t115, %export_clone42 ]
  %t117 = insertvalue %T.CStr undef, ptr %t116, 0
  %t118 = insertvalue %T.CStr %t117, i64 %t113, 1
  ret %T.CStr %t118
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t119 = extractvalue %T.CList %arg0, 0
  %t120 = extractvalue %T.CList %arg0, 1
  %t121 = insertvalue %T.L_Int undef, ptr %t119, 0
  %t122 = insertvalue %T.L_Int %t121, i64 %t120, 1
  %t123 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t122)
  ret i64 %t123
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t124 = extractvalue %T.CList %arg0, 0
  %t125 = extractvalue %T.CList %arg0, 1
  %t126 = insertvalue %T.L_Int undef, ptr %t124, 0
  %t127 = insertvalue %T.L_Int %t126, i64 %t125, 1
  %t128 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t127)
  %t129 = extractvalue %T.L_Int %t128, 0
  %t130 = extractvalue %T.L_Int %t128, 1
  %t131 = insertvalue %T.CList undef, ptr %t129, 0
  %t132 = insertvalue %T.CList %t131, i64 %t130, 1
  ret %T.CList %t132
}
