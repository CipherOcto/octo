; ModuleID = 'octo'
source_filename = "octo"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.T_2_Int__Bool = type { i64, i1 }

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


define i64 @octo_fn_classify(%T.T_2_Int__Bool %arg0) {
entry:
  %l0 = alloca %T.T_2_Int__Bool
  %l1 = alloca %T.T_2_Int__Bool
  %l2 = alloca i1
  %l3 = alloca i64
  %l4 = alloca i1
  %l5 = alloca i1
  %l6 = alloca i1
  %l7 = alloca i1
  %l8 = alloca i64
  %l9 = alloca i1
  %l10 = alloca i1
  %l11 = alloca i1
  %l12 = alloca i64
  %l13 = alloca i64
  store %T.T_2_Int__Bool %arg0, ptr %l0
  %t0 = load %T.T_2_Int__Bool, ptr %l0
  store %T.T_2_Int__Bool %t0, ptr %l1
  store i1 false, ptr %l2
  %t1 = load %T.T_2_Int__Bool, ptr %l1
  %t2 = extractvalue %T.T_2_Int__Bool %t1, 0
  store i64 %t2, ptr %l3
  %t3 = load i64, ptr %l3
  %t4 = icmp eq i64 %t3, 1
  store i1 %t4, ptr %l4
  %t5 = load i1, ptr %l4
  br i1 %t5, label %if_then0, label %if_else1
if_then0:
  %t6 = load %T.T_2_Int__Bool, ptr %l1
  %t7 = extractvalue %T.T_2_Int__Bool %t6, 1
  store i1 %t7, ptr %l5
  %t8 = load i1, ptr %l5
  %t9 = icmp eq i1 %t8, true
  store i1 %t9, ptr %l6
  %t10 = load i1, ptr %l6
  store i1 %t10, ptr %l2
  br label %if_end2
if_else1:
  br label %if_end2
if_end2:
  %t11 = load i1, ptr %l2
  store i1 %t11, ptr %l7
  %t12 = load i1, ptr %l7
  br i1 %t12, label %if_then3, label %if_else4
if_then3:
  %t13 = load %T.T_2_Int__Bool, ptr %l1
  %t14 = extractvalue %T.T_2_Int__Bool %t13, 0
  %t15 = extractvalue %T.T_2_Int__Bool %t13, 1
  store i64 1, ptr %l8
  %t16 = load i64, ptr %l8
  ret i64 %t16
if_else4:
  %t17 = load %T.T_2_Int__Bool, ptr %l1
  %t18 = extractvalue %T.T_2_Int__Bool %t17, 1
  store i1 %t18, ptr %l9
  %t19 = load i1, ptr %l9
  %t20 = icmp eq i1 %t19, false
  store i1 %t20, ptr %l10
  %t21 = load i1, ptr %l10
  store i1 %t21, ptr %l11
  %t22 = load i1, ptr %l11
  br i1 %t22, label %if_then6, label %if_else7
if_then6:
  %t23 = load %T.T_2_Int__Bool, ptr %l1
  %t24 = extractvalue %T.T_2_Int__Bool %t23, 0
  %t25 = extractvalue %T.T_2_Int__Bool %t23, 1
  store i64 2, ptr %l12
  %t26 = load i64, ptr %l12
  ret i64 %t26
if_else7:
  %t27 = load %T.T_2_Int__Bool, ptr %l1
  store i64 3, ptr %l13
  %t28 = load i64, ptr %l13
  ret i64 %t28
}
define void @octo_fn_main() {
entry:
  %l0 = alloca %T.T_2_Int__Bool
  %l1 = alloca i64
  %t29 = insertvalue %T.T_2_Int__Bool undef, i64 1, 0
  %t30 = insertvalue %T.T_2_Int__Bool %t29, i1 true, 1
  store %T.T_2_Int__Bool %t30, ptr %l0
  %t31 = load %T.T_2_Int__Bool, ptr %l0
  %t32 = call i64 @octo_fn_classify(%T.T_2_Int__Bool %t31)
  store i64 %t32, ptr %l1
  %t33 = load i64, ptr %l1
  call void @octo_print_int(i64 %t33)
  ret void
}

define i32 @main() {
entry:
  call void @octo_fn_main()
  call void @octo_runtime_finish()
  ret i32 0
}
