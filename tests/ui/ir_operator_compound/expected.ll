; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Vec2 = type { i64, i64 }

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

@.trap.0 = private unnamed_addr constant [86 x i8] c"tests/ui/ir_operator_compound/input.snake:6:21: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [86 x i8] c"tests/ui/ir_operator_compound/input.snake:7:21: runtime error: integer overflow in `+`", align 1


define void @snake_fn_Vec2.op_iadd(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Vec2, ptr %t0
  %t2 = extractvalue %T.S_Vec2 %t1, 0
  store i64 %t2, ptr %l2
  %t3 = load ptr, ptr %l1
  %t4 = load %T.S_Vec2, ptr %t3
  %t5 = extractvalue %T.S_Vec2 %t4, 0
  store i64 %t5, ptr %l3
  %t6 = load i64, ptr %l2
  %t7 = load i64, ptr %l3
  %t8 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t6, i64 %t7)
  %t9 = extractvalue { i64, i1 } %t8, 0
  %t10 = extractvalue { i64, i1 } %t8, 1
  br i1 %t10, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 86)
  unreachable
ok1:
  store i64 %t9, ptr %l4
  %t11 = load i64, ptr %l4
  %t12 = load ptr, ptr %l0
  %t13 = getelementptr %T.S_Vec2, ptr %t12, i32 0, i32 0
  store i64 %t11, ptr %t13
  %t14 = load ptr, ptr %l0
  %t15 = load %T.S_Vec2, ptr %t14
  %t16 = extractvalue %T.S_Vec2 %t15, 1
  store i64 %t16, ptr %l5
  %t17 = load ptr, ptr %l1
  %t18 = load %T.S_Vec2, ptr %t17
  %t19 = extractvalue %T.S_Vec2 %t18, 1
  store i64 %t19, ptr %l6
  %t20 = load i64, ptr %l5
  %t21 = load i64, ptr %l6
  %t22 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t20, i64 %t21)
  %t23 = extractvalue { i64, i1 } %t22, 0
  %t24 = extractvalue { i64, i1 } %t22, 1
  br i1 %t24, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 86)
  unreachable
ok3:
  store i64 %t23, ptr %l7
  %t25 = load i64, ptr %l7
  %t26 = load ptr, ptr %l0
  %t27 = getelementptr %T.S_Vec2, ptr %t26, i32 0, i32 1
  store i64 %t25, ptr %t27
  ret void
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Vec2
  %l1 = alloca %T.S_Vec2
  %l2 = alloca %T.S_Vec2
  %l3 = alloca %T.S_Vec2
  %l4 = alloca i64
  %t28 = insertvalue %T.S_Vec2 undef, i64 1, 0
  %t29 = insertvalue %T.S_Vec2 %t28, i64 2, 1
  store %T.S_Vec2 %t29, ptr %l2
  %t30 = load %T.S_Vec2, ptr %l2
  store %T.S_Vec2 %t30, ptr %l0
  %t31 = insertvalue %T.S_Vec2 undef, i64 3, 0
  %t32 = insertvalue %T.S_Vec2 %t31, i64 4, 1
  store %T.S_Vec2 %t32, ptr %l3
  %t33 = load %T.S_Vec2, ptr %l3
  store %T.S_Vec2 %t33, ptr %l1
  call void @snake_fn_Vec2.op_iadd(ptr %l0, ptr %l1)
  %t34 = load %T.S_Vec2, ptr %l0
  %t35 = extractvalue %T.S_Vec2 %t34, 0
  store i64 %t35, ptr %l4
  %t36 = load i64, ptr %l4
  call void @snake_print_int(i64 %t36)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
