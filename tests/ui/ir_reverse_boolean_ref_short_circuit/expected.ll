; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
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

@.str.0 = private unnamed_addr constant [8 x i8] c"RAND_REF", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 8, i1 false }, align 8
@.str.1 = private unnamed_addr constant [7 x i8] c"ROR_REF", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 7, i1 false }, align 8
@.str.2 = private unnamed_addr constant [8 x i8] c"MUT_RAND", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 8, i1 false }, align 8
@.str.3 = private unnamed_addr constant [7 x i8] c"MUT_ROR", align 1
@.str.val.3 = private unnamed_addr constant %T.Str { ptr @.str.3, i64 7, i1 false }, align 8
@.str.4 = private unnamed_addr constant [8 x i8] c"INT_RAND", align 1
@.str.val.4 = private unnamed_addr constant %T.Str { ptr @.str.4, i64 8, i1 false }, align 8
@.str.5 = private unnamed_addr constant [8 x i8] c"MAKE_REF", align 1
@.str.val.5 = private unnamed_addr constant %T.Str { ptr @.str.5, i64 8, i1 false }, align 8
@.str.6 = private unnamed_addr constant [8 x i8] c"MAKE_MUT", align 1
@.str.val.6 = private unnamed_addr constant %T.Str { ptr @.str.6, i64 8, i1 false }, align 8
@.str.7 = private unnamed_addr constant [1 x i8] c"a", align 1
@.str.val.7 = private unnamed_addr constant %T.Str { ptr @.str.7, i64 1, i1 false }, align 8
@.str.8 = private unnamed_addr constant [1 x i8] c"b", align 1
@.str.val.8 = private unnamed_addr constant %T.Str { ptr @.str.8, i64 1, i1 false }, align 8
@.str.9 = private unnamed_addr constant [1 x i8] c"c", align 1
@.str.val.9 = private unnamed_addr constant %T.Str { ptr @.str.9, i64 1, i1 false }, align 8
@.str.10 = private unnamed_addr constant [1 x i8] c"d", align 1
@.str.val.10 = private unnamed_addr constant %T.Str { ptr @.str.10, i64 1, i1 false }, align 8
@.str.11 = private unnamed_addr constant [1 x i8] c"e", align 1
@.str.val.11 = private unnamed_addr constant %T.Str { ptr @.str.11, i64 1, i1 false }, align 8
@.str.12 = private unnamed_addr constant [1 x i8] c"f", align 1
@.str.val.12 = private unnamed_addr constant %T.Str { ptr @.str.12, i64 1, i1 false }, align 8
@.str.13 = private unnamed_addr constant [1 x i8] c"g", align 1
@.str.val.13 = private unnamed_addr constant %T.Str { ptr @.str.13, i64 1, i1 false }, align 8
@.str.14 = private unnamed_addr constant [1 x i8] c"h", align 1
@.str.val.14 = private unnamed_addr constant %T.Str { ptr @.str.14, i64 1, i1 false }, align 8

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

define i1 @snake_fn_RefBox.op_rand(%T.S_RefBox %arg0, ptr %arg1) {
entry:
  %l0 = alloca %T.S_RefBox
  %l1 = alloca ptr
  %l2 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.S_RefBox %arg0, ptr %l0
  store i1 true, ptr %d0
  store ptr %arg1, ptr %l1
  %t0 = load %T.Str, ptr @.str.val.0
  %t1 = extractvalue %T.Str %t0, 0
  %t2 = extractvalue %T.Str %t0, 1
  call void @snake_print(ptr %t1, i64 %t2)
  %t3 = load ptr, ptr %l1
  %t4 = load i1, ptr %t3
  store i1 %t4, ptr %l2
  %t5 = load i1, ptr %d0
  br i1 %t5, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d0
  %t6 = load %T.S_RefBox, ptr %l0
  call void @snake_drop_S_RefBox(%T.S_RefBox %t6)
  br label %drop_done1
drop_done1:
  %t7 = load i1, ptr %l2
  ret i1 %t7
}
define i1 @snake_fn_RefBox.op_ror(%T.S_RefBox %arg0, ptr %arg1) {
entry:
  %l0 = alloca %T.S_RefBox
  %l1 = alloca ptr
  %l2 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.S_RefBox %arg0, ptr %l0
  store i1 true, ptr %d0
  store ptr %arg1, ptr %l1
  %t8 = load %T.Str, ptr @.str.val.1
  %t9 = extractvalue %T.Str %t8, 0
  %t10 = extractvalue %T.Str %t8, 1
  call void @snake_print(ptr %t9, i64 %t10)
  %t11 = load ptr, ptr %l1
  %t12 = load i1, ptr %t11
  store i1 %t12, ptr %l2
  %t13 = load i1, ptr %d0
  br i1 %t13, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d0
  %t14 = load %T.S_RefBox, ptr %l0
  call void @snake_drop_S_RefBox(%T.S_RefBox %t14)
  br label %drop_done3
drop_done3:
  %t15 = load i1, ptr %l2
  ret i1 %t15
}
define i1 @snake_fn_MutBox.op_rand(%T.S_MutBox %arg0, ptr %arg1) {
entry:
  %l0 = alloca %T.S_MutBox
  %l1 = alloca ptr
  %l2 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.S_MutBox %arg0, ptr %l0
  store i1 true, ptr %d0
  store ptr %arg1, ptr %l1
  %t16 = load %T.Str, ptr @.str.val.2
  %t17 = extractvalue %T.Str %t16, 0
  %t18 = extractvalue %T.Str %t16, 1
  call void @snake_print(ptr %t17, i64 %t18)
  %t19 = load ptr, ptr %l1
  %t20 = load i1, ptr %t19
  store i1 %t20, ptr %l2
  %t21 = load i1, ptr %d0
  br i1 %t21, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d0
  %t22 = load %T.S_MutBox, ptr %l0
  call void @snake_drop_S_MutBox(%T.S_MutBox %t22)
  br label %drop_done5
drop_done5:
  %t23 = load i1, ptr %l2
  ret i1 %t23
}
define i1 @snake_fn_MutBox.op_ror(%T.S_MutBox %arg0, ptr %arg1) {
entry:
  %l0 = alloca %T.S_MutBox
  %l1 = alloca ptr
  %l2 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.S_MutBox %arg0, ptr %l0
  store i1 true, ptr %d0
  store ptr %arg1, ptr %l1
  %t24 = load %T.Str, ptr @.str.val.3
  %t25 = extractvalue %T.Str %t24, 0
  %t26 = extractvalue %T.Str %t24, 1
  call void @snake_print(ptr %t25, i64 %t26)
  %t27 = load ptr, ptr %l1
  %t28 = load i1, ptr %t27
  store i1 %t28, ptr %l2
  %t29 = load i1, ptr %d0
  br i1 %t29, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d0
  %t30 = load %T.S_MutBox, ptr %l0
  call void @snake_drop_S_MutBox(%T.S_MutBox %t30)
  br label %drop_done7
drop_done7:
  %t31 = load i1, ptr %l2
  ret i1 %t31
}
define i1 @snake_fn_Num.op_rand(%T.S_Num %arg0, i64 %arg1) {
entry:
  %l0 = alloca %T.S_Num
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  store %T.S_Num %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t32 = load %T.Str, ptr @.str.val.4
  %t33 = extractvalue %T.Str %t32, 0
  %t34 = extractvalue %T.Str %t32, 1
  call void @snake_print(ptr %t33, i64 %t34)
  %t35 = load i64, ptr %l1
  %t36 = icmp sgt i64 %t35, 0
  store i1 %t36, ptr %l2
  %t37 = load i1, ptr %l2
  store i1 %t37, ptr %l3
  %t38 = load i1, ptr %l3
  ret i1 %t38
}
define %T.S_RefBox @snake_fn_make_ref(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.S_RefBox
  %l2 = alloca %T.S_RefBox
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t39 = load %T.Str, ptr @.str.val.5
  %t40 = extractvalue %T.Str %t39, 0
  %t41 = extractvalue %T.Str %t39, 1
  call void @snake_print(ptr %t40, i64 %t41)
  %t42 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t43 = insertvalue %T.S_RefBox undef, %T.Str %t42, 0
  %t44 = load i1, ptr %d1
  br i1 %t44, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t45 = load %T.S_RefBox, ptr %l1
  call void @snake_drop_S_RefBox(%T.S_RefBox %t45)
  br label %drop_done9
drop_done9:
  store %T.S_RefBox %t43, ptr %l1
  store i1 true, ptr %d1
  %t46 = load %T.S_RefBox, ptr %l1
  store i1 false, ptr %d1
  %t47 = load i1, ptr %d2
  br i1 %t47, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d2
  %t48 = load %T.S_RefBox, ptr %l2
  call void @snake_drop_S_RefBox(%T.S_RefBox %t48)
  br label %drop_done11
drop_done11:
  store %T.S_RefBox %t46, ptr %l2
  store i1 true, ptr %d2
  %t49 = load i1, ptr %d1
  br i1 %t49, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d1
  %t50 = load %T.S_RefBox, ptr %l1
  call void @snake_drop_S_RefBox(%T.S_RefBox %t50)
  br label %drop_done13
drop_done13:
  %t51 = load i1, ptr %d0
  br i1 %t51, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d0
  %t52 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t52)
  br label %drop_done15
drop_done15:
  %t53 = load %T.S_RefBox, ptr %l2
  ret %T.S_RefBox %t53
}
define %T.S_MutBox @snake_fn_make_mut(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.S_MutBox
  %l2 = alloca %T.S_MutBox
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t54 = load %T.Str, ptr @.str.val.6
  %t55 = extractvalue %T.Str %t54, 0
  %t56 = extractvalue %T.Str %t54, 1
  call void @snake_print(ptr %t55, i64 %t56)
  %t57 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t58 = insertvalue %T.S_MutBox undef, %T.Str %t57, 0
  %t59 = load i1, ptr %d1
  br i1 %t59, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d1
  %t60 = load %T.S_MutBox, ptr %l1
  call void @snake_drop_S_MutBox(%T.S_MutBox %t60)
  br label %drop_done17
drop_done17:
  store %T.S_MutBox %t58, ptr %l1
  store i1 true, ptr %d1
  %t61 = load %T.S_MutBox, ptr %l1
  store i1 false, ptr %d1
  %t62 = load i1, ptr %d2
  br i1 %t62, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d2
  %t63 = load %T.S_MutBox, ptr %l2
  call void @snake_drop_S_MutBox(%T.S_MutBox %t63)
  br label %drop_done19
drop_done19:
  store %T.S_MutBox %t61, ptr %l2
  store i1 true, ptr %d2
  %t64 = load i1, ptr %d1
  br i1 %t64, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d1
  %t65 = load %T.S_MutBox, ptr %l1
  call void @snake_drop_S_MutBox(%T.S_MutBox %t65)
  br label %drop_done21
drop_done21:
  %t66 = load i1, ptr %d0
  br i1 %t66, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d0
  %t67 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t67)
  br label %drop_done23
drop_done23:
  %t68 = load %T.S_MutBox, ptr %l2
  ret %T.S_MutBox %t68
}
define void @snake_fn_main() {
entry:
  %l0 = alloca i1
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  %l5 = alloca i1
  %l6 = alloca i1
  %l7 = alloca i1
  %l8 = alloca i1
  %l9 = alloca i1
  %l10 = alloca %T.S_RefBox
  %l11 = alloca i1
  %l12 = alloca i1
  %l13 = alloca %T.S_RefBox
  %l14 = alloca i1
  %l15 = alloca i1
  %l16 = alloca %T.S_RefBox
  %l17 = alloca i1
  %l18 = alloca i1
  %l19 = alloca %T.S_RefBox
  %l20 = alloca i1
  %l21 = alloca i1
  %l22 = alloca %T.S_MutBox
  %l23 = alloca i1
  %l24 = alloca i1
  %l25 = alloca %T.S_MutBox
  %l26 = alloca i1
  %l27 = alloca i1
  %l28 = alloca %T.S_MutBox
  %l29 = alloca i1
  %l30 = alloca i1
  %l31 = alloca %T.S_MutBox
  %l32 = alloca %T.S_Num
  %l33 = alloca i1
  %d10 = alloca i1
  store i1 false, ptr %d10
  %d13 = alloca i1
  store i1 false, ptr %d13
  %d16 = alloca i1
  store i1 false, ptr %d16
  %d19 = alloca i1
  store i1 false, ptr %d19
  %d22 = alloca i1
  store i1 false, ptr %d22
  %d25 = alloca i1
  store i1 false, ptr %d25
  %d28 = alloca i1
  store i1 false, ptr %d28
  %d31 = alloca i1
  store i1 false, ptr %d31
  store i1 false, ptr %l0
  store i1 false, ptr %l8
  %t69 = load i1, ptr %l0
  store i1 %t69, ptr %l9
  %t70 = load i1, ptr %l9
  br i1 %t70, label %if_then24, label %if_else25
if_then24:
  %t71 = load %T.Str, ptr @.str.val.7
  %t72 = call %T.S_RefBox @snake_fn_make_ref(%T.Str %t71)
  %t73 = load i1, ptr %d10
  br i1 %t73, label %drop27, label %drop_done28
drop27:
  store i1 false, ptr %d10
  %t74 = load %T.S_RefBox, ptr %l10
  call void @snake_drop_S_RefBox(%T.S_RefBox %t74)
  br label %drop_done28
drop_done28:
  store %T.S_RefBox %t72, ptr %l10
  store i1 true, ptr %d10
  %t75 = load %T.S_RefBox, ptr %l10
  store i1 false, ptr %d10
  %t76 = call i1 @snake_fn_RefBox.op_rand(%T.S_RefBox %t75, ptr %l0)
  store i1 %t76, ptr %l8
  %t77 = load i1, ptr %d10
  br i1 %t77, label %drop29, label %drop_done30
drop29:
  store i1 false, ptr %d10
  %t78 = load %T.S_RefBox, ptr %l10
  call void @snake_drop_S_RefBox(%T.S_RefBox %t78)
  br label %drop_done30
drop_done30:
  br label %if_end26
if_else25:
  br label %if_end26
if_end26:
  %t79 = load i1, ptr %l8
  %t80 = zext i1 %t79 to i8
  call void @snake_print_bool(i8 %t80)
  store i1 true, ptr %l1
  store i1 true, ptr %l11
  %t81 = load i1, ptr %l1
  store i1 %t81, ptr %l12
  %t82 = load i1, ptr %l12
  br i1 %t82, label %if_then31, label %if_else32
if_then31:
  br label %if_end33
if_else32:
  %t83 = load %T.Str, ptr @.str.val.8
  %t84 = call %T.S_RefBox @snake_fn_make_ref(%T.Str %t83)
  %t85 = load i1, ptr %d13
  br i1 %t85, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d13
  %t86 = load %T.S_RefBox, ptr %l13
  call void @snake_drop_S_RefBox(%T.S_RefBox %t86)
  br label %drop_done35
drop_done35:
  store %T.S_RefBox %t84, ptr %l13
  store i1 true, ptr %d13
  %t87 = load %T.S_RefBox, ptr %l13
  store i1 false, ptr %d13
  %t88 = call i1 @snake_fn_RefBox.op_ror(%T.S_RefBox %t87, ptr %l1)
  store i1 %t88, ptr %l11
  %t89 = load i1, ptr %d13
  br i1 %t89, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d13
  %t90 = load %T.S_RefBox, ptr %l13
  call void @snake_drop_S_RefBox(%T.S_RefBox %t90)
  br label %drop_done37
drop_done37:
  br label %if_end33
if_end33:
  %t91 = load i1, ptr %l11
  %t92 = zext i1 %t91 to i8
  call void @snake_print_bool(i8 %t92)
  store i1 false, ptr %l2
  store i1 true, ptr %l14
  %t93 = load i1, ptr %l2
  store i1 %t93, ptr %l15
  %t94 = load i1, ptr %l15
  br i1 %t94, label %if_then38, label %if_else39
if_then38:
  br label %if_end40
if_else39:
  %t95 = load %T.Str, ptr @.str.val.9
  %t96 = call %T.S_RefBox @snake_fn_make_ref(%T.Str %t95)
  %t97 = load i1, ptr %d16
  br i1 %t97, label %drop41, label %drop_done42
drop41:
  store i1 false, ptr %d16
  %t98 = load %T.S_RefBox, ptr %l16
  call void @snake_drop_S_RefBox(%T.S_RefBox %t98)
  br label %drop_done42
drop_done42:
  store %T.S_RefBox %t96, ptr %l16
  store i1 true, ptr %d16
  %t99 = load %T.S_RefBox, ptr %l16
  store i1 false, ptr %d16
  %t100 = call i1 @snake_fn_RefBox.op_ror(%T.S_RefBox %t99, ptr %l2)
  store i1 %t100, ptr %l14
  %t101 = load i1, ptr %d16
  br i1 %t101, label %drop43, label %drop_done44
drop43:
  store i1 false, ptr %d16
  %t102 = load %T.S_RefBox, ptr %l16
  call void @snake_drop_S_RefBox(%T.S_RefBox %t102)
  br label %drop_done44
drop_done44:
  br label %if_end40
if_end40:
  %t103 = load i1, ptr %l14
  %t104 = zext i1 %t103 to i8
  call void @snake_print_bool(i8 %t104)
  store i1 true, ptr %l3
  store i1 false, ptr %l17
  %t105 = load i1, ptr %l3
  store i1 %t105, ptr %l18
  %t106 = load i1, ptr %l18
  br i1 %t106, label %if_then45, label %if_else46
if_then45:
  %t107 = load %T.Str, ptr @.str.val.10
  %t108 = call %T.S_RefBox @snake_fn_make_ref(%T.Str %t107)
  %t109 = load i1, ptr %d19
  br i1 %t109, label %drop48, label %drop_done49
drop48:
  store i1 false, ptr %d19
  %t110 = load %T.S_RefBox, ptr %l19
  call void @snake_drop_S_RefBox(%T.S_RefBox %t110)
  br label %drop_done49
drop_done49:
  store %T.S_RefBox %t108, ptr %l19
  store i1 true, ptr %d19
  %t111 = load %T.S_RefBox, ptr %l19
  store i1 false, ptr %d19
  %t112 = call i1 @snake_fn_RefBox.op_rand(%T.S_RefBox %t111, ptr %l3)
  store i1 %t112, ptr %l17
  %t113 = load i1, ptr %d19
  br i1 %t113, label %drop50, label %drop_done51
drop50:
  store i1 false, ptr %d19
  %t114 = load %T.S_RefBox, ptr %l19
  call void @snake_drop_S_RefBox(%T.S_RefBox %t114)
  br label %drop_done51
drop_done51:
  br label %if_end47
if_else46:
  br label %if_end47
if_end47:
  %t115 = load i1, ptr %l17
  %t116 = zext i1 %t115 to i8
  call void @snake_print_bool(i8 %t116)
  store i1 false, ptr %l4
  store i1 false, ptr %l20
  %t117 = load i1, ptr %l4
  store i1 %t117, ptr %l21
  %t118 = load i1, ptr %l21
  br i1 %t118, label %if_then52, label %if_else53
if_then52:
  %t119 = load %T.Str, ptr @.str.val.11
  %t120 = call %T.S_MutBox @snake_fn_make_mut(%T.Str %t119)
  %t121 = load i1, ptr %d22
  br i1 %t121, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d22
  %t122 = load %T.S_MutBox, ptr %l22
  call void @snake_drop_S_MutBox(%T.S_MutBox %t122)
  br label %drop_done56
drop_done56:
  store %T.S_MutBox %t120, ptr %l22
  store i1 true, ptr %d22
  %t123 = load %T.S_MutBox, ptr %l22
  store i1 false, ptr %d22
  %t124 = call i1 @snake_fn_MutBox.op_rand(%T.S_MutBox %t123, ptr %l4)
  store i1 %t124, ptr %l20
  %t125 = load i1, ptr %d22
  br i1 %t125, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d22
  %t126 = load %T.S_MutBox, ptr %l22
  call void @snake_drop_S_MutBox(%T.S_MutBox %t126)
  br label %drop_done58
drop_done58:
  br label %if_end54
if_else53:
  br label %if_end54
if_end54:
  %t127 = load i1, ptr %l20
  %t128 = zext i1 %t127 to i8
  call void @snake_print_bool(i8 %t128)
  store i1 true, ptr %l5
  store i1 true, ptr %l23
  %t129 = load i1, ptr %l5
  store i1 %t129, ptr %l24
  %t130 = load i1, ptr %l24
  br i1 %t130, label %if_then59, label %if_else60
if_then59:
  br label %if_end61
if_else60:
  %t131 = load %T.Str, ptr @.str.val.12
  %t132 = call %T.S_MutBox @snake_fn_make_mut(%T.Str %t131)
  %t133 = load i1, ptr %d25
  br i1 %t133, label %drop62, label %drop_done63
drop62:
  store i1 false, ptr %d25
  %t134 = load %T.S_MutBox, ptr %l25
  call void @snake_drop_S_MutBox(%T.S_MutBox %t134)
  br label %drop_done63
drop_done63:
  store %T.S_MutBox %t132, ptr %l25
  store i1 true, ptr %d25
  %t135 = load %T.S_MutBox, ptr %l25
  store i1 false, ptr %d25
  %t136 = call i1 @snake_fn_MutBox.op_ror(%T.S_MutBox %t135, ptr %l5)
  store i1 %t136, ptr %l23
  %t137 = load i1, ptr %d25
  br i1 %t137, label %drop64, label %drop_done65
drop64:
  store i1 false, ptr %d25
  %t138 = load %T.S_MutBox, ptr %l25
  call void @snake_drop_S_MutBox(%T.S_MutBox %t138)
  br label %drop_done65
drop_done65:
  br label %if_end61
if_end61:
  %t139 = load i1, ptr %l23
  %t140 = zext i1 %t139 to i8
  call void @snake_print_bool(i8 %t140)
  store i1 false, ptr %l6
  store i1 true, ptr %l26
  %t141 = load i1, ptr %l6
  store i1 %t141, ptr %l27
  %t142 = load i1, ptr %l27
  br i1 %t142, label %if_then66, label %if_else67
if_then66:
  br label %if_end68
if_else67:
  %t143 = load %T.Str, ptr @.str.val.13
  %t144 = call %T.S_MutBox @snake_fn_make_mut(%T.Str %t143)
  %t145 = load i1, ptr %d28
  br i1 %t145, label %drop69, label %drop_done70
drop69:
  store i1 false, ptr %d28
  %t146 = load %T.S_MutBox, ptr %l28
  call void @snake_drop_S_MutBox(%T.S_MutBox %t146)
  br label %drop_done70
drop_done70:
  store %T.S_MutBox %t144, ptr %l28
  store i1 true, ptr %d28
  %t147 = load %T.S_MutBox, ptr %l28
  store i1 false, ptr %d28
  %t148 = call i1 @snake_fn_MutBox.op_ror(%T.S_MutBox %t147, ptr %l6)
  store i1 %t148, ptr %l26
  %t149 = load i1, ptr %d28
  br i1 %t149, label %drop71, label %drop_done72
drop71:
  store i1 false, ptr %d28
  %t150 = load %T.S_MutBox, ptr %l28
  call void @snake_drop_S_MutBox(%T.S_MutBox %t150)
  br label %drop_done72
drop_done72:
  br label %if_end68
if_end68:
  %t151 = load i1, ptr %l26
  %t152 = zext i1 %t151 to i8
  call void @snake_print_bool(i8 %t152)
  store i1 true, ptr %l7
  store i1 false, ptr %l29
  %t153 = load i1, ptr %l7
  store i1 %t153, ptr %l30
  %t154 = load i1, ptr %l30
  br i1 %t154, label %if_then73, label %if_else74
if_then73:
  %t155 = load %T.Str, ptr @.str.val.14
  %t156 = call %T.S_MutBox @snake_fn_make_mut(%T.Str %t155)
  %t157 = load i1, ptr %d31
  br i1 %t157, label %drop76, label %drop_done77
drop76:
  store i1 false, ptr %d31
  %t158 = load %T.S_MutBox, ptr %l31
  call void @snake_drop_S_MutBox(%T.S_MutBox %t158)
  br label %drop_done77
drop_done77:
  store %T.S_MutBox %t156, ptr %l31
  store i1 true, ptr %d31
  %t159 = load %T.S_MutBox, ptr %l31
  store i1 false, ptr %d31
  %t160 = call i1 @snake_fn_MutBox.op_rand(%T.S_MutBox %t159, ptr %l7)
  store i1 %t160, ptr %l29
  %t161 = load i1, ptr %d31
  br i1 %t161, label %drop78, label %drop_done79
drop78:
  store i1 false, ptr %d31
  %t162 = load %T.S_MutBox, ptr %l31
  call void @snake_drop_S_MutBox(%T.S_MutBox %t162)
  br label %drop_done79
drop_done79:
  br label %if_end75
if_else74:
  br label %if_end75
if_end75:
  %t163 = load i1, ptr %l29
  %t164 = zext i1 %t163 to i8
  call void @snake_print_bool(i8 %t164)
  %t165 = insertvalue %T.S_Num undef, i64 1, 0
  store %T.S_Num %t165, ptr %l32
  %t166 = load %T.S_Num, ptr %l32
  %t167 = call i1 @snake_fn_Num.op_rand(%T.S_Num %t166, i64 1)
  store i1 %t167, ptr %l33
  %t168 = load i1, ptr %l33
  %t169 = zext i1 %t168 to i8
  call void @snake_print_bool(i8 %t169)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
