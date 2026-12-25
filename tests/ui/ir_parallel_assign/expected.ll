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

@.trap.0 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_assign/input.snake:11:21: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_assign/input.snake:12:13: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_assign/input.snake:12:17: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_assign/input.snake:12:21: runtime error: integer overflow in `+`", align 1
@.trap.4 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_assign/input.snake:12:27: runtime error: integer overflow in `+`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca %T.S_Point
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i64
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca i64
  %l13 = alloca i64
  %l14 = alloca i64
  %l15 = alloca i64
  %l16 = alloca i64
  %l17 = alloca i64
  %t0 = insertvalue %T.S_Point undef, i64 1, 0
  %t1 = insertvalue %T.S_Point %t0, i64 2, 1
  store %T.S_Point %t1, ptr %l4
  %t2 = load %T.S_Point, ptr %l4
  store %T.S_Point %t2, ptr %l0
  store i64 3, ptr %l1
  store i64 4, ptr %l2
  store i64 5, ptr %l3
  %t3 = load i64, ptr %l3
  store i64 %t3, ptr %l5
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l6
  %t5 = load i64, ptr %l2
  store i64 %t5, ptr %l7
  %t6 = load i64, ptr %l5
  store i64 %t6, ptr %l1
  %t7 = load i64, ptr %l6
  store i64 %t7, ptr %l2
  %t8 = load i64, ptr %l7
  store i64 %t8, ptr %l3
  %t9 = load i64, ptr %l1
  store i64 %t9, ptr %l8
  %t10 = load %T.S_Point, ptr %l0
  %t11 = extractvalue %T.S_Point %t10, 0
  store i64 %t11, ptr %l9
  %t12 = load i64, ptr %l9
  %t13 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t12, i64 1)
  %t14 = extractvalue { i64, i1 } %t13, 0
  %t15 = extractvalue { i64, i1 } %t13, 1
  br i1 %t15, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 85)
  unreachable
ok1:
  store i64 %t14, ptr %l10
  %t16 = load i64, ptr %l10
  store i64 %t16, ptr %l11
  %t17 = load i64, ptr %l8
  %t18 = getelementptr %T.S_Point, ptr %l0, i32 0, i32 0
  store i64 %t17, ptr %t18
  %t19 = load i64, ptr %l11
  store i64 %t19, ptr %l1
  %t20 = load i64, ptr %l1
  %t21 = load i64, ptr %l2
  %t22 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t20, i64 %t21)
  %t23 = extractvalue { i64, i1 } %t22, 0
  %t24 = extractvalue { i64, i1 } %t22, 1
  br i1 %t24, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 85)
  unreachable
ok3:
  store i64 %t23, ptr %l12
  %t25 = load i64, ptr %l12
  %t26 = load i64, ptr %l3
  %t27 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t25, i64 %t26)
  %t28 = extractvalue { i64, i1 } %t27, 0
  %t29 = extractvalue { i64, i1 } %t27, 1
  br i1 %t29, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 85)
  unreachable
ok5:
  store i64 %t28, ptr %l13
  %t30 = load %T.S_Point, ptr %l0
  %t31 = extractvalue %T.S_Point %t30, 0
  store i64 %t31, ptr %l14
  %t32 = load i64, ptr %l13
  %t33 = load i64, ptr %l14
  %t34 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t32, i64 %t33)
  %t35 = extractvalue { i64, i1 } %t34, 0
  %t36 = extractvalue { i64, i1 } %t34, 1
  br i1 %t36, label %trap6, label %ok7
trap6:
  call void @snake_abort(ptr @.trap.3, i64 85)
  unreachable
ok7:
  store i64 %t35, ptr %l15
  %t37 = load %T.S_Point, ptr %l0
  %t38 = extractvalue %T.S_Point %t37, 1
  store i64 %t38, ptr %l16
  %t39 = load i64, ptr %l15
  %t40 = load i64, ptr %l16
  %t41 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t39, i64 %t40)
  %t42 = extractvalue { i64, i1 } %t41, 0
  %t43 = extractvalue { i64, i1 } %t41, 1
  br i1 %t43, label %trap8, label %ok9
trap8:
  call void @snake_abort(ptr @.trap.4, i64 85)
  unreachable
ok9:
  store i64 %t42, ptr %l17
  %t44 = load i64, ptr %l17
  call void @snake_print_int(i64 %t44)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
