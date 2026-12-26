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
declare void @snake_print_vector(ptr, i64, i8)

@.trap.0 = private unnamed_addr constant [87 x i8] c"tests/ui/ir_vector_print/input.snake:2:29: runtime error: integer overflow in unary `-`", align 1
@.trap.1 = private unnamed_addr constant [87 x i8] c"tests/ui/ir_vector_print/input.snake:2:36: runtime error: integer overflow in unary `-`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca <4 x i1>
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca <4 x i64>
  %l5 = alloca <4 x i1>
  %t0 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 2)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 87)
  unreachable
ok1:
  store i64 %t1, ptr %l2
  %t3 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 4)
  %t4 = extractvalue { i64, i1 } %t3, 0
  %t5 = extractvalue { i64, i1 } %t3, 1
  br i1 %t5, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 87)
  unreachable
ok3:
  store i64 %t4, ptr %l3
  %t6 = insertelement <4 x i64> undef, i64 1, i32 0
  %t7 = load i64, ptr %l2
  %t8 = insertelement <4 x i64> %t6, i64 %t7, i32 1
  %t9 = insertelement <4 x i64> %t8, i64 3, i32 2
  %t10 = load i64, ptr %l3
  %t11 = insertelement <4 x i64> %t9, i64 %t10, i32 3
  store <4 x i64> %t11, ptr %l4
  %t12 = load <4 x i64>, ptr %l4
  store <4 x i64> %t12, ptr %l0
  %t13 = insertelement <4 x i1> undef, i1 true, i32 0
  %t14 = insertelement <4 x i1> %t13, i1 false, i32 1
  %t15 = insertelement <4 x i1> %t14, i1 true, i32 2
  %t16 = insertelement <4 x i1> %t15, i1 false, i32 3
  store <4 x i1> %t16, ptr %l5
  %t17 = load <4 x i1>, ptr %l5
  store <4 x i1> %t17, ptr %l1
  %t18 = load <4 x i64>, ptr %l0
  %t19 = alloca [4 x i64]
  %t20 = extractelement <4 x i64> %t18, i32 0
  %t21 = getelementptr [4 x i64], ptr %t19, i64 0, i64 0
  store i64 %t20, ptr %t21
  %t22 = extractelement <4 x i64> %t18, i32 1
  %t23 = getelementptr [4 x i64], ptr %t19, i64 0, i64 1
  store i64 %t22, ptr %t23
  %t24 = extractelement <4 x i64> %t18, i32 2
  %t25 = getelementptr [4 x i64], ptr %t19, i64 0, i64 2
  store i64 %t24, ptr %t25
  %t26 = extractelement <4 x i64> %t18, i32 3
  %t27 = getelementptr [4 x i64], ptr %t19, i64 0, i64 3
  store i64 %t26, ptr %t27
  call void @snake_print_vector(ptr %t19, i64 4, i8 0)
  %t28 = load <4 x i1>, ptr %l1
  %t29 = alloca [4 x i64]
  %t30 = extractelement <4 x i1> %t28, i32 0
  %t31 = zext i1 %t30 to i64
  %t32 = getelementptr [4 x i64], ptr %t29, i64 0, i64 0
  store i64 %t31, ptr %t32
  %t33 = extractelement <4 x i1> %t28, i32 1
  %t34 = zext i1 %t33 to i64
  %t35 = getelementptr [4 x i64], ptr %t29, i64 0, i64 1
  store i64 %t34, ptr %t35
  %t36 = extractelement <4 x i1> %t28, i32 2
  %t37 = zext i1 %t36 to i64
  %t38 = getelementptr [4 x i64], ptr %t29, i64 0, i64 2
  store i64 %t37, ptr %t38
  %t39 = extractelement <4 x i1> %t28, i32 3
  %t40 = zext i1 %t39 to i64
  %t41 = getelementptr [4 x i64], ptr %t29, i64 0, i64 3
  store i64 %t40, ptr %t41
  call void @snake_print_vector(ptr %t29, i64 4, i8 1)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
