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

@.trap.0 = private unnamed_addr constant [90 x i8] c"tests/ui/ir_associated_functions/input.snake:10:15: runtime error: integer overflow in `+`", align 1


define %T.S_Point @snake_fn_Point.origin() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %t0 = insertvalue %T.S_Point undef, i64 0, 0
  %t1 = insertvalue %T.S_Point %t0, i64 0, 1
  store %T.S_Point %t1, ptr %l0
  %t2 = load %T.S_Point, ptr %l0
  store %T.S_Point %t2, ptr %l1
  %t3 = load %T.S_Point, ptr %l1
  ret %T.S_Point %t3
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.S_Point
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %t4 = call %T.S_Point @snake_fn_Point.origin()
  store %T.S_Point %t4, ptr %l1
  %t5 = load %T.S_Point, ptr %l1
  store %T.S_Point %t5, ptr %l0
  %t6 = load %T.S_Point, ptr %l0
  %t7 = extractvalue %T.S_Point %t6, 0
  store i64 %t7, ptr %l2
  %t8 = load %T.S_Point, ptr %l0
  %t9 = extractvalue %T.S_Point %t8, 1
  store i64 %t9, ptr %l3
  %t10 = load i64, ptr %l2
  %t11 = load i64, ptr %l3
  %t12 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t10, i64 %t11)
  %t13 = extractvalue { i64, i1 } %t12, 0
  %t14 = extractvalue { i64, i1 } %t12, 1
  br i1 %t14, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 90)
  unreachable
ok1:
  store i64 %t13, ptr %l4
  %t15 = load i64, ptr %l4
  call void @snake_print_int(i64 %t15)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
