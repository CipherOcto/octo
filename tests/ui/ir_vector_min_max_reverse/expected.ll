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

@.trap.0 = private unnamed_addr constant [97 x i8] c"tests/ui/ir_vector_min_max_reverse/input.snake:2:29: runtime error: integer overflow in unary `-`", align 1
@.trap.1 = private unnamed_addr constant [97 x i8] c"tests/ui/ir_vector_min_max_reverse/input.snake:3:32: runtime error: integer overflow in unary `-`", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca <4 x i64>
  %l2 = alloca <4 x i1>
  %l3 = alloca i64
  %l4 = alloca <4 x i64>
  %l5 = alloca i64
  %l6 = alloca <4 x i64>
  %l7 = alloca <4 x i64>
  %l8 = alloca <4 x i64>
  %l9 = alloca <4 x i64>
  %l10 = alloca <4 x i1>
  %l11 = alloca <4 x i1>
  %t0 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 2)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 97)
  unreachable
ok1:
  store i64 %t1, ptr %l3
  %t3 = insertelement <4 x i64> undef, i64 7, i32 0
  %t4 = load i64, ptr %l3
  %t5 = insertelement <4 x i64> %t3, i64 %t4, i32 1
  %t6 = insertelement <4 x i64> %t5, i64 5, i32 2
  %t7 = insertelement <4 x i64> %t6, i64 0, i32 3
  store <4 x i64> %t7, ptr %l4
  %t8 = load <4 x i64>, ptr %l4
  store <4 x i64> %t8, ptr %l0
  %t9 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 6)
  %t10 = extractvalue { i64, i1 } %t9, 0
  %t11 = extractvalue { i64, i1 } %t9, 1
  br i1 %t11, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 97)
  unreachable
ok3:
  store i64 %t10, ptr %l5
  %t12 = insertelement <4 x i64> undef, i64 3, i32 0
  %t13 = insertelement <4 x i64> %t12, i64 4, i32 1
  %t14 = load i64, ptr %l5
  %t15 = insertelement <4 x i64> %t13, i64 %t14, i32 2
  %t16 = insertelement <4 x i64> %t15, i64 9, i32 3
  store <4 x i64> %t16, ptr %l6
  %t17 = load <4 x i64>, ptr %l6
  store <4 x i64> %t17, ptr %l1
  %t18 = load <4 x i64>, ptr %l0
  %t19 = load <4 x i64>, ptr %l1
  %t20 = icmp slt <4 x i64> %t18, %t19
  %t21 = select <4 x i1> %t20, <4 x i64> %t18, <4 x i64> %t19
  store <4 x i64> %t21, ptr %l7
  %t22 = load <4 x i64>, ptr %l7
  %t23 = alloca [4 x i64]
  %t24 = extractelement <4 x i64> %t22, i32 0
  %t25 = getelementptr [4 x i64], ptr %t23, i64 0, i64 0
  store i64 %t24, ptr %t25
  %t26 = extractelement <4 x i64> %t22, i32 1
  %t27 = getelementptr [4 x i64], ptr %t23, i64 0, i64 1
  store i64 %t26, ptr %t27
  %t28 = extractelement <4 x i64> %t22, i32 2
  %t29 = getelementptr [4 x i64], ptr %t23, i64 0, i64 2
  store i64 %t28, ptr %t29
  %t30 = extractelement <4 x i64> %t22, i32 3
  %t31 = getelementptr [4 x i64], ptr %t23, i64 0, i64 3
  store i64 %t30, ptr %t31
  call void @snake_print_vector(ptr %t23, i64 4, i8 0)
  %t32 = load <4 x i64>, ptr %l0
  %t33 = load <4 x i64>, ptr %l1
  %t34 = icmp sgt <4 x i64> %t32, %t33
  %t35 = select <4 x i1> %t34, <4 x i64> %t32, <4 x i64> %t33
  store <4 x i64> %t35, ptr %l8
  %t36 = load <4 x i64>, ptr %l8
  %t37 = alloca [4 x i64]
  %t38 = extractelement <4 x i64> %t36, i32 0
  %t39 = getelementptr [4 x i64], ptr %t37, i64 0, i64 0
  store i64 %t38, ptr %t39
  %t40 = extractelement <4 x i64> %t36, i32 1
  %t41 = getelementptr [4 x i64], ptr %t37, i64 0, i64 1
  store i64 %t40, ptr %t41
  %t42 = extractelement <4 x i64> %t36, i32 2
  %t43 = getelementptr [4 x i64], ptr %t37, i64 0, i64 2
  store i64 %t42, ptr %t43
  %t44 = extractelement <4 x i64> %t36, i32 3
  %t45 = getelementptr [4 x i64], ptr %t37, i64 0, i64 3
  store i64 %t44, ptr %t45
  call void @snake_print_vector(ptr %t37, i64 4, i8 0)
  %t46 = load <4 x i64>, ptr %l0
  %t47 = extractelement <4 x i64> %t46, i32 3
  %t48 = insertelement <4 x i64> undef, i64 %t47, i32 0
  %t49 = extractelement <4 x i64> %t46, i32 2
  %t50 = insertelement <4 x i64> %t48, i64 %t49, i32 1
  %t51 = extractelement <4 x i64> %t46, i32 1
  %t52 = insertelement <4 x i64> %t50, i64 %t51, i32 2
  %t53 = extractelement <4 x i64> %t46, i32 0
  %t54 = insertelement <4 x i64> %t52, i64 %t53, i32 3
  store <4 x i64> %t54, ptr %l9
  %t55 = load <4 x i64>, ptr %l9
  %t56 = alloca [4 x i64]
  %t57 = extractelement <4 x i64> %t55, i32 0
  %t58 = getelementptr [4 x i64], ptr %t56, i64 0, i64 0
  store i64 %t57, ptr %t58
  %t59 = extractelement <4 x i64> %t55, i32 1
  %t60 = getelementptr [4 x i64], ptr %t56, i64 0, i64 1
  store i64 %t59, ptr %t60
  %t61 = extractelement <4 x i64> %t55, i32 2
  %t62 = getelementptr [4 x i64], ptr %t56, i64 0, i64 2
  store i64 %t61, ptr %t62
  %t63 = extractelement <4 x i64> %t55, i32 3
  %t64 = getelementptr [4 x i64], ptr %t56, i64 0, i64 3
  store i64 %t63, ptr %t64
  call void @snake_print_vector(ptr %t56, i64 4, i8 0)
  %t65 = load <4 x i64>, ptr %l0
  %t66 = load <4 x i64>, ptr %l1
  %t67 = icmp slt <4 x i64> %t65, %t66
  store <4 x i1> %t67, ptr %l10
  %t68 = load <4 x i1>, ptr %l10
  store <4 x i1> %t68, ptr %l2
  %t69 = load <4 x i1>, ptr %l2
  %t70 = extractelement <4 x i1> %t69, i32 3
  %t71 = insertelement <4 x i1> undef, i1 %t70, i32 0
  %t72 = extractelement <4 x i1> %t69, i32 2
  %t73 = insertelement <4 x i1> %t71, i1 %t72, i32 1
  %t74 = extractelement <4 x i1> %t69, i32 1
  %t75 = insertelement <4 x i1> %t73, i1 %t74, i32 2
  %t76 = extractelement <4 x i1> %t69, i32 0
  %t77 = insertelement <4 x i1> %t75, i1 %t76, i32 3
  store <4 x i1> %t77, ptr %l11
  %t78 = load <4 x i1>, ptr %l11
  %t79 = alloca [4 x i64]
  %t80 = extractelement <4 x i1> %t78, i32 0
  %t81 = zext i1 %t80 to i64
  %t82 = getelementptr [4 x i64], ptr %t79, i64 0, i64 0
  store i64 %t81, ptr %t82
  %t83 = extractelement <4 x i1> %t78, i32 1
  %t84 = zext i1 %t83 to i64
  %t85 = getelementptr [4 x i64], ptr %t79, i64 0, i64 1
  store i64 %t84, ptr %t85
  %t86 = extractelement <4 x i1> %t78, i32 2
  %t87 = zext i1 %t86 to i64
  %t88 = getelementptr [4 x i64], ptr %t79, i64 0, i64 2
  store i64 %t87, ptr %t88
  %t89 = extractelement <4 x i1> %t78, i32 3
  %t90 = zext i1 %t89 to i64
  %t91 = getelementptr [4 x i64], ptr %t79, i64 0, i64 3
  store i64 %t90, ptr %t91
  call void @snake_print_vector(ptr %t79, i64 4, i8 1)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
