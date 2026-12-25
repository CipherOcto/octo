; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Point = type { i64 }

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

@.trap.0 = private unnamed_addr constant [86 x i8] c"tests/ui/ir_compound_fallback/input.snake:5:25: runtime error: integer overflow in `+`", align 1


define %T.S_Point @snake_fn_Point.op_add(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca %T.S_Point
  %l6 = alloca %T.S_Point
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
  call void @snake_abort(ptr @.trap.0, i64 86)
  unreachable
ok1:
  store i64 %t9, ptr %l4
  %t11 = load i64, ptr %l4
  %t12 = insertvalue %T.S_Point undef, i64 %t11, 0
  store %T.S_Point %t12, ptr %l5
  %t13 = load %T.S_Point, ptr %l5
  store %T.S_Point %t13, ptr %l6
  %t14 = load %T.S_Point, ptr %l6
  ret %T.S_Point %t14
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %l2 = alloca %T.S_Point
  %l3 = alloca %T.S_Point
  %l4 = alloca %T.S_Point
  %l5 = alloca i64
  %t15 = insertvalue %T.S_Point undef, i64 1, 0
  store %T.S_Point %t15, ptr %l2
  %t16 = load %T.S_Point, ptr %l2
  store %T.S_Point %t16, ptr %l0
  %t17 = insertvalue %T.S_Point undef, i64 2, 0
  store %T.S_Point %t17, ptr %l3
  %t18 = load %T.S_Point, ptr %l3
  store %T.S_Point %t18, ptr %l1
  %t19 = call %T.S_Point @snake_fn_Point.op_add(ptr %l0, ptr %l1)
  store %T.S_Point %t19, ptr %l4
  %t20 = load %T.S_Point, ptr %l4
  store %T.S_Point %t20, ptr %l0
  %t21 = load %T.S_Point, ptr %l0
  %t22 = extractvalue %T.S_Point %t21, 0
  store i64 %t22, ptr %l5
  %t23 = load i64, ptr %l5
  call void @snake_print_int(i64 %t23)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
