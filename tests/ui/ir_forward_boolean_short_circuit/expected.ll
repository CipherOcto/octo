; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Box = type { %T.Str }
%T.S_MutBox = type { %T.Str }
%T.S_Num = type { i64 }
%T.S_RefBox = type { %T.Str }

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

@.str.0 = private unnamed_addr constant [1 x i8] c"x", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 1, i1 false }, align 8
@.str.1 = private unnamed_addr constant [1 x i8] c"y", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 1, i1 false }, align 8
@.str.2 = private unnamed_addr constant [1 x i8] c"r", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 1, i1 false }, align 8
@.str.3 = private unnamed_addr constant [1 x i8] c"m", align 1
@.str.val.3 = private unnamed_addr constant %T.Str { ptr @.str.3, i64 1, i1 false }, align 8

define void @snake_drop_Str(%T.Str %v) {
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
define %T.Str @snake_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @snake_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}
define void @snake_drop_S_Box(%T.S_Box %v) {
entry:
  %h0 = extractvalue %T.S_Box %v, 0
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_Box @snake_clone_S_Box(%T.S_Box %v) {
entry:
  %h0 = extractvalue %T.S_Box %v, 0
  %h1 = call %T.Str @snake_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_Box undef, %T.Str %h1, 0
  ret %T.S_Box %h2
}
define void @snake_drop_S_MutBox(%T.S_MutBox %v) {
entry:
  %h0 = extractvalue %T.S_MutBox %v, 0
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_MutBox @snake_clone_S_MutBox(%T.S_MutBox %v) {
entry:
  %h0 = extractvalue %T.S_MutBox %v, 0
  %h1 = call %T.Str @snake_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_MutBox undef, %T.Str %h1, 0
  ret %T.S_MutBox %h2
}
define void @snake_drop_S_RefBox(%T.S_RefBox %v) {
entry:
  %h0 = extractvalue %T.S_RefBox %v, 0
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_RefBox @snake_clone_S_RefBox(%T.S_RefBox %v) {
entry:
  %h0 = extractvalue %T.S_RefBox %v, 0
  %h1 = call %T.Str @snake_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_RefBox undef, %T.Str %h1, 0
  ret %T.S_RefBox %h2
}

define i1 @snake_fn_Box.op_and(%T.S_Box %arg0, i1 %arg1) {
entry:
  %l0 = alloca %T.S_Box
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca %T.Str
  %l4 = alloca i64
  %l5 = alloca i1
  %l6 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d3 = alloca i1
  store i1 false, ptr %d3
  store %T.S_Box %arg0, ptr %l0
  store i1 true, ptr %d0
  store i1 %arg1, ptr %l1
  store i1 false, ptr %l2
  %t0 = load %T.S_Box, ptr %l0
  %t1 = extractvalue %T.S_Box %t0, 0
  %t2 = load i1, ptr %d3
  br i1 %t2, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d3
  %t3 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t3)
  br label %drop_done1
drop_done1:
  store %T.Str %t1, ptr %l3
  store i1 true, ptr %d3
  %t4 = load %T.Str, ptr %l3
  %t5 = extractvalue %T.Str %t4, 1
  store i64 %t5, ptr %l4
  %t6 = load i64, ptr %l4
  %t7 = icmp sgt i64 %t6, 0
  store i1 %t7, ptr %l5
  %t8 = load i1, ptr %l5
  br i1 %t8, label %if_then2, label %if_else3
if_then2:
  %t9 = load i1, ptr %l1
  store i1 %t9, ptr %l2
  br label %if_end4
if_else3:
  br label %if_end4
if_end4:
  %t10 = load i1, ptr %l2
  store i1 %t10, ptr %l6
  %t11 = load i1, ptr %d0
  br i1 %t11, label %drop5, label %drop_done6
drop5:
  store i1 false, ptr %d0
  %t12 = load %T.S_Box, ptr %l0
  call void @snake_drop_S_Box(%T.S_Box %t12)
  br label %drop_done6
drop_done6:
  %t13 = load i1, ptr %l6
  ret i1 %t13
}
define i1 @snake_fn_Box.op_or(%T.S_Box %arg0, i1 %arg1) {
entry:
  %l0 = alloca %T.S_Box
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca %T.Str
  %l4 = alloca i64
  %l5 = alloca i1
  %l6 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d3 = alloca i1
  store i1 false, ptr %d3
  store %T.S_Box %arg0, ptr %l0
  store i1 true, ptr %d0
  store i1 %arg1, ptr %l1
  store i1 true, ptr %l2
  %t14 = load %T.S_Box, ptr %l0
  %t15 = extractvalue %T.S_Box %t14, 0
  %t16 = load i1, ptr %d3
  br i1 %t16, label %drop7, label %drop_done8
drop7:
  store i1 false, ptr %d3
  %t17 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t17)
  br label %drop_done8
drop_done8:
  store %T.Str %t15, ptr %l3
  store i1 true, ptr %d3
  %t18 = load %T.Str, ptr %l3
  %t19 = extractvalue %T.Str %t18, 1
  store i64 %t19, ptr %l4
  %t20 = load i64, ptr %l4
  %t21 = icmp sgt i64 %t20, 0
  store i1 %t21, ptr %l5
  %t22 = load i1, ptr %l5
  br i1 %t22, label %if_then9, label %if_else10
if_then9:
  br label %if_end11
if_else10:
  %t23 = load i1, ptr %l1
  store i1 %t23, ptr %l2
  br label %if_end11
if_end11:
  %t24 = load i1, ptr %l2
  store i1 %t24, ptr %l6
  %t25 = load i1, ptr %d0
  br i1 %t25, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t26 = load %T.S_Box, ptr %l0
  call void @snake_drop_S_Box(%T.S_Box %t26)
  br label %drop_done13
drop_done13:
  %t27 = load i1, ptr %l6
  ret i1 %t27
}
define i1 @snake_fn_RefBox.op_and(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t28 = load ptr, ptr %l1
  %t29 = load i1, ptr %t28
  store i1 %t29, ptr %l2
  %t30 = load i1, ptr %l2
  ret i1 %t30
}
define i1 @snake_fn_MutBox.op_or(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t31 = load ptr, ptr %l1
  %t32 = load i1, ptr %t31
  store i1 %t32, ptr %l2
  %t33 = load i1, ptr %l2
  ret i1 %t33
}
define i1 @snake_fn_Num.op_and(%T.S_Num %arg0, i64 %arg1) {
entry:
  %l0 = alloca %T.S_Num
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i1
  %l4 = alloca i1
  store %T.S_Num %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t34 = load %T.S_Num, ptr %l0
  %t35 = extractvalue %T.S_Num %t34, 0
  store i64 %t35, ptr %l2
  %t36 = load i64, ptr %l2
  %t37 = load i64, ptr %l1
  %t38 = icmp sgt i64 %t36, %t37
  store i1 %t38, ptr %l3
  %t39 = load i1, ptr %l3
  store i1 %t39, ptr %l4
  %t40 = load i1, ptr %l4
  ret i1 %t40
}
define %T.S_Box @snake_fn_make_box(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.S_Box
  %l2 = alloca %T.S_Box
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t41 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t42 = insertvalue %T.S_Box undef, %T.Str %t41, 0
  %t43 = load i1, ptr %d1
  br i1 %t43, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d1
  %t44 = load %T.S_Box, ptr %l1
  call void @snake_drop_S_Box(%T.S_Box %t44)
  br label %drop_done15
drop_done15:
  store %T.S_Box %t42, ptr %l1
  store i1 true, ptr %d1
  %t45 = load %T.S_Box, ptr %l1
  store i1 false, ptr %d1
  %t46 = load i1, ptr %d2
  br i1 %t46, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d2
  %t47 = load %T.S_Box, ptr %l2
  call void @snake_drop_S_Box(%T.S_Box %t47)
  br label %drop_done17
drop_done17:
  store %T.S_Box %t45, ptr %l2
  store i1 true, ptr %d2
  %t48 = load i1, ptr %d1
  br i1 %t48, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d1
  %t49 = load %T.S_Box, ptr %l1
  call void @snake_drop_S_Box(%T.S_Box %t49)
  br label %drop_done19
drop_done19:
  %t50 = load i1, ptr %d0
  br i1 %t50, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d0
  %t51 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t51)
  br label %drop_done21
drop_done21:
  %t52 = load %T.S_Box, ptr %l2
  ret %T.S_Box %t52
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Box
  %l1 = alloca %T.S_Box
  %l2 = alloca i1
  %l3 = alloca %T.S_RefBox
  %l4 = alloca %T.S_MutBox
  %l5 = alloca %T.S_Box
  %l6 = alloca %T.S_Box
  %l7 = alloca i1
  %l8 = alloca i1
  %l9 = alloca i1
  %l10 = alloca i1
  %l11 = alloca i1
  %l12 = alloca %T.S_Box
  %l13 = alloca i1
  %l14 = alloca %T.S_RefBox
  %l15 = alloca i1
  %l16 = alloca i1
  %l17 = alloca %T.S_MutBox
  %l18 = alloca i1
  %l19 = alloca i1
  %l20 = alloca %T.S_Num
  %l21 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d12 = alloca i1
  store i1 false, ptr %d12
  %d14 = alloca i1
  store i1 false, ptr %d14
  %d17 = alloca i1
  store i1 false, ptr %d17
  %t53 = load %T.Str, ptr @.str.val.0
  %t54 = insertvalue %T.S_Box undef, %T.Str %t53, 0
  %t55 = load i1, ptr %d5
  br i1 %t55, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d5
  %t56 = load %T.S_Box, ptr %l5
  call void @snake_drop_S_Box(%T.S_Box %t56)
  br label %drop_done23
drop_done23:
  store %T.S_Box %t54, ptr %l5
  store i1 true, ptr %d5
  %t57 = load %T.S_Box, ptr %l5
  store i1 false, ptr %d5
  %t58 = load i1, ptr %d0
  br i1 %t58, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d0
  %t59 = load %T.S_Box, ptr %l0
  call void @snake_drop_S_Box(%T.S_Box %t59)
  br label %drop_done25
drop_done25:
  store %T.S_Box %t57, ptr %l0
  store i1 true, ptr %d0
  %t60 = load %T.Str, ptr @.str.val.0
  %t61 = insertvalue %T.S_Box undef, %T.Str %t60, 0
  %t62 = load i1, ptr %d6
  br i1 %t62, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d6
  %t63 = load %T.S_Box, ptr %l6
  call void @snake_drop_S_Box(%T.S_Box %t63)
  br label %drop_done27
drop_done27:
  store %T.S_Box %t61, ptr %l6
  store i1 true, ptr %d6
  %t64 = load %T.S_Box, ptr %l6
  store i1 false, ptr %d6
  %t65 = load i1, ptr %d1
  br i1 %t65, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d1
  %t66 = load %T.S_Box, ptr %l1
  call void @snake_drop_S_Box(%T.S_Box %t66)
  br label %drop_done29
drop_done29:
  store %T.S_Box %t64, ptr %l1
  store i1 true, ptr %d1
  store i1 false, ptr %l7
  store i1 false, ptr %l8
  %t67 = load i1, ptr %l8
  br i1 %t67, label %if_then30, label %if_else31
if_then30:
  %t68 = load %T.S_Box, ptr %l0
  store i1 false, ptr %d0
  %t69 = load i1, ptr %l8
  %t70 = call i1 @snake_fn_Box.op_and(%T.S_Box %t68, i1 %t69)
  store i1 %t70, ptr %l7
  br label %if_end32
if_else31:
  br label %if_end32
if_end32:
  %t71 = load i1, ptr %l7
  %t72 = zext i1 %t71 to i8
  call void @snake_print_bool(i8 %t72)
  store i1 true, ptr %l9
  store i1 true, ptr %l10
  %t73 = load i1, ptr %l10
  br i1 %t73, label %if_then33, label %if_else34
if_then33:
  br label %if_end35
if_else34:
  %t74 = load %T.S_Box, ptr %l1
  store i1 false, ptr %d1
  %t75 = load i1, ptr %l10
  %t76 = call i1 @snake_fn_Box.op_or(%T.S_Box %t74, i1 %t75)
  store i1 %t76, ptr %l9
  br label %if_end35
if_end35:
  %t77 = load i1, ptr %l9
  %t78 = zext i1 %t77 to i8
  call void @snake_print_bool(i8 %t78)
  store i1 false, ptr %l11
  %t79 = load %T.Str, ptr @.str.val.1
  %t80 = call %T.S_Box @snake_fn_make_box(%T.Str %t79)
  %t81 = load i1, ptr %d12
  br i1 %t81, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d12
  %t82 = load %T.S_Box, ptr %l12
  call void @snake_drop_S_Box(%T.S_Box %t82)
  br label %drop_done37
drop_done37:
  store %T.S_Box %t80, ptr %l12
  store i1 true, ptr %d12
  store i1 true, ptr %l13
  %t83 = load i1, ptr %l13
  br i1 %t83, label %if_then38, label %if_else39
if_then38:
  %t84 = load %T.S_Box, ptr %l12
  store i1 false, ptr %d12
  %t85 = load i1, ptr %l13
  %t86 = call i1 @snake_fn_Box.op_and(%T.S_Box %t84, i1 %t85)
  store i1 %t86, ptr %l11
  br label %if_end40
if_else39:
  br label %if_end40
if_end40:
  %t87 = load i1, ptr %l11
  %t88 = zext i1 %t87 to i8
  call void @snake_print_bool(i8 %t88)
  store i1 false, ptr %l2
  %t89 = load %T.Str, ptr @.str.val.2
  %t90 = insertvalue %T.S_RefBox undef, %T.Str %t89, 0
  %t91 = load i1, ptr %d14
  br i1 %t91, label %drop41, label %drop_done42
drop41:
  store i1 false, ptr %d14
  %t92 = load %T.S_RefBox, ptr %l14
  call void @snake_drop_S_RefBox(%T.S_RefBox %t92)
  br label %drop_done42
drop_done42:
  store %T.S_RefBox %t90, ptr %l14
  store i1 true, ptr %d14
  %t93 = load %T.S_RefBox, ptr %l14
  store i1 false, ptr %d14
  %t94 = load i1, ptr %d3
  br i1 %t94, label %drop43, label %drop_done44
drop43:
  store i1 false, ptr %d3
  %t95 = load %T.S_RefBox, ptr %l3
  call void @snake_drop_S_RefBox(%T.S_RefBox %t95)
  br label %drop_done44
drop_done44:
  store %T.S_RefBox %t93, ptr %l3
  store i1 true, ptr %d3
  store i1 false, ptr %l15
  %t96 = load i1, ptr %l2
  store i1 %t96, ptr %l16
  %t97 = load i1, ptr %l16
  br i1 %t97, label %if_then45, label %if_else46
if_then45:
  %t98 = call i1 @snake_fn_RefBox.op_and(ptr %l3, ptr %l2)
  store i1 %t98, ptr %l15
  br label %if_end47
if_else46:
  br label %if_end47
if_end47:
  %t99 = load i1, ptr %l15
  %t100 = zext i1 %t99 to i8
  call void @snake_print_bool(i8 %t100)
  %t101 = load %T.Str, ptr @.str.val.3
  %t102 = insertvalue %T.S_MutBox undef, %T.Str %t101, 0
  %t103 = load i1, ptr %d17
  br i1 %t103, label %drop48, label %drop_done49
drop48:
  store i1 false, ptr %d17
  %t104 = load %T.S_MutBox, ptr %l17
  call void @snake_drop_S_MutBox(%T.S_MutBox %t104)
  br label %drop_done49
drop_done49:
  store %T.S_MutBox %t102, ptr %l17
  store i1 true, ptr %d17
  %t105 = load %T.S_MutBox, ptr %l17
  store i1 false, ptr %d17
  %t106 = load i1, ptr %d4
  br i1 %t106, label %drop50, label %drop_done51
drop50:
  store i1 false, ptr %d4
  %t107 = load %T.S_MutBox, ptr %l4
  call void @snake_drop_S_MutBox(%T.S_MutBox %t107)
  br label %drop_done51
drop_done51:
  store %T.S_MutBox %t105, ptr %l4
  store i1 true, ptr %d4
  store i1 true, ptr %l18
  %t108 = load i1, ptr %l2
  store i1 %t108, ptr %l19
  %t109 = load i1, ptr %l19
  br i1 %t109, label %if_then52, label %if_else53
if_then52:
  br label %if_end54
if_else53:
  %t110 = call i1 @snake_fn_MutBox.op_or(ptr %l4, ptr %l2)
  store i1 %t110, ptr %l18
  br label %if_end54
if_end54:
  %t111 = load i1, ptr %l18
  %t112 = zext i1 %t111 to i8
  call void @snake_print_bool(i8 %t112)
  %t113 = insertvalue %T.S_Num undef, i64 3, 0
  store %T.S_Num %t113, ptr %l20
  %t114 = load %T.S_Num, ptr %l20
  %t115 = call i1 @snake_fn_Num.op_and(%T.S_Num %t114, i64 1)
  store i1 %t115, ptr %l21
  %t116 = load i1, ptr %l21
  %t117 = zext i1 %t116 to i8
  call void @snake_print_bool(i8 %t117)
  %t118 = load i1, ptr %d17
  br i1 %t118, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d17
  %t119 = load %T.S_MutBox, ptr %l17
  call void @snake_drop_S_MutBox(%T.S_MutBox %t119)
  br label %drop_done56
drop_done56:
  %t120 = load i1, ptr %d14
  br i1 %t120, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d14
  %t121 = load %T.S_RefBox, ptr %l14
  call void @snake_drop_S_RefBox(%T.S_RefBox %t121)
  br label %drop_done58
drop_done58:
  %t122 = load i1, ptr %d12
  br i1 %t122, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d12
  %t123 = load %T.S_Box, ptr %l12
  call void @snake_drop_S_Box(%T.S_Box %t123)
  br label %drop_done60
drop_done60:
  %t124 = load i1, ptr %d6
  br i1 %t124, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d6
  %t125 = load %T.S_Box, ptr %l6
  call void @snake_drop_S_Box(%T.S_Box %t125)
  br label %drop_done62
drop_done62:
  %t126 = load i1, ptr %d5
  br i1 %t126, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d5
  %t127 = load %T.S_Box, ptr %l5
  call void @snake_drop_S_Box(%T.S_Box %t127)
  br label %drop_done64
drop_done64:
  %t128 = load i1, ptr %d4
  br i1 %t128, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d4
  %t129 = load %T.S_MutBox, ptr %l4
  call void @snake_drop_S_MutBox(%T.S_MutBox %t129)
  br label %drop_done66
drop_done66:
  %t130 = load i1, ptr %d3
  br i1 %t130, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d3
  %t131 = load %T.S_RefBox, ptr %l3
  call void @snake_drop_S_RefBox(%T.S_RefBox %t131)
  br label %drop_done68
drop_done68:
  %t132 = load i1, ptr %d1
  br i1 %t132, label %drop69, label %drop_done70
drop69:
  store i1 false, ptr %d1
  %t133 = load %T.S_Box, ptr %l1
  call void @snake_drop_S_Box(%T.S_Box %t133)
  br label %drop_done70
drop_done70:
  %t134 = load i1, ptr %d0
  br i1 %t134, label %drop71, label %drop_done72
drop71:
  store i1 false, ptr %d0
  %t135 = load %T.S_Box, ptr %l0
  call void @snake_drop_S_Box(%T.S_Box %t135)
  br label %drop_done72
drop_done72:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
