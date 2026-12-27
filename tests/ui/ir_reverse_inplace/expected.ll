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

@.trap.0 = private unnamed_addr constant [84 x i8] c"tests/ui/ir_reverse_inplace/input.snake:5:21: runtime error: integer overflow in `+`", align 1


define void @snake_fn_Wrap.op_iradd(ptr %arg0, ptr %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca ptr
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store ptr %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Wrap, ptr %t0
  %t2 = extractvalue %T.S_Wrap %t1, 0
  store i64 %t2, ptr %l2
  %t3 = load ptr, ptr %l1
  %t4 = load i64, ptr %t3
  %t5 = load i64, ptr %l2
  %t6 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t4, i64 %t5)
  %t7 = extractvalue { i64, i1 } %t6, 0
  %t8 = extractvalue { i64, i1 } %t6, 1
  br i1 %t8, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 84)
  unreachable
ok1:
  store i64 %t7, ptr %l3
  %t9 = load i64, ptr %l3
  %t10 = load ptr, ptr %l1
  store i64 %t9, ptr %t10
  ret void
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Wrap
  %l1 = alloca i64
  %l2 = alloca %T.S_Wrap
  %t11 = insertvalue %T.S_Wrap undef, i64 5, 0
  store %T.S_Wrap %t11, ptr %l2
  %t12 = load %T.S_Wrap, ptr %l2
  store %T.S_Wrap %t12, ptr %l0
  store i64 10, ptr %l1
  call void @snake_fn_Wrap.op_iradd(ptr %l0, ptr %l1)
  %t13 = load i64, ptr %l1
  call void @snake_print_int(i64 %t13)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
