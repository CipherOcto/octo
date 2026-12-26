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

@.trap.0 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_modules/input.snake:5:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [79 x i8] c"tests/ui/ir_modules/lib/geom.snake:8:14: runtime error: integer overflow in `*`", align 1
@.trap.2 = private unnamed_addr constant [80 x i8] c"tests/ui/ir_modules/lib/geom.snake:11:27: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [80 x i8] c"tests/ui/ir_modules/lib/geom.snake:14:14: runtime error: integer overflow in `*`", align 1


define i64 @snake_fn_helper(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t0 = load i64, ptr %l0
  %t1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t0, i64 10)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 76)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %t6 = insertvalue %T.S_Point undef, i64 2, 0
  %t7 = insertvalue %T.S_Point %t6, i64 3, 1
  store %T.S_Point %t7, ptr %l1
  %t8 = load %T.S_Point, ptr %l1
  store %T.S_Point %t8, ptr %l0
  %t9 = call i64 @snake_fn_m4_geom_Point.sum(ptr %l0)
  store i64 %t9, ptr %l2
  %t10 = load i64, ptr %l2
  %t11 = call i64 @snake_fn_helper(i64 %t10)
  store i64 %t11, ptr %l3
  %t12 = load i64, ptr %l3
  call void @snake_print_int(i64 %t12)
  %t13 = call i64 @snake_fn_m4_geom_scaled(i64 4)
  store i64 %t13, ptr %l4
  %t14 = load i64, ptr %l4
  call void @snake_print_int(i64 %t14)
  ret void
}
define i64 @snake_fn_m4_geom_helper(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t15 = load i64, ptr %l0
  %t16 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t15, i64 2)
  %t17 = extractvalue { i64, i1 } %t16, 0
  %t18 = extractvalue { i64, i1 } %t16, 1
  br i1 %t18, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 79)
  unreachable
ok3:
  store i64 %t17, ptr %l1
  %t19 = load i64, ptr %l1
  store i64 %t19, ptr %l2
  %t20 = load i64, ptr %l2
  ret i64 %t20
}
define i64 @snake_fn_m4_geom_Point.sum(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  store ptr %arg0, ptr %l0
  %t21 = load ptr, ptr %l0
  %t22 = load %T.S_Point, ptr %t21
  %t23 = extractvalue %T.S_Point %t22, 0
  store i64 %t23, ptr %l1
  %t24 = load i64, ptr %l1
  %t25 = call i64 @snake_fn_m4_geom_helper(i64 %t24)
  store i64 %t25, ptr %l2
  %t26 = load ptr, ptr %l0
  %t27 = load %T.S_Point, ptr %t26
  %t28 = extractvalue %T.S_Point %t27, 1
  store i64 %t28, ptr %l3
  %t29 = load i64, ptr %l2
  %t30 = load i64, ptr %l3
  %t31 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t29, i64 %t30)
  %t32 = extractvalue { i64, i1 } %t31, 0
  %t33 = extractvalue { i64, i1 } %t31, 1
  br i1 %t33, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 80)
  unreachable
ok5:
  store i64 %t32, ptr %l4
  %t34 = load i64, ptr %l4
  store i64 %t34, ptr %l5
  %t35 = load i64, ptr %l5
  ret i64 %t35
}
define i64 @snake_fn_m4_geom_scaled(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t36 = load i64, ptr %l0
  %t37 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t36, i64 3)
  %t38 = extractvalue { i64, i1 } %t37, 0
  %t39 = extractvalue { i64, i1 } %t37, 1
  br i1 %t39, label %trap6, label %ok7
trap6:
  call void @snake_abort(ptr @.trap.3, i64 80)
  unreachable
ok7:
  store i64 %t38, ptr %l1
  %t40 = load i64, ptr %l1
  store i64 %t40, ptr %l2
  %t41 = load i64, ptr %l2
  ret i64 %t41
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
