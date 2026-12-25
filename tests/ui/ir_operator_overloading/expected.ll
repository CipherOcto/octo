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

@.trap.0 = private unnamed_addr constant [89 x i8] c"tests/ui/ir_operator_overloading/input.snake:6:25: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [89 x i8] c"tests/ui/ir_operator_overloading/input.snake:6:43: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [90 x i8] c"tests/ui/ir_operator_overloading/input.snake:12:15: runtime error: integer overflow in `+`", align 1


define %T.S_Point @snake_fn_Point.op_add(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca %T.S_Point
  %l9 = alloca %T.S_Point
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Point, ptr %t0
  %t2 = extractvalue %T.S_Point %t1, 0
  store i64 %t2, ptr %l2
  %t3 = load ptr, ptr %l1
  %t4 = load %T.S_Point, ptr %t3
  %t5 = extractvalue %T.S_Point %t4, 0
  store i64 %t5, ptr %l3
  %t6 = load i64, ptr %l2
  %t7 = load i64, ptr %l3
  %t8 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t6, i64 %t7)
  %t9 = extractvalue { i64, i1 } %t8, 0
  %t10 = extractvalue { i64, i1 } %t8, 1
  br i1 %t10, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 89)
  unreachable
ok1:
  store i64 %t9, ptr %l4
  %t11 = load ptr, ptr %l0
  %t12 = load %T.S_Point, ptr %t11
  %t13 = extractvalue %T.S_Point %t12, 1
  store i64 %t13, ptr %l5
  %t14 = load ptr, ptr %l1
  %t15 = load %T.S_Point, ptr %t14
  %t16 = extractvalue %T.S_Point %t15, 1
  store i64 %t16, ptr %l6
  %t17 = load i64, ptr %l5
  %t18 = load i64, ptr %l6
  %t19 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t17, i64 %t18)
  %t20 = extractvalue { i64, i1 } %t19, 0
  %t21 = extractvalue { i64, i1 } %t19, 1
  br i1 %t21, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 89)
  unreachable
ok3:
  store i64 %t20, ptr %l7
  %t22 = load i64, ptr %l4
  %t23 = insertvalue %T.S_Point undef, i64 %t22, 0
  %t24 = load i64, ptr %l7
  %t25 = insertvalue %T.S_Point %t23, i64 %t24, 1
  store %T.S_Point %t25, ptr %l8
  %t26 = load %T.S_Point, ptr %l8
  store %T.S_Point %t26, ptr %l9
  %t27 = load %T.S_Point, ptr %l9
  ret %T.S_Point %t27
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %l2 = alloca %T.S_Point
  %l3 = alloca %T.S_Point
  %l4 = alloca %T.S_Point
  %l5 = alloca %T.S_Point
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i64
  %t28 = insertvalue %T.S_Point undef, i64 1, 0
  %t29 = insertvalue %T.S_Point %t28, i64 2, 1
  store %T.S_Point %t29, ptr %l3
  %t30 = load %T.S_Point, ptr %l3
  store %T.S_Point %t30, ptr %l0
  %t31 = insertvalue %T.S_Point undef, i64 3, 0
  %t32 = insertvalue %T.S_Point %t31, i64 4, 1
  store %T.S_Point %t32, ptr %l4
  %t33 = load %T.S_Point, ptr %l4
  store %T.S_Point %t33, ptr %l1
  %t34 = call %T.S_Point @snake_fn_Point.op_add(ptr %l0, ptr %l1)
  store %T.S_Point %t34, ptr %l5
  %t35 = load %T.S_Point, ptr %l5
  store %T.S_Point %t35, ptr %l2
  %t36 = load %T.S_Point, ptr %l2
  %t37 = extractvalue %T.S_Point %t36, 0
  store i64 %t37, ptr %l6
  %t38 = load %T.S_Point, ptr %l2
  %t39 = extractvalue %T.S_Point %t38, 1
  store i64 %t39, ptr %l7
  %t40 = load i64, ptr %l6
  %t41 = load i64, ptr %l7
  %t42 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t40, i64 %t41)
  %t43 = extractvalue { i64, i1 } %t42, 0
  %t44 = extractvalue { i64, i1 } %t42, 1
  br i1 %t44, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 90)
  unreachable
ok5:
  store i64 %t43, ptr %l8
  %t45 = load i64, ptr %l8
  call void @snake_print_int(i64 %t45)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
