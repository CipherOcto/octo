; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Wrap = type { i64 }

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

@.trap.0 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_compound_reverse/input.snake:5:19: runtime error: integer overflow in `+`", align 1


define i64 @snake_fn_Wrap.op_radd(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Wrap, ptr %t0
  %t2 = extractvalue %T.S_Wrap %t1, 0
  store i64 %t2, ptr %l2
  %t3 = load i64, ptr %l2
  %t4 = load i64, ptr %l1
  %t5 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t3, i64 %t4)
  %t6 = extractvalue { i64, i1 } %t5, 0
  %t7 = extractvalue { i64, i1 } %t5, 1
  br i1 %t7, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 85)
  unreachable
ok1:
  store i64 %t6, ptr %l3
  %t8 = load i64, ptr %l3
  store i64 %t8, ptr %l4
  %t9 = load i64, ptr %l4
  ret i64 %t9
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Wrap
  %l1 = alloca i64
  %l2 = alloca %T.S_Wrap
  %l3 = alloca i64
  %t10 = insertvalue %T.S_Wrap undef, i64 5, 0
  store %T.S_Wrap %t10, ptr %l2
  %t11 = load %T.S_Wrap, ptr %l2
  store %T.S_Wrap %t11, ptr %l0
  store i64 10, ptr %l1
  %t12 = load i64, ptr %l1
  %t13 = call i64 @snake_fn_Wrap.op_radd(ptr %l0, i64 %t12)
  store i64 %t13, ptr %l3
  %t14 = load i64, ptr %l3
  store i64 %t14, ptr %l1
  %t15 = load i64, ptr %l1
  call void @snake_print_int(i64 %t15)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
