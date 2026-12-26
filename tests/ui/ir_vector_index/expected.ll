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

@.trap.0 = private unnamed_addr constant [89 x i8] c"tests/ui/ir_vector_index/input.snake:4:12: runtime error: vector lane index out of bounds", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca i64
  %l2 = alloca <4 x i64>
  %l3 = alloca i64
  %t0 = insertelement <4 x i64> undef, i64 1, i32 0
  %t1 = insertelement <4 x i64> %t0, i64 2, i32 1
  %t2 = insertelement <4 x i64> %t1, i64 3, i32 2
  %t3 = insertelement <4 x i64> %t2, i64 4, i32 3
  store <4 x i64> %t3, ptr %l2
  %t4 = load <4 x i64>, ptr %l2
  store <4 x i64> %t4, ptr %l0
  store i64 2, ptr %l1
  %t5 = load <4 x i64>, ptr %l0
  %t6 = load i64, ptr %l1
  %t7 = icmp ult i64 %t6, 4
  br i1 %t7, label %lane_ok1, label %lane_trap0
lane_trap0:
  call void @snake_abort(ptr @.trap.0, i64 89)
  unreachable
lane_ok1:
  %t8 = trunc i64 %t6 to i32
  %t9 = extractelement <4 x i64> %t5, i32 %t8
  store i64 %t9, ptr %l3
  %t10 = load i64, ptr %l3
  call void @snake_print_int(i64 %t10)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
