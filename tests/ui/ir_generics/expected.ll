; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Point = type { i64, i64 }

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
@.str.2 = private unnamed_addr constant [1 x i8] c"y", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 1, i1 false }, align 8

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
  %l0 = alloca %T.Str
  %l1 = alloca %T.S_Point
  %l2 = alloca %T.Str
  %l3 = alloca %T.Str
  %l4 = alloca i64
  %l5 = alloca i1
  %l6 = alloca %T.Str
  %l7 = alloca %T.Str
  %l8 = alloca i64
  %l9 = alloca %T.S_Point
  %l10 = alloca i64
  %l11 = alloca %T.Str
  %l12 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d7 = alloca i1
  store i1 false, ptr %d7
  %d11 = alloca i1
  store i1 false, ptr %d11
  %d12 = alloca i1
  store i1 false, ptr %d12
  %t0 = call i64 @snake_fn_id__I(i64 4)
  store i64 %t0, ptr %l4
  %t1 = load i64, ptr %l4
  call void @snake_print_int(i64 %t1)
  %t2 = call i1 @snake_fn_id__B(i1 true)
  store i1 %t2, ptr %l5
  %t3 = load i1, ptr %l5
  %t4 = zext i1 %t3 to i8
  call void @snake_print_bool(i8 %t4)
  %t5 = load %T.Str, ptr @.str.val.0
  %t6 = load %T.Str, ptr @.str.val.1
  %t7 = extractvalue %T.Str %t5, 0
  %t8 = extractvalue %T.Str %t5, 1
  %t9 = extractvalue %T.Str %t6, 0
  %t10 = extractvalue %T.Str %t6, 1
  %t11 = add i64 %t8, %t10
  %t12 = call ptr @snake_str_concat(ptr %t7, i64 %t8, ptr %t9, i64 %t10)
  %t13 = insertvalue %T.Str undef, ptr %t12, 0
  %t14 = insertvalue %T.Str %t13, i64 %t11, 1
  %t15 = insertvalue %T.Str %t14, i1 true, 2
  %t16 = load i1, ptr %d6
  br i1 %t16, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d6
  %t17 = load %T.Str, ptr %l6
  call void @snake_drop_Str(%T.Str %t17)
  br label %drop_done1
drop_done1:
  store %T.Str %t15, ptr %l6
  store i1 true, ptr %d6
  %t18 = load %T.Str, ptr %l6
  store i1 false, ptr %d6
  %t19 = load i1, ptr %d0
  br i1 %t19, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d0
  %t20 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t20)
  br label %drop_done3
drop_done3:
  store %T.Str %t18, ptr %l0
  store i1 true, ptr %d0
  %t21 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t22 = call %T.Str @snake_fn_id__S(%T.Str %t21)
  %t23 = load i1, ptr %d7
  br i1 %t23, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d7
  %t24 = load %T.Str, ptr %l7
  call void @snake_drop_Str(%T.Str %t24)
  br label %drop_done5
drop_done5:
  store %T.Str %t22, ptr %l7
  store i1 true, ptr %d7
  %t25 = load %T.Str, ptr %l7
  %t26 = extractvalue %T.Str %t25, 0
  %t27 = extractvalue %T.Str %t25, 1
  call void @snake_print(ptr %t26, i64 %t27)
  %t28 = call i64 @snake_fn_pair__I__I(i64 1, i64 2)
  store i64 %t28, ptr %l8
  %t29 = load i64, ptr %l8
  call void @snake_print_int(i64 %t29)
  %t30 = insertvalue %T.S_Point undef, i64 3, 0
  %t31 = insertvalue %T.S_Point %t30, i64 4, 1
  store %T.S_Point %t31, ptr %l9
  %t32 = load %T.S_Point, ptr %l9
  store %T.S_Point %t32, ptr %l1
  %t33 = load %T.S_Point, ptr %l1
  %t34 = call i64 @snake_fn_first__S5_Point(%T.S_Point %t33, i64 5)
  store i64 %t34, ptr %l10
  %t35 = load i64, ptr %l10
  call void @snake_print_int(i64 %t35)
  %t36 = load %T.Str, ptr @.str.val.2
  %t37 = load %T.Str, ptr @.str.val.1
  %t38 = extractvalue %T.Str %t36, 0
  %t39 = extractvalue %T.Str %t36, 1
  %t40 = extractvalue %T.Str %t37, 0
  %t41 = extractvalue %T.Str %t37, 1
  %t42 = add i64 %t39, %t41
  %t43 = call ptr @snake_str_concat(ptr %t38, i64 %t39, ptr %t40, i64 %t41)
  %t44 = insertvalue %T.Str undef, ptr %t43, 0
  %t45 = insertvalue %T.Str %t44, i64 %t42, 1
  %t46 = insertvalue %T.Str %t45, i1 true, 2
  %t47 = load i1, ptr %d11
  br i1 %t47, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d11
  %t48 = load %T.Str, ptr %l11
  call void @snake_drop_Str(%T.Str %t48)
  br label %drop_done7
drop_done7:
  store %T.Str %t46, ptr %l11
  store i1 true, ptr %d11
  %t49 = load %T.Str, ptr %l11
  store i1 false, ptr %d11
  %t50 = load i1, ptr %d2
  br i1 %t50, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d2
  %t51 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t51)
  br label %drop_done9
drop_done9:
  store %T.Str %t49, ptr %l2
  store i1 true, ptr %d2
  %t52 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t53 = call %T.Str @snake_fn_dup__S(%T.Str %t52)
  %t54 = load i1, ptr %d12
  br i1 %t54, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d12
  %t55 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t55)
  br label %drop_done11
drop_done11:
  store %T.Str %t53, ptr %l12
  store i1 true, ptr %d12
  %t56 = load %T.Str, ptr %l12
  store i1 false, ptr %d12
  %t57 = load i1, ptr %d3
  br i1 %t57, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d3
  %t58 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t58)
  br label %drop_done13
drop_done13:
  store %T.Str %t56, ptr %l3
  store i1 true, ptr %d3
  %t59 = load %T.Str, ptr %l3
  %t60 = extractvalue %T.Str %t59, 0
  %t61 = extractvalue %T.Str %t59, 1
  call void @snake_print(ptr %t60, i64 %t61)
  %t62 = load i1, ptr %d12
  br i1 %t62, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d12
  %t63 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t63)
  br label %drop_done15
drop_done15:
  %t64 = load i1, ptr %d11
  br i1 %t64, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d11
  %t65 = load %T.Str, ptr %l11
  call void @snake_drop_Str(%T.Str %t65)
  br label %drop_done17
drop_done17:
  %t66 = load i1, ptr %d7
  br i1 %t66, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d7
  %t67 = load %T.Str, ptr %l7
  call void @snake_drop_Str(%T.Str %t67)
  br label %drop_done19
drop_done19:
  %t68 = load i1, ptr %d6
  br i1 %t68, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d6
  %t69 = load %T.Str, ptr %l6
  call void @snake_drop_Str(%T.Str %t69)
  br label %drop_done21
drop_done21:
  %t70 = load i1, ptr %d3
  br i1 %t70, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d3
  %t71 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t71)
  br label %drop_done23
drop_done23:
  %t72 = load i1, ptr %d2
  br i1 %t72, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d2
  %t73 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t73)
  br label %drop_done25
drop_done25:
  %t74 = load i1, ptr %d0
  br i1 %t74, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d0
  %t75 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t75)
  br label %drop_done27
drop_done27:
  ret void
}
define i64 @snake_fn_id__I(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  store i64 %arg0, ptr %l0
  %t76 = load i64, ptr %l0
  store i64 %t76, ptr %l1
  %t77 = load i64, ptr %l1
  ret i64 %t77
}
define i1 @snake_fn_id__B(i1 %arg0) {
entry:
  %l0 = alloca i1
  %l1 = alloca i1
  store i1 %arg0, ptr %l0
  %t78 = load i1, ptr %l0
  store i1 %t78, ptr %l1
  %t79 = load i1, ptr %l1
  ret i1 %t79
}
define %T.Str @snake_fn_id__S(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t80 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t81 = load i1, ptr %d1
  br i1 %t81, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d1
  %t82 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t82)
  br label %drop_done29
drop_done29:
  store %T.Str %t80, ptr %l1
  store i1 true, ptr %d1
  %t83 = load i1, ptr %d0
  br i1 %t83, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d0
  %t84 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t84)
  br label %drop_done31
drop_done31:
  %t85 = load %T.Str, ptr %l1
  ret %T.Str %t85
}
define i64 @snake_fn_pair__I__I(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t86 = load i64, ptr %l1
  store i64 %t86, ptr %l2
  %t87 = load i64, ptr %l2
  ret i64 %t87
}
define i64 @snake_fn_first__S5_Point(%T.S_Point %arg0, i64 %arg1) {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca i64
  %l2 = alloca i64
  store %T.S_Point %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t88 = load i64, ptr %l1
  store i64 %t88, ptr %l2
  %t89 = load i64, ptr %l2
  ret i64 %t89
}
define %T.Str @snake_fn_dup__S(%T.Str %arg0) {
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
  %t90 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t91 = call %T.Str @snake_fn_id__S(%T.Str %t90)
  %t92 = load i1, ptr %d1
  br i1 %t92, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d1
  %t93 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t93)
  br label %drop_done33
drop_done33:
  store %T.Str %t91, ptr %l1
  store i1 true, ptr %d1
  %t94 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t95 = load i1, ptr %d2
  br i1 %t95, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d2
  %t96 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t96)
  br label %drop_done35
drop_done35:
  store %T.Str %t94, ptr %l2
  store i1 true, ptr %d2
  %t97 = load i1, ptr %d1
  br i1 %t97, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d1
  %t98 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t98)
  br label %drop_done37
drop_done37:
  %t99 = load i1, ptr %d0
  br i1 %t99, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d0
  %t100 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t100)
  br label %drop_done39
drop_done39:
  %t101 = load %T.Str, ptr %l2
  ret %T.Str %t101
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
