; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Crate_0 = type {}
%T.E_Crate = type { i64, %T.P_E_Crate_0 }
%T.P_O_Str_0 = type { %T.Str }
%T.P_O_Str_1 = type {}
%T.O_Str = type { i64, %T.P_O_Str_0, %T.P_O_Str_1 }
%T.S_Box = type { i64 }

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
@.str.2 = private unnamed_addr constant [4 x i8] c"none", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 4, i1 false }, align 8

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
define void @snake_drop_O_Str(%T.O_Str %v) {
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
define %T.O_Str @snake_clone_O_Str(%T.O_Str %v) {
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

define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Box
  %l1 = alloca %T.E_Crate
  %l2 = alloca %T.O_Str
  %l3 = alloca %T.Str
  %l4 = alloca %T.S_Box
  %l5 = alloca %T.E_Crate
  %l6 = alloca i64
  %l7 = alloca i1
  %l8 = alloca %T.Str
  %l9 = alloca %T.O_Str
  %l10 = alloca %T.O_Str
  %l11 = alloca i64
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d8 = alloca i1
  store i1 false, ptr %d8
  %d9 = alloca i1
  store i1 false, ptr %d9
  %d10 = alloca i1
  store i1 false, ptr %d10
  %t0 = insertvalue %T.S_Box undef, i64 1, 0
  store %T.S_Box %t0, ptr %l4
  %t1 = load %T.S_Box, ptr %l4
  store %T.S_Box %t1, ptr %l0
  %t2 = insertvalue %T.E_Crate undef, i64 0, 0
  store %T.E_Crate %t2, ptr %l5
  %t3 = load %T.E_Crate, ptr %l5
  store %T.E_Crate %t3, ptr %l1
  %t4 = call i64 @snake_fn_Box.get__I(ptr %l0, i64 4)
  store i64 %t4, ptr %l6
  %t5 = load i64, ptr %l6
  call void @snake_print_int(i64 %t5)
  %t6 = call i1 @snake_fn_Box.get__B(ptr %l0, i1 true)
  store i1 %t6, ptr %l7
  %t7 = load i1, ptr %l7
  %t8 = zext i1 %t7 to i8
  call void @snake_print_bool(i8 %t8)
  %t9 = load %T.Str, ptr @.str.val.0
  %t10 = load %T.Str, ptr @.str.val.1
  %t11 = extractvalue %T.Str %t9, 0
  %t12 = extractvalue %T.Str %t9, 1
  %t13 = extractvalue %T.Str %t10, 0
  %t14 = extractvalue %T.Str %t10, 1
  %t15 = add i64 %t12, %t14
  %t16 = call ptr @snake_str_concat(ptr %t11, i64 %t12, ptr %t13, i64 %t14)
  %t17 = insertvalue %T.Str undef, ptr %t16, 0
  %t18 = insertvalue %T.Str %t17, i64 %t15, 1
  %t19 = insertvalue %T.Str %t18, i1 true, 2
  %t20 = load i1, ptr %d8
  br i1 %t20, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d8
  %t21 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t21)
  br label %drop_done1
drop_done1:
  store %T.Str %t19, ptr %l8
  store i1 true, ptr %d8
  %t22 = load %T.Str, ptr %l8
  store i1 false, ptr %d8
  %t23 = call %T.O_Str @snake_fn_Box.make__S(%T.Str %t22)
  %t24 = load i1, ptr %d9
  br i1 %t24, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d9
  %t25 = load %T.O_Str, ptr %l9
  call void @snake_drop_O_Str(%T.O_Str %t25)
  br label %drop_done3
drop_done3:
  store %T.O_Str %t23, ptr %l9
  store i1 true, ptr %d9
  %t26 = load %T.O_Str, ptr %l9
  store i1 false, ptr %d9
  %t27 = load i1, ptr %d2
  br i1 %t27, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d2
  %t28 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t28)
  br label %drop_done5
drop_done5:
  store %T.O_Str %t26, ptr %l2
  store i1 true, ptr %d2
  %t29 = load %T.O_Str, ptr %l2
  store i1 false, ptr %d2
  %t30 = load i1, ptr %d10
  br i1 %t30, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d10
  %t31 = load %T.O_Str, ptr %l10
  call void @snake_drop_O_Str(%T.O_Str %t31)
  br label %drop_done7
drop_done7:
  store %T.O_Str %t29, ptr %l10
  store i1 true, ptr %d10
  %t32 = load %T.O_Str, ptr %l10
  %t33 = extractvalue %T.O_Str %t32, 0
  %t34 = icmp eq i64 %t33, 0
  br i1 %t34, label %match_arm9, label %match_next10
match_arm9:
  %t35 = extractvalue %T.O_Str %t32, 1
  %t36 = extractvalue %T.P_O_Str_0 %t35, 0
  store %T.Str %t36, ptr %l3
  store i1 true, ptr %d3
  %t37 = load %T.Str, ptr %l3
  %t38 = extractvalue %T.Str %t37, 0
  %t39 = extractvalue %T.Str %t37, 1
  call void @snake_print(ptr %t38, i64 %t39)
  %t40 = load i1, ptr %d3
  br i1 %t40, label %drop11, label %drop_done12
drop11:
  store i1 false, ptr %d3
  %t41 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t41)
  br label %drop_done12
drop_done12:
  br label %match_end8
match_next10:
  br label %match_arm13
match_arm13:
  %t42 = load %T.Str, ptr @.str.val.2
  %t43 = extractvalue %T.Str %t42, 0
  %t44 = extractvalue %T.Str %t42, 1
  call void @snake_print(ptr %t43, i64 %t44)
  br label %match_end8
match_end8:
  %t45 = call i64 @snake_fn_Crate.value__I(ptr %l1, i64 9)
  store i64 %t45, ptr %l11
  %t46 = load i64, ptr %l11
  call void @snake_print_int(i64 %t46)
  %t47 = load i1, ptr %d9
  br i1 %t47, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d9
  %t48 = load %T.O_Str, ptr %l9
  call void @snake_drop_O_Str(%T.O_Str %t48)
  br label %drop_done15
drop_done15:
  %t49 = load i1, ptr %d8
  br i1 %t49, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d8
  %t50 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t50)
  br label %drop_done17
drop_done17:
  %t51 = load i1, ptr %d2
  br i1 %t51, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d2
  %t52 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t52)
  br label %drop_done19
drop_done19:
  ret void
}
define i64 @snake_fn_Box.get__I(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t53 = load i64, ptr %l1
  store i64 %t53, ptr %l2
  %t54 = load i64, ptr %l2
  ret i64 %t54
}
define i1 @snake_fn_Box.get__B(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  %t55 = load i1, ptr %l1
  store i1 %t55, ptr %l2
  %t56 = load i1, ptr %l2
  ret i1 %t56
}
define %T.O_Str @snake_fn_Box.make__S(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.O_Str
  %l2 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t57 = load %T.Str, ptr %l0
  store i1 false, ptr %d0
  %t58 = insertvalue %T.P_O_Str_0 undef, %T.Str %t57, 0
  %t59 = insertvalue %T.O_Str undef, i64 0, 0
  %t60 = insertvalue %T.O_Str %t59, %T.P_O_Str_0 %t58, 1
  %t61 = load i1, ptr %d1
  br i1 %t61, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d1
  %t62 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t62)
  br label %drop_done21
drop_done21:
  store %T.O_Str %t60, ptr %l1
  store i1 true, ptr %d1
  %t63 = load %T.O_Str, ptr %l1
  store i1 false, ptr %d1
  %t64 = load i1, ptr %d2
  br i1 %t64, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d2
  %t65 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t65)
  br label %drop_done23
drop_done23:
  store %T.O_Str %t63, ptr %l2
  store i1 true, ptr %d2
  %t66 = load i1, ptr %d1
  br i1 %t66, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d1
  %t67 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t67)
  br label %drop_done25
drop_done25:
  %t68 = load i1, ptr %d0
  br i1 %t68, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d0
  %t69 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t69)
  br label %drop_done27
drop_done27:
  %t70 = load %T.O_Str, ptr %l2
  ret %T.O_Str %t70
}
define i64 @snake_fn_Crate.value__I(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t71 = load i64, ptr %l1
  store i64 %t71, ptr %l2
  %t72 = load i64, ptr %l2
  ret i64 %t72
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
