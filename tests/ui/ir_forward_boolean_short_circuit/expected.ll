; ModuleID = 'octo'
source_filename = "octo"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Box = type { %T.Str }
%T.S_MutBox = type { %T.Str }
%T.S_Num = type { i64 }
%T.S_RefBox = type { %T.Str }

declare void @octo_print(ptr, i64)
declare void @octo_print_int(i64)
declare void @octo_print_bool(i8)
declare ptr @octo_str_concat(ptr, i64, ptr, i64)
declare i8 @octo_str_eq(ptr, i64, ptr, i64)
declare ptr @octo_str_clone(ptr, i64)
declare ptr @octo_alloc(i64)
declare void @octo_free(ptr)
declare void @octo_abort(ptr, i64) noreturn
declare void @octo_runtime_finish()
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

define void @octo_drop_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 2
  br i1 %h0, label %owned0, label %done1
owned0:
  %h1 = extractvalue %T.Str %v, 0
  call void @octo_free(ptr %h1)
  br label %done1
done1:
  ret void
}
define %T.Str @octo_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @octo_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}
define void @octo_drop_S_Box(%T.S_Box %v) {
entry:
  %h0 = extractvalue %T.S_Box %v, 0
  call void @octo_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_Box @octo_clone_S_Box(%T.S_Box %v) {
entry:
  %h0 = extractvalue %T.S_Box %v, 0
  %h1 = call %T.Str @octo_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_Box undef, %T.Str %h1, 0
  ret %T.S_Box %h2
}
define void @octo_drop_S_MutBox(%T.S_MutBox %v) {
entry:
  %h0 = extractvalue %T.S_MutBox %v, 0
  call void @octo_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_MutBox @octo_clone_S_MutBox(%T.S_MutBox %v) {
entry:
  %h0 = extractvalue %T.S_MutBox %v, 0
  %h1 = call %T.Str @octo_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_MutBox undef, %T.Str %h1, 0
  ret %T.S_MutBox %h2
}
define void @octo_drop_S_RefBox(%T.S_RefBox %v) {
entry:
  %h0 = extractvalue %T.S_RefBox %v, 0
  call void @octo_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_RefBox @octo_clone_S_RefBox(%T.S_RefBox %v) {
entry:
  %h0 = extractvalue %T.S_RefBox %v, 0
  %h1 = call %T.Str @octo_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_RefBox undef, %T.Str %h1, 0
  ret %T.S_RefBox %h2
}

define i1 @octo_fn_Box.op_and(%T.S_Box %arg0, i1 %arg1) {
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
  store %T.Str %t1, ptr %l3
  store i1 false, ptr %d3
  %t2 = load %T.Str, ptr %l3
  %t3 = extractvalue %T.Str %t2, 1
  store i64 %t3, ptr %l4
  %t4 = load i64, ptr %l4
  %t5 = icmp sgt i64 %t4, 0
  store i1 %t5, ptr %l5
  %t6 = load i1, ptr %l5
  br i1 %t6, label %if_then0, label %if_else1
if_then0:
  %t7 = load i1, ptr %l1
  store i1 %t7, ptr %l2
  br label %if_end2
if_else1:
  br label %if_end2
if_end2:
  %t8 = load i1, ptr %l2
  store i1 %t8, ptr %l6
  %t9 = load i1, ptr %d0
  br i1 %t9, label %drop3, label %drop_done4
drop3:
  store i1 false, ptr %d0
  %t10 = load %T.S_Box, ptr %l0
  call void @octo_drop_S_Box(%T.S_Box %t10)
  br label %drop_done4
drop_done4:
  %t11 = load i1, ptr %l6
  ret i1 %t11
}
define i1 @octo_fn_Box.op_or(%T.S_Box %arg0, i1 %arg1) {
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
  %t12 = load %T.S_Box, ptr %l0
  %t13 = extractvalue %T.S_Box %t12, 0
  store %T.Str %t13, ptr %l3
  store i1 false, ptr %d3
  %t14 = load %T.Str, ptr %l3
  %t15 = extractvalue %T.Str %t14, 1
  store i64 %t15, ptr %l4
  %t16 = load i64, ptr %l4
  %t17 = icmp sgt i64 %t16, 0
  store i1 %t17, ptr %l5
  %t18 = load i1, ptr %l5
  br i1 %t18, label %if_then5, label %if_else6
if_then5:
  br label %if_end7
if_else6:
  %t19 = load i1, ptr %l1
  store i1 %t19, ptr %l2
  br label %if_end7
if_end7:
  %t20 = load i1, ptr %l2
  store i1 %t20, ptr %l6
  %t21 = load i1, ptr %d0
  br i1 %t21, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d0
  %t22 = load %T.S_Box, ptr %l0
  call void @octo_drop_S_Box(%T.S_Box %t22)
  br label %drop_done9
drop_done9:
  %t23 = load i1, ptr %l6
  ret i1 %t23
}
define i1 @octo_fn_RefBox.op_and(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t24 = load ptr, ptr %l1
  %t25 = load i1, ptr %t24
  store i1 %t25, ptr %l2
  %t26 = load i1, ptr %l2
  ret i1 %t26
}
define i1 @octo_fn_MutBox.op_or(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t27 = load ptr, ptr %l1
  %t28 = load i1, ptr %t27
  store i1 %t28, ptr %l2
  %t29 = load i1, ptr %l2
  ret i1 %t29
}
define i1 @octo_fn_Num.op_and(%T.S_Num %arg0, i64 %arg1) {
entry:
  %l0 = alloca %T.S_Num
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i1
  %l4 = alloca i1
  store %T.S_Num %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t30 = load %T.S_Num, ptr %l0
  %t31 = extractvalue %T.S_Num %t30, 0
  store i64 %t31, ptr %l2
  %t32 = load i64, ptr %l2
  %t33 = load i64, ptr %l1
  %t34 = icmp sgt i64 %t32, %t33
  store i1 %t34, ptr %l3
  %t35 = load i1, ptr %l3
  store i1 %t35, ptr %l4
  %t36 = load i1, ptr %l4
  ret i1 %t36
}
define %T.S_Box @octo_fn_make_box(%T.Str %arg0) {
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
  %t37 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t38 = insertvalue %T.S_Box undef, %T.Str %t37, 0
  %t39 = load i1, ptr %d1
  br i1 %t39, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d1
  %t40 = load %T.S_Box, ptr %l1
  call void @octo_drop_S_Box(%T.S_Box %t40)
  br label %drop_done11
drop_done11:
  store %T.S_Box %t38, ptr %l1
  store i1 true, ptr %d1
  %t41 = load %T.S_Box, ptr %l1
  store i1 false, ptr %d1
  %t42 = load i1, ptr %d2
  br i1 %t42, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d2
  %t43 = load %T.S_Box, ptr %l2
  call void @octo_drop_S_Box(%T.S_Box %t43)
  br label %drop_done13
drop_done13:
  store %T.S_Box %t41, ptr %l2
  store i1 true, ptr %d2
  %t44 = load i1, ptr %d1
  br i1 %t44, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d1
  %t45 = load %T.S_Box, ptr %l1
  call void @octo_drop_S_Box(%T.S_Box %t45)
  br label %drop_done15
drop_done15:
  %t46 = load i1, ptr %d0
  br i1 %t46, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t47 = load %T.Str, ptr %l0
  call void @octo_drop_Str(%T.Str %t47)
  br label %drop_done17
drop_done17:
  %t48 = load %T.S_Box, ptr %l2
  ret %T.S_Box %t48
}
define void @octo_fn_main() {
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
  %t49 = load %T.Str, ptr @.str.val.0
  %t50 = insertvalue %T.S_Box undef, %T.Str %t49, 0
  %t51 = load i1, ptr %d5
  br i1 %t51, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d5
  %t52 = load %T.S_Box, ptr %l5
  call void @octo_drop_S_Box(%T.S_Box %t52)
  br label %drop_done19
drop_done19:
  store %T.S_Box %t50, ptr %l5
  store i1 true, ptr %d5
  %t53 = load %T.S_Box, ptr %l5
  store i1 false, ptr %d5
  %t54 = load i1, ptr %d0
  br i1 %t54, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d0
  %t55 = load %T.S_Box, ptr %l0
  call void @octo_drop_S_Box(%T.S_Box %t55)
  br label %drop_done21
drop_done21:
  store %T.S_Box %t53, ptr %l0
  store i1 true, ptr %d0
  %t56 = load %T.Str, ptr @.str.val.0
  %t57 = insertvalue %T.S_Box undef, %T.Str %t56, 0
  %t58 = load i1, ptr %d6
  br i1 %t58, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d6
  %t59 = load %T.S_Box, ptr %l6
  call void @octo_drop_S_Box(%T.S_Box %t59)
  br label %drop_done23
drop_done23:
  store %T.S_Box %t57, ptr %l6
  store i1 true, ptr %d6
  %t60 = load %T.S_Box, ptr %l6
  store i1 false, ptr %d6
  %t61 = load i1, ptr %d1
  br i1 %t61, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d1
  %t62 = load %T.S_Box, ptr %l1
  call void @octo_drop_S_Box(%T.S_Box %t62)
  br label %drop_done25
drop_done25:
  store %T.S_Box %t60, ptr %l1
  store i1 true, ptr %d1
  store i1 false, ptr %l7
  store i1 false, ptr %l8
  %t63 = load i1, ptr %l8
  br i1 %t63, label %if_then26, label %if_else27
if_then26:
  %t64 = load %T.S_Box, ptr %l0
  store i1 false, ptr %d0
  %t65 = load i1, ptr %l8
  %t66 = call i1 @octo_fn_Box.op_and(%T.S_Box %t64, i1 %t65)
  store i1 %t66, ptr %l7
  br label %if_end28
if_else27:
  br label %if_end28
if_end28:
  %t67 = load i1, ptr %l7
  %t68 = zext i1 %t67 to i8
  call void @octo_print_bool(i8 %t68)
  store i1 true, ptr %l9
  store i1 true, ptr %l10
  %t69 = load i1, ptr %l10
  br i1 %t69, label %if_then29, label %if_else30
if_then29:
  br label %if_end31
if_else30:
  %t70 = load %T.S_Box, ptr %l1
  store i1 false, ptr %d1
  %t71 = load i1, ptr %l10
  %t72 = call i1 @octo_fn_Box.op_or(%T.S_Box %t70, i1 %t71)
  store i1 %t72, ptr %l9
  br label %if_end31
if_end31:
  %t73 = load i1, ptr %l9
  %t74 = zext i1 %t73 to i8
  call void @octo_print_bool(i8 %t74)
  store i1 false, ptr %l11
  %t75 = load %T.Str, ptr @.str.val.1
  %t76 = call %T.S_Box @octo_fn_make_box(%T.Str %t75)
  %t77 = load i1, ptr %d12
  br i1 %t77, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d12
  %t78 = load %T.S_Box, ptr %l12
  call void @octo_drop_S_Box(%T.S_Box %t78)
  br label %drop_done33
drop_done33:
  store %T.S_Box %t76, ptr %l12
  store i1 true, ptr %d12
  store i1 true, ptr %l13
  %t79 = load i1, ptr %l13
  br i1 %t79, label %if_then34, label %if_else35
if_then34:
  %t80 = load %T.S_Box, ptr %l12
  store i1 false, ptr %d12
  %t81 = load i1, ptr %l13
  %t82 = call i1 @octo_fn_Box.op_and(%T.S_Box %t80, i1 %t81)
  store i1 %t82, ptr %l11
  br label %if_end36
if_else35:
  br label %if_end36
if_end36:
  %t83 = load i1, ptr %l11
  %t84 = zext i1 %t83 to i8
  call void @octo_print_bool(i8 %t84)
  store i1 false, ptr %l2
  %t85 = load %T.Str, ptr @.str.val.2
  %t86 = insertvalue %T.S_RefBox undef, %T.Str %t85, 0
  %t87 = load i1, ptr %d14
  br i1 %t87, label %drop37, label %drop_done38
drop37:
  store i1 false, ptr %d14
  %t88 = load %T.S_RefBox, ptr %l14
  call void @octo_drop_S_RefBox(%T.S_RefBox %t88)
  br label %drop_done38
drop_done38:
  store %T.S_RefBox %t86, ptr %l14
  store i1 true, ptr %d14
  %t89 = load %T.S_RefBox, ptr %l14
  store i1 false, ptr %d14
  %t90 = load i1, ptr %d3
  br i1 %t90, label %drop39, label %drop_done40
drop39:
  store i1 false, ptr %d3
  %t91 = load %T.S_RefBox, ptr %l3
  call void @octo_drop_S_RefBox(%T.S_RefBox %t91)
  br label %drop_done40
drop_done40:
  store %T.S_RefBox %t89, ptr %l3
  store i1 true, ptr %d3
  store i1 false, ptr %l15
  %t92 = load i1, ptr %l2
  store i1 %t92, ptr %l16
  %t93 = load i1, ptr %l16
  br i1 %t93, label %if_then41, label %if_else42
if_then41:
  %t94 = call i1 @octo_fn_RefBox.op_and(ptr %l3, ptr %l2)
  store i1 %t94, ptr %l15
  br label %if_end43
if_else42:
  br label %if_end43
if_end43:
  %t95 = load i1, ptr %l15
  %t96 = zext i1 %t95 to i8
  call void @octo_print_bool(i8 %t96)
  %t97 = load %T.Str, ptr @.str.val.3
  %t98 = insertvalue %T.S_MutBox undef, %T.Str %t97, 0
  %t99 = load i1, ptr %d17
  br i1 %t99, label %drop44, label %drop_done45
drop44:
  store i1 false, ptr %d17
  %t100 = load %T.S_MutBox, ptr %l17
  call void @octo_drop_S_MutBox(%T.S_MutBox %t100)
  br label %drop_done45
drop_done45:
  store %T.S_MutBox %t98, ptr %l17
  store i1 true, ptr %d17
  %t101 = load %T.S_MutBox, ptr %l17
  store i1 false, ptr %d17
  %t102 = load i1, ptr %d4
  br i1 %t102, label %drop46, label %drop_done47
drop46:
  store i1 false, ptr %d4
  %t103 = load %T.S_MutBox, ptr %l4
  call void @octo_drop_S_MutBox(%T.S_MutBox %t103)
  br label %drop_done47
drop_done47:
  store %T.S_MutBox %t101, ptr %l4
  store i1 true, ptr %d4
  store i1 true, ptr %l18
  %t104 = load i1, ptr %l2
  store i1 %t104, ptr %l19
  %t105 = load i1, ptr %l19
  br i1 %t105, label %if_then48, label %if_else49
if_then48:
  br label %if_end50
if_else49:
  %t106 = call i1 @octo_fn_MutBox.op_or(ptr %l4, ptr %l2)
  store i1 %t106, ptr %l18
  br label %if_end50
if_end50:
  %t107 = load i1, ptr %l18
  %t108 = zext i1 %t107 to i8
  call void @octo_print_bool(i8 %t108)
  %t109 = insertvalue %T.S_Num undef, i64 3, 0
  store %T.S_Num %t109, ptr %l20
  %t110 = load %T.S_Num, ptr %l20
  %t111 = call i1 @octo_fn_Num.op_and(%T.S_Num %t110, i64 1)
  store i1 %t111, ptr %l21
  %t112 = load i1, ptr %l21
  %t113 = zext i1 %t112 to i8
  call void @octo_print_bool(i8 %t113)
  %t114 = load i1, ptr %d17
  br i1 %t114, label %drop51, label %drop_done52
drop51:
  store i1 false, ptr %d17
  %t115 = load %T.S_MutBox, ptr %l17
  call void @octo_drop_S_MutBox(%T.S_MutBox %t115)
  br label %drop_done52
drop_done52:
  %t116 = load i1, ptr %d14
  br i1 %t116, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d14
  %t117 = load %T.S_RefBox, ptr %l14
  call void @octo_drop_S_RefBox(%T.S_RefBox %t117)
  br label %drop_done54
drop_done54:
  %t118 = load i1, ptr %d12
  br i1 %t118, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d12
  %t119 = load %T.S_Box, ptr %l12
  call void @octo_drop_S_Box(%T.S_Box %t119)
  br label %drop_done56
drop_done56:
  %t120 = load i1, ptr %d6
  br i1 %t120, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d6
  %t121 = load %T.S_Box, ptr %l6
  call void @octo_drop_S_Box(%T.S_Box %t121)
  br label %drop_done58
drop_done58:
  %t122 = load i1, ptr %d5
  br i1 %t122, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d5
  %t123 = load %T.S_Box, ptr %l5
  call void @octo_drop_S_Box(%T.S_Box %t123)
  br label %drop_done60
drop_done60:
  %t124 = load i1, ptr %d4
  br i1 %t124, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d4
  %t125 = load %T.S_MutBox, ptr %l4
  call void @octo_drop_S_MutBox(%T.S_MutBox %t125)
  br label %drop_done62
drop_done62:
  %t126 = load i1, ptr %d3
  br i1 %t126, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d3
  %t127 = load %T.S_RefBox, ptr %l3
  call void @octo_drop_S_RefBox(%T.S_RefBox %t127)
  br label %drop_done64
drop_done64:
  %t128 = load i1, ptr %d1
  br i1 %t128, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d1
  %t129 = load %T.S_Box, ptr %l1
  call void @octo_drop_S_Box(%T.S_Box %t129)
  br label %drop_done66
drop_done66:
  %t130 = load i1, ptr %d0
  br i1 %t130, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d0
  %t131 = load %T.S_Box, ptr %l0
  call void @octo_drop_S_Box(%T.S_Box %t131)
  br label %drop_done68
drop_done68:
  ret void
}

define i32 @main() {
entry:
  call void @octo_fn_main()
  call void @octo_runtime_finish()
  ret i32 0
}
