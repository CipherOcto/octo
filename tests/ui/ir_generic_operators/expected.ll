; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Box$I = type { i64 }
%T.S_Gate$I = type { i1 }
%T.S_Tag = type { i64 }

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
@.str.1 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 0, i1 false }, align 8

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

define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Box$I
  %l1 = alloca %T.S_Box$I
  %l2 = alloca %T.S_Box$I
  %l3 = alloca %T.S_Box$I
  %l4 = alloca %T.S_Gate$I
  %l5 = alloca %T.S_Tag
  %l6 = alloca %T.S_Box$I
  %l7 = alloca %T.S_Box$I
  %l8 = alloca %T.S_Box$I
  %l9 = alloca %T.S_Box$I
  %l10 = alloca i64
  %l11 = alloca i1
  %l12 = alloca i1
  %l13 = alloca i1
  %l14 = alloca %T.S_Box$I
  %l15 = alloca i64
  %l16 = alloca i64
  %l17 = alloca i64
  %l18 = alloca %T.S_Gate$I
  %l19 = alloca i1
  %l20 = alloca i1
  %l21 = alloca %T.S_Tag
  %l22 = alloca i64
  %l23 = alloca %T.Str
  %l24 = alloca i64
  %l25 = alloca %T.S_Box$I
  %l26 = alloca i64
  %d23 = alloca i1
  store i1 false, ptr %d23
  %t0 = insertvalue %T.S_Box$I undef, i64 2, 0
  store %T.S_Box$I %t0, ptr %l7
  %t1 = load %T.S_Box$I, ptr %l7
  store %T.S_Box$I %t1, ptr %l0
  %t2 = insertvalue %T.S_Box$I undef, i64 3, 0
  store %T.S_Box$I %t2, ptr %l8
  %t3 = load %T.S_Box$I, ptr %l8
  store %T.S_Box$I %t3, ptr %l1
  %t4 = call %T.S_Box$I @snake_fn_Box.op_add__I(ptr %l0, ptr %l1)
  store %T.S_Box$I %t4, ptr %l9
  %t5 = load %T.S_Box$I, ptr %l9
  store %T.S_Box$I %t5, ptr %l2
  %t6 = load %T.S_Box$I, ptr %l2
  %t7 = extractvalue %T.S_Box$I %t6, 0
  store i64 %t7, ptr %l10
  %t8 = load i64, ptr %l10
  call void @snake_print_int(i64 %t8)
  %t9 = call i1 @snake_fn_Box.op_eq__I(ptr %l0, ptr %l1)
  store i1 %t9, ptr %l11
  %t10 = load i1, ptr %l11
  %t11 = zext i1 %t10 to i8
  call void @snake_print_bool(i8 %t11)
  %t12 = call i1 @snake_fn_Box.op_eq__I(ptr %l0, ptr %l1)
  store i1 %t12, ptr %l12
  %t13 = load i1, ptr %l12
  %t14 = xor i1 %t13, true
  store i1 %t14, ptr %l13
  %t15 = load i1, ptr %l13
  %t16 = zext i1 %t15 to i8
  call void @snake_print_bool(i8 %t16)
  %t17 = call %T.S_Box$I @snake_fn_Box.op_neg__I(ptr %l0)
  store %T.S_Box$I %t17, ptr %l14
  %t18 = load %T.S_Box$I, ptr %l14
  store %T.S_Box$I %t18, ptr %l3
  %t19 = load %T.S_Box$I, ptr %l3
  %t20 = extractvalue %T.S_Box$I %t19, 0
  store i64 %t20, ptr %l15
  %t21 = load i64, ptr %l15
  call void @snake_print_int(i64 %t21)
  call void @snake_fn_Box.op_iadd__I(ptr %l0, ptr %l1)
  %t22 = load %T.S_Box$I, ptr %l0
  %t23 = extractvalue %T.S_Box$I %t22, 0
  store i64 %t23, ptr %l16
  %t24 = load i64, ptr %l16
  call void @snake_print_int(i64 %t24)
  %t25 = call i64 @snake_fn_Box.op_radd__I(ptr %l0, i64 5)
  store i64 %t25, ptr %l17
  %t26 = load i64, ptr %l17
  call void @snake_print_int(i64 %t26)
  %t27 = insertvalue %T.S_Gate$I undef, i1 true, 0
  store %T.S_Gate$I %t27, ptr %l18
  %t28 = load %T.S_Gate$I, ptr %l18
  store %T.S_Gate$I %t28, ptr %l4
  store i1 false, ptr %l19
  store i1 false, ptr %l20
  %t29 = load i1, ptr %l20
  br i1 %t29, label %if_then0, label %if_else1
if_then0:
  %t30 = load i1, ptr %l20
  %t31 = call i1 @snake_fn_Gate.op_rand__I(ptr %l4, i1 %t30)
  store i1 %t31, ptr %l19
  br label %if_end2
if_else1:
  br label %if_end2
if_end2:
  %t32 = load i1, ptr %l19
  %t33 = zext i1 %t32 to i8
  call void @snake_print_bool(i8 %t33)
  %t34 = insertvalue %T.S_Tag undef, i64 5, 0
  store %T.S_Tag %t34, ptr %l21
  %t35 = load %T.S_Tag, ptr %l21
  store %T.S_Tag %t35, ptr %l5
  %t36 = call i64 @snake_fn_Tag.op_add__B(ptr %l5, i1 true)
  store i64 %t36, ptr %l22
  %t37 = load i64, ptr %l22
  call void @snake_print_int(i64 %t37)
  %t38 = load %T.Str, ptr @.str.val.0
  %t39 = load %T.Str, ptr @.str.val.1
  %t40 = extractvalue %T.Str %t38, 0
  %t41 = extractvalue %T.Str %t38, 1
  %t42 = extractvalue %T.Str %t39, 0
  %t43 = extractvalue %T.Str %t39, 1
  %t44 = add i64 %t41, %t43
  %t45 = call ptr @snake_str_concat(ptr %t40, i64 %t41, ptr %t42, i64 %t43)
  %t46 = insertvalue %T.Str undef, ptr %t45, 0
  %t47 = insertvalue %T.Str %t46, i64 %t44, 1
  %t48 = insertvalue %T.Str %t47, i1 true, 2
  %t49 = load i1, ptr %d23
  br i1 %t49, label %drop3, label %drop_done4
drop3:
  store i1 false, ptr %d23
  %t50 = load %T.Str, ptr %l23
  call void @snake_drop_Str(%T.Str %t50)
  br label %drop_done4
drop_done4:
  store %T.Str %t48, ptr %l23
  store i1 true, ptr %d23
  %t51 = load %T.Str, ptr %l23
  store i1 false, ptr %d23
  %t52 = call i64 @snake_fn_Tag.op_add__S(ptr %l5, %T.Str %t51)
  store i64 %t52, ptr %l24
  %t53 = load i64, ptr %l24
  call void @snake_print_int(i64 %t53)
  %t54 = load %T.S_Box$I, ptr %l1
  %t55 = call %T.S_Box$I @snake_fn_twice__I(%T.S_Box$I %t54)
  store %T.S_Box$I %t55, ptr %l25
  %t56 = load %T.S_Box$I, ptr %l25
  store %T.S_Box$I %t56, ptr %l6
  %t57 = load %T.S_Box$I, ptr %l6
  %t58 = extractvalue %T.S_Box$I %t57, 0
  store i64 %t58, ptr %l26
  %t59 = load i64, ptr %l26
  call void @snake_print_int(i64 %t59)
  %t60 = load i1, ptr %d23
  br i1 %t60, label %drop5, label %drop_done6
drop5:
  store i1 false, ptr %d23
  %t61 = load %T.Str, ptr %l23
  call void @snake_drop_Str(%T.Str %t61)
  br label %drop_done6
drop_done6:
  ret void
}
define %T.S_Box$I @snake_fn_Box.op_add__I(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  %l3 = alloca %T.S_Box$I
  %l4 = alloca %T.S_Box$I
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t62 = load ptr, ptr %l0
  %t63 = load %T.S_Box$I, ptr %t62
  %t64 = extractvalue %T.S_Box$I %t63, 0
  store i64 %t64, ptr %l2
  %t65 = load i64, ptr %l2
  %t66 = insertvalue %T.S_Box$I undef, i64 %t65, 0
  store %T.S_Box$I %t66, ptr %l3
  %t67 = load %T.S_Box$I, ptr %l3
  store %T.S_Box$I %t67, ptr %l4
  %t68 = load %T.S_Box$I, ptr %l4
  ret %T.S_Box$I %t68
}
define i1 @snake_fn_Box.op_eq__I(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  store i1 true, ptr %l2
  %t69 = load i1, ptr %l2
  ret i1 %t69
}
define %T.S_Box$I @snake_fn_Box.op_neg__I(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca %T.S_Box$I
  %l3 = alloca %T.S_Box$I
  store ptr %arg0, ptr %l0
  %t70 = load ptr, ptr %l0
  %t71 = load %T.S_Box$I, ptr %t70
  %t72 = extractvalue %T.S_Box$I %t71, 0
  store i64 %t72, ptr %l1
  %t73 = load i64, ptr %l1
  %t74 = insertvalue %T.S_Box$I undef, i64 %t73, 0
  store %T.S_Box$I %t74, ptr %l2
  %t75 = load %T.S_Box$I, ptr %l2
  store %T.S_Box$I %t75, ptr %l3
  %t76 = load %T.S_Box$I, ptr %l3
  ret %T.S_Box$I %t76
}
define void @snake_fn_Box.op_iadd__I(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t77 = load ptr, ptr %l1
  %t78 = load %T.S_Box$I, ptr %t77
  %t79 = extractvalue %T.S_Box$I %t78, 0
  store i64 %t79, ptr %l2
  %t80 = load i64, ptr %l2
  %t81 = load ptr, ptr %l0
  %t82 = getelementptr %T.S_Box$I, ptr %t81, i32 0, i32 0
  store i64 %t80, ptr %t82
  ret void
}
define i64 @snake_fn_Box.op_radd__I(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t83 = load i64, ptr %l1
  store i64 %t83, ptr %l2
  %t84 = load i64, ptr %l2
  store i64 %t84, ptr %l3
  %t85 = load i64, ptr %l3
  ret i64 %t85
}
define i1 @snake_fn_Gate.op_rand__I(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  store i1 false, ptr %l2
  %t86 = load i1, ptr %l1
  br i1 %t86, label %if_then7, label %if_else8
if_then7:
  %t87 = load ptr, ptr %l0
  %t88 = load %T.S_Gate$I, ptr %t87
  %t89 = extractvalue %T.S_Gate$I %t88, 0
  store i1 %t89, ptr %l3
  %t90 = load i1, ptr %l3
  store i1 %t90, ptr %l2
  br label %if_end9
if_else8:
  br label %if_end9
if_end9:
  %t91 = load i1, ptr %l2
  store i1 %t91, ptr %l4
  %t92 = load i1, ptr %l4
  ret i1 %t92
}
define i64 @snake_fn_Tag.op_add__B(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  %t93 = load ptr, ptr %l0
  %t94 = load %T.S_Tag, ptr %t93
  %t95 = extractvalue %T.S_Tag %t94, 0
  store i64 %t95, ptr %l2
  %t96 = load i64, ptr %l2
  store i64 %t96, ptr %l3
  %t97 = load i64, ptr %l3
  ret i64 %t97
}
define i64 @snake_fn_Tag.op_add__S(ptr %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca i64
  %d1 = alloca i1
  store i1 false, ptr %d1
  store ptr %arg0, ptr %l0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t98 = load ptr, ptr %l0
  %t99 = load %T.S_Tag, ptr %t98
  %t100 = extractvalue %T.S_Tag %t99, 0
  store i64 %t100, ptr %l2
  %t101 = load i64, ptr %l2
  store i64 %t101, ptr %l3
  %t102 = load i1, ptr %d1
  br i1 %t102, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d1
  %t103 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t103)
  br label %drop_done11
drop_done11:
  %t104 = load i64, ptr %l3
  ret i64 %t104
}
define %T.S_Box$I @snake_fn_twice__I(%T.S_Box$I %arg0) {
entry:
  %l0 = alloca %T.S_Box$I
  %l1 = alloca %T.S_Box$I
  %l2 = alloca %T.S_Box$I
  store %T.S_Box$I %arg0, ptr %l0
  %t105 = call %T.S_Box$I @snake_fn_Box.op_add__I(ptr %l0, ptr %l0)
  store %T.S_Box$I %t105, ptr %l1
  %t106 = load %T.S_Box$I, ptr %l1
  store %T.S_Box$I %t106, ptr %l2
  %t107 = load %T.S_Box$I, ptr %l2
  ret %T.S_Box$I %t107
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
