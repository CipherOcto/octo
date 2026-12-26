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
declare { <4 x i64>, <4 x i1> } @llvm.sadd.with.overflow.v4i64(<4 x i64>, <4 x i64>)

@.trap.0 = private unnamed_addr constant [86 x i8] c"tests/ui/ir_vector_len_reduce/input.snake:3:32: runtime error: integer overflow in `+`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca <4 x i1>
  %l2 = alloca <4 x i64>
  %l3 = alloca <4 x i64>
  %l4 = alloca <4 x i1>
  %l5 = alloca i64
  %l6 = alloca i64
  %t0 = insertelement <4 x i64> undef, i64 3, i32 0
  %t1 = insertelement <4 x i64> %t0, i64 1, i32 1
  %t2 = insertelement <4 x i64> %t1, i64 4, i32 2
  %t3 = insertelement <4 x i64> %t2, i64 2, i32 3
  store <4 x i64> %t3, ptr %l2
  %t4 = load <4 x i64>, ptr %l2
  store <4 x i64> %t4, ptr %l0
  %t5 = load <4 x i64>, ptr %l0
  %t6 = load <4 x i64>, ptr %l0
  %t7 = call { <4 x i64>, <4 x i1> } @llvm.sadd.with.overflow.v4i64(<4 x i64> %t5, <4 x i64> %t6)
  %t8 = extractvalue { <4 x i64>, <4 x i1> } %t7, 0
  %t9 = extractvalue { <4 x i64>, <4 x i1> } %t7, 1
  %t10 = extractelement <4 x i1> %t9, i32 0
  %t11 = extractelement <4 x i1> %t9, i32 1
  %t12 = or i1 %t10, %t11
  %t13 = extractelement <4 x i1> %t9, i32 2
  %t14 = or i1 %t12, %t13
  %t15 = extractelement <4 x i1> %t9, i32 3
  %t16 = or i1 %t14, %t15
  br i1 %t16, label %vec_ovf0, label %vec_ok1
vec_ovf0:
  call void @snake_abort(ptr @.trap.0, i64 86)
  unreachable
vec_ok1:
  store <4 x i64> %t8, ptr %l3
  %t17 = load <4 x i64>, ptr %l0
  %t18 = load <4 x i64>, ptr %l3
  %t19 = icmp slt <4 x i64> %t17, %t18
  store <4 x i1> %t19, ptr %l4
  %t20 = load <4 x i1>, ptr %l4
  store <4 x i1> %t20, ptr %l1
  call void @snake_print_int(i64 4)
  call void @snake_print_int(i64 4)
  call void @snake_print_int(i64 4)
  %t21 = load <4 x i64>, ptr %l0
  %t22 = extractelement <4 x i64> %t21, i32 0
  %t23 = extractelement <4 x i64> %t21, i32 1
  %t24 = icmp slt i64 %t22, %t23
  %t25 = select i1 %t24, i64 %t22, i64 %t23
  %t26 = extractelement <4 x i64> %t21, i32 2
  %t27 = icmp slt i64 %t25, %t26
  %t28 = select i1 %t27, i64 %t25, i64 %t26
  %t29 = extractelement <4 x i64> %t21, i32 3
  %t30 = icmp slt i64 %t28, %t29
  %t31 = select i1 %t30, i64 %t28, i64 %t29
  store i64 %t31, ptr %l5
  %t32 = load i64, ptr %l5
  call void @snake_print_int(i64 %t32)
  %t33 = load <4 x i64>, ptr %l0
  %t34 = extractelement <4 x i64> %t33, i32 0
  %t35 = extractelement <4 x i64> %t33, i32 1
  %t36 = icmp sgt i64 %t34, %t35
  %t37 = select i1 %t36, i64 %t34, i64 %t35
  %t38 = extractelement <4 x i64> %t33, i32 2
  %t39 = icmp sgt i64 %t37, %t38
  %t40 = select i1 %t39, i64 %t37, i64 %t38
  %t41 = extractelement <4 x i64> %t33, i32 3
  %t42 = icmp sgt i64 %t40, %t41
  %t43 = select i1 %t42, i64 %t40, i64 %t41
  store i64 %t43, ptr %l6
  %t44 = load i64, ptr %l6
  call void @snake_print_int(i64 %t44)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
