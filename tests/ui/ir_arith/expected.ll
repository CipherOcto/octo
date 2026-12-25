; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }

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

@.trap.0 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_arith/input.snake:2:11: runtime error: integer overflow in `+`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  %t0 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 1, i64 2)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 74)
  unreachable
ok1:
  store i64 %t1, ptr %l1
  %t3 = load i64, ptr %l1
  store i64 %t3, ptr %l0
  %t4 = load i64, ptr %l0
  %t5 = icmp slt i64 %t4, 5
  store i1 %t5, ptr %l2
  %t6 = load i1, ptr %l2
  store i1 %t6, ptr %l3
  %t7 = load i1, ptr %l3
  br i1 %t7, label %if_then2, label %if_else3
if_then2:
  %t8 = load i64, ptr %l0
  call void @snake_print_int(i64 %t8)
  br label %if_end4
if_else3:
  br label %if_end4
if_end4:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
