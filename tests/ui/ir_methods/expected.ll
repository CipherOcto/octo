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

@.trap.0 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_methods/input.snake:6:19: runtime error: integer overflow in `+`", align 1


define i64 @snake_fn_Point.norm(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store ptr %arg0, ptr %l0
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Point, ptr %t0
  %t2 = extractvalue %T.S_Point %t1, 0
  store i64 %t2, ptr %l1
  %t3 = load ptr, ptr %l0
  %t4 = load %T.S_Point, ptr %t3
  %t5 = extractvalue %T.S_Point %t4, 1
  store i64 %t5, ptr %l2
  %t6 = load i64, ptr %l1
  %t7 = load i64, ptr %l2
  %t8 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t6, i64 %t7)
  %t9 = extractvalue { i64, i1 } %t8, 0
  %t10 = extractvalue { i64, i1 } %t8, 1
  br i1 %t10, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 76)
  unreachable
ok1:
  store i64 %t9, ptr %l3
  %t11 = load i64, ptr %l3
  store i64 %t11, ptr %l4
  %t12 = load i64, ptr %l4
  ret i64 %t12
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %l2 = alloca i64
  %t13 = insertvalue %T.S_Point undef, i64 1, 0
  %t14 = insertvalue %T.S_Point %t13, i64 2, 1
  store %T.S_Point %t14, ptr %l1
  %t15 = load %T.S_Point, ptr %l1
  store %T.S_Point %t15, ptr %l0
  %t16 = call i64 @snake_fn_Point.norm(ptr %l0)
  store i64 %t16, ptr %l2
  %t17 = load i64, ptr %l2
  call void @snake_print_int(i64 %t17)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
