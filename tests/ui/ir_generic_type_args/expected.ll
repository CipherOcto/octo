; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Crate_0 = type {}
%T.E_Crate = type { i64, %T.P_E_Crate_0 }
%T.P_O_Int_0 = type { i64 }
%T.P_O_Int_1 = type {}
%T.O_Int = type { i64, %T.P_O_Int_0, %T.P_O_Int_1 }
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

@.trap.0 = private unnamed_addr constant [93 x i8] c"tests/ui/ir_generic_type_args/input.snake:35:19: runtime error: integer overflow in unary `-`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Box
  %l1 = alloca %T.O_Int
  %l2 = alloca i64
  %l3 = alloca %T.E_Crate
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca %T.S_Box
  %l8 = alloca i1
  %l9 = alloca %T.O_Int
  %l10 = alloca %T.O_Int
  %l11 = alloca i64
  %l12 = alloca %T.E_Crate
  %l13 = alloca i64
  %t0 = call i64 @snake_fn_tag__I()
  store i64 %t0, ptr %l4
  %t1 = load i64, ptr %l4
  call void @snake_print_int(i64 %t1)
  %t2 = call i64 @snake_fn_tag__B()
  store i64 %t2, ptr %l5
  %t3 = load i64, ptr %l5
  call void @snake_print_int(i64 %t3)
  %t4 = call i64 @snake_fn_id__I(i64 4)
  store i64 %t4, ptr %l6
  %t5 = load i64, ptr %l6
  call void @snake_print_int(i64 %t5)
  %t6 = insertvalue %T.S_Box undef, i64 1, 0
  store %T.S_Box %t6, ptr %l7
  %t7 = load %T.S_Box, ptr %l7
  store %T.S_Box %t7, ptr %l0
  %t8 = call i1 @snake_fn_Box.get__B(ptr %l0, i1 true)
  store i1 %t8, ptr %l8
  %t9 = load i1, ptr %l8
  %t10 = zext i1 %t9 to i8
  call void @snake_print_bool(i8 %t10)
  %t11 = call %T.O_Int @snake_fn_Box.only__I()
  store %T.O_Int %t11, ptr %l9
  %t12 = load %T.O_Int, ptr %l9
  store %T.O_Int %t12, ptr %l1
  %t13 = load %T.O_Int, ptr %l1
  store %T.O_Int %t13, ptr %l10
  %t14 = load %T.O_Int, ptr %l10
  %t15 = extractvalue %T.O_Int %t14, 0
  %t16 = icmp eq i64 %t15, 0
  br i1 %t16, label %match_arm1, label %match_next2
match_arm1:
  %t17 = extractvalue %T.O_Int %t14, 1
  %t18 = extractvalue %T.P_O_Int_0 %t17, 0
  store i64 %t18, ptr %l2
  %t19 = load i64, ptr %l2
  call void @snake_print_int(i64 %t19)
  br label %match_end0
match_next2:
  br label %match_arm3
match_arm3:
  %t20 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t21 = extractvalue { i64, i1 } %t20, 0
  %t22 = extractvalue { i64, i1 } %t20, 1
  br i1 %t22, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.0, i64 93)
  unreachable
ok5:
  store i64 %t21, ptr %l11
  %t23 = load i64, ptr %l11
  call void @snake_print_int(i64 %t23)
  br label %match_end0
match_end0:
  %t24 = insertvalue %T.E_Crate undef, i64 0, 0
  store %T.E_Crate %t24, ptr %l12
  %t25 = load %T.E_Crate, ptr %l12
  store %T.E_Crate %t25, ptr %l3
  %t26 = call i64 @snake_fn_Crate.value__I(ptr %l3, i64 9)
  store i64 %t26, ptr %l13
  %t27 = load i64, ptr %l13
  call void @snake_print_int(i64 %t27)
  ret void
}
define i64 @snake_fn_tag__I() {
entry:
  %l0 = alloca i64
  store i64 7, ptr %l0
  %t28 = load i64, ptr %l0
  ret i64 %t28
}
define i64 @snake_fn_tag__B() {
entry:
  %l0 = alloca i64
  store i64 7, ptr %l0
  %t29 = load i64, ptr %l0
  ret i64 %t29
}
define i64 @snake_fn_id__I(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  store i64 %arg0, ptr %l0
  %t30 = load i64, ptr %l0
  store i64 %t30, ptr %l1
  %t31 = load i64, ptr %l1
  ret i64 %t31
}
define i1 @snake_fn_Box.get__B(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i1
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  %t32 = load i1, ptr %l1
  store i1 %t32, ptr %l2
  %t33 = load i1, ptr %l2
  ret i1 %t33
}
define %T.O_Int @snake_fn_Box.only__I() {
entry:
  %l0 = alloca %T.O_Int
  %l1 = alloca %T.O_Int
  %t34 = insertvalue %T.O_Int undef, i64 1, 0
  store %T.O_Int %t34, ptr %l0
  %t35 = load %T.O_Int, ptr %l0
  store %T.O_Int %t35, ptr %l1
  %t36 = load %T.O_Int, ptr %l1
  ret %T.O_Int %t36
}
define i64 @snake_fn_Crate.value__I(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t37 = load i64, ptr %l1
  store i64 %t37, ptr %l2
  %t38 = load i64, ptr %l2
  ret i64 %t38
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
