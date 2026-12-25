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

@.trap.0 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_swap/input.snake:11:13: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_swap/input.snake:11:17: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_swap/input.snake:11:23: runtime error: integer overflow in `+`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca %T.S_Point
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i64
  %t0 = insertvalue %T.S_Point undef, i64 1, 0
  %t1 = insertvalue %T.S_Point %t0, i64 2, 1
  store %T.S_Point %t1, ptr %l3
  %t2 = load %T.S_Point, ptr %l3
  store %T.S_Point %t2, ptr %l0
  store i64 3, ptr %l1
  store i64 4, ptr %l2
  %t3 = load i64, ptr %l1
  %t4 = load i64, ptr %l2
  store i64 %t4, ptr %l1
  store i64 %t3, ptr %l2
  %t5 = getelementptr %T.S_Point, ptr %l0, i32 0, i32 0
  %t6 = getelementptr %T.S_Point, ptr %l0, i32 0, i32 1
  %t7 = load i64, ptr %t5
  %t8 = load i64, ptr %t6
  store i64 %t8, ptr %t5
  store i64 %t7, ptr %t6
  %t9 = load i64, ptr %l1
  %t10 = load i64, ptr %l2
  %t11 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t9, i64 %t10)
  %t12 = extractvalue { i64, i1 } %t11, 0
  %t13 = extractvalue { i64, i1 } %t11, 1
  br i1 %t13, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 74)
  unreachable
ok1:
  store i64 %t12, ptr %l4
  %t14 = load %T.S_Point, ptr %l0
  %t15 = extractvalue %T.S_Point %t14, 0
  store i64 %t15, ptr %l5
  %t16 = load i64, ptr %l4
  %t17 = load i64, ptr %l5
  %t18 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t16, i64 %t17)
  %t19 = extractvalue { i64, i1 } %t18, 0
  %t20 = extractvalue { i64, i1 } %t18, 1
  br i1 %t20, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 74)
  unreachable
ok3:
  store i64 %t19, ptr %l6
  %t21 = load %T.S_Point, ptr %l0
  %t22 = extractvalue %T.S_Point %t21, 1
  store i64 %t22, ptr %l7
  %t23 = load i64, ptr %l6
  %t24 = load i64, ptr %l7
  %t25 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t23, i64 %t24)
  %t26 = extractvalue { i64, i1 } %t25, 0
  %t27 = extractvalue { i64, i1 } %t25, 1
  br i1 %t27, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 74)
  unreachable
ok5:
  store i64 %t26, ptr %l8
  %t28 = load i64, ptr %l8
  call void @snake_print_int(i64 %t28)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
