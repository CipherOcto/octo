; ModuleID = 'octo'
source_filename = "octo"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.T_2_Int__Str = type { i64, %T.Str }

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

@.str.0 = private unnamed_addr constant [2 x i8] c"hi", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 2, i1 false }, align 8
@.str.1 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 0, i1 false }, align 8
@.str.2 = private unnamed_addr constant [3 x i8] c"bye", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 3, i1 false }, align 8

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
define void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_Int__Str %v, 1
  call void @octo_drop_Str(%T.Str %h0)
  ret void
}
define %T.T_2_Int__Str @octo_clone_T_2_Int__Str(%T.T_2_Int__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_Int__Str %v, 0
  %h1 = insertvalue %T.T_2_Int__Str undef, i64 %h0, 0
  %h2 = extractvalue %T.T_2_Int__Str %v, 1
  %h3 = call %T.Str @octo_clone_Str(%T.Str %h2)
  %h4 = insertvalue %T.T_2_Int__Str %h1, %T.Str %h3, 1
  ret %T.T_2_Int__Str %h4
}

define void @octo_fn_main() {
entry:
  %l0 = alloca %T.T_2_Int__Str
  %l1 = alloca i64
  %l2 = alloca %T.Str
  %l3 = alloca i64
  %l4 = alloca %T.Str
  %l5 = alloca %T.T_2_Int__Str
  %l6 = alloca %T.Str
  %l7 = alloca %T.T_2_Int__Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d7 = alloca i1
  store i1 false, ptr %d7
  %t0 = load %T.Str, ptr @.str.val.0
  %t1 = load %T.Str, ptr @.str.val.1
  %t2 = extractvalue %T.Str %t0, 0
  %t3 = extractvalue %T.Str %t0, 1
  %t4 = extractvalue %T.Str %t1, 0
  %t5 = extractvalue %T.Str %t1, 1
  %t6 = add i64 %t3, %t5
  %t7 = call ptr @octo_str_concat(ptr %t2, i64 %t3, ptr %t4, i64 %t5)
  %t8 = insertvalue %T.Str undef, ptr %t7, 0
  %t9 = insertvalue %T.Str %t8, i64 %t6, 1
  %t10 = insertvalue %T.Str %t9, i1 true, 2
  %t11 = load i1, ptr %d4
  br i1 %t11, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d4
  %t12 = load %T.Str, ptr %l4
  call void @octo_drop_Str(%T.Str %t12)
  br label %drop_done1
drop_done1:
  store %T.Str %t10, ptr %l4
  store i1 true, ptr %d4
  %t13 = insertvalue %T.T_2_Int__Str undef, i64 1, 0
  %t14 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t15 = insertvalue %T.T_2_Int__Str %t13, %T.Str %t14, 1
  %t16 = load i1, ptr %d5
  br i1 %t16, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d5
  %t17 = load %T.T_2_Int__Str, ptr %l5
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t17)
  br label %drop_done3
drop_done3:
  store %T.T_2_Int__Str %t15, ptr %l5
  store i1 true, ptr %d5
  %t18 = load %T.T_2_Int__Str, ptr %l5
  store i1 false, ptr %d5
  %t19 = load i1, ptr %d0
  br i1 %t19, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d0
  %t20 = load %T.T_2_Int__Str, ptr %l0
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t20)
  br label %drop_done5
drop_done5:
  store %T.T_2_Int__Str %t18, ptr %l0
  store i1 true, ptr %d0
  %t21 = load %T.T_2_Int__Str, ptr %l0
  store i1 false, ptr %d0
  %t22 = extractvalue %T.T_2_Int__Str %t21, 0
  store i64 %t22, ptr %l1
  %t23 = extractvalue %T.T_2_Int__Str %t21, 1
  store %T.Str %t23, ptr %l2
  store i1 true, ptr %d2
  %t24 = load %T.Str, ptr @.str.val.2
  %t25 = load %T.Str, ptr @.str.val.1
  %t26 = extractvalue %T.Str %t24, 0
  %t27 = extractvalue %T.Str %t24, 1
  %t28 = extractvalue %T.Str %t25, 0
  %t29 = extractvalue %T.Str %t25, 1
  %t30 = add i64 %t27, %t29
  %t31 = call ptr @octo_str_concat(ptr %t26, i64 %t27, ptr %t28, i64 %t29)
  %t32 = insertvalue %T.Str undef, ptr %t31, 0
  %t33 = insertvalue %T.Str %t32, i64 %t30, 1
  %t34 = insertvalue %T.Str %t33, i1 true, 2
  %t35 = load i1, ptr %d6
  br i1 %t35, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d6
  %t36 = load %T.Str, ptr %l6
  call void @octo_drop_Str(%T.Str %t36)
  br label %drop_done7
drop_done7:
  store %T.Str %t34, ptr %l6
  store i1 true, ptr %d6
  %t37 = insertvalue %T.T_2_Int__Str undef, i64 2, 0
  %t38 = load %T.Str, ptr %l6
  store i1 false, ptr %d6
  %t39 = insertvalue %T.T_2_Int__Str %t37, %T.Str %t38, 1
  %t40 = load i1, ptr %d7
  br i1 %t40, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d7
  %t41 = load %T.T_2_Int__Str, ptr %l7
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t41)
  br label %drop_done9
drop_done9:
  store %T.T_2_Int__Str %t39, ptr %l7
  store i1 true, ptr %d7
  %t42 = load %T.T_2_Int__Str, ptr %l7
  store i1 false, ptr %d7
  %t43 = extractvalue %T.T_2_Int__Str %t42, 0
  store i64 %t43, ptr %l3
  %t44 = extractvalue %T.T_2_Int__Str %t42, 1
  call void @octo_drop_Str(%T.Str %t44)
  %t45 = load i64, ptr %l1
  call void @octo_print_int(i64 %t45)
  %t46 = load i64, ptr %l3
  call void @octo_print_int(i64 %t46)
  %t47 = load %T.Str, ptr %l2
  %t48 = extractvalue %T.Str %t47, 0
  %t49 = extractvalue %T.Str %t47, 1
  call void @octo_print(ptr %t48, i64 %t49)
  %t50 = load i1, ptr %d7
  br i1 %t50, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d7
  %t51 = load %T.T_2_Int__Str, ptr %l7
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t51)
  br label %drop_done11
drop_done11:
  %t52 = load i1, ptr %d6
  br i1 %t52, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d6
  %t53 = load %T.Str, ptr %l6
  call void @octo_drop_Str(%T.Str %t53)
  br label %drop_done13
drop_done13:
  %t54 = load i1, ptr %d5
  br i1 %t54, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d5
  %t55 = load %T.T_2_Int__Str, ptr %l5
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t55)
  br label %drop_done15
drop_done15:
  %t56 = load i1, ptr %d4
  br i1 %t56, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d4
  %t57 = load %T.Str, ptr %l4
  call void @octo_drop_Str(%T.Str %t57)
  br label %drop_done17
drop_done17:
  %t58 = load i1, ptr %d2
  br i1 %t58, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d2
  %t59 = load %T.Str, ptr %l2
  call void @octo_drop_Str(%T.Str %t59)
  br label %drop_done19
drop_done19:
  %t60 = load i1, ptr %d0
  br i1 %t60, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d0
  %t61 = load %T.T_2_Int__Str, ptr %l0
  call void @octo_drop_T_2_Int__Str(%T.T_2_Int__Str %t61)
  br label %drop_done21
drop_done21:
  ret void
}

define i32 @main() {
entry:
  call void @octo_fn_main()
  call void @octo_runtime_finish()
  ret i32 0
}
