; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.L_Int = type { ptr, i64 }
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

@.trap.0 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_compound_assign/input.snake:7:9: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_compound_assign/input.snake:9:7: runtime error: integer overflow in `*`", align 1
@.trap.2 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_compound_assign/input.snake:11:7: runtime error: list index out of bounds", align 1
@.trap.3 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_compound_assign/input.snake:11:11: runtime error: integer overflow in `+`", align 1
@.trap.4 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_compound_assign/input.snake:12:15: runtime error: integer overflow in `+`", align 1
@.trap.5 = private unnamed_addr constant [86 x i8] c"tests/ui/ir_compound_assign/input.snake:12:23: runtime error: list index out of bounds", align 1
@.trap.6 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_compound_assign/input.snake:12:19: runtime error: integer overflow in `+`", align 1

define void @snake_drop_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define %T.L_Int @snake_clone_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  %h1 = extractvalue %T.L_Int %v, 1
  %h2 = getelementptr i64, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr i64, ptr %h0, i64 %h6
  %h9 = load i64, ptr %h8
  %h10 = getelementptr i64, ptr %h4, i64 %h6
  store i64 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Int undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Int %h12, i64 %h1, 1
  ret %T.L_Int %h13
}

define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca i64
  %l2 = alloca %T.L_Int
  %l3 = alloca %T.S_Point
  %l4 = alloca %T.L_Int
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i64
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d4 = alloca i1
  store i1 false, ptr %d4
  %t0 = insertvalue %T.S_Point undef, i64 1, 0
  %t1 = insertvalue %T.S_Point %t0, i64 2, 1
  store %T.S_Point %t1, ptr %l3
  %t2 = load %T.S_Point, ptr %l3
  store %T.S_Point %t2, ptr %l0
  %t3 = getelementptr %T.S_Point, ptr %l0, i32 0, i32 0
  %t4 = load i64, ptr %t3
  %t5 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t4, i64 5)
  %t6 = extractvalue { i64, i1 } %t5, 0
  %t7 = extractvalue { i64, i1 } %t5, 1
  br i1 %t7, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 83)
  unreachable
ok1:
  store i64 %t6, ptr %t3
  store i64 10, ptr %l1
  %t8 = load i64, ptr %l1
  %t9 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t8, i64 3)
  %t10 = extractvalue { i64, i1 } %t9, 0
  %t11 = extractvalue { i64, i1 } %t9, 1
  br i1 %t11, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 83)
  unreachable
ok3:
  store i64 %t10, ptr %l1
  %t12 = getelementptr i64, ptr null, i64 2
  %t13 = ptrtoint ptr %t12 to i64
  %t14 = call ptr @snake_alloc(i64 %t13)
  %t15 = getelementptr i64, ptr %t14, i64 0
  store i64 1, ptr %t15
  %t16 = getelementptr i64, ptr %t14, i64 1
  store i64 2, ptr %t16
  %t17 = insertvalue %T.L_Int undef, ptr %t14, 0
  %t18 = insertvalue %T.L_Int %t17, i64 2, 1
  %t19 = load i1, ptr %d4
  br i1 %t19, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d4
  %t20 = load %T.L_Int, ptr %l4
  call void @snake_drop_L_Int(%T.L_Int %t20)
  br label %drop_done5
drop_done5:
  store %T.L_Int %t18, ptr %l4
  store i1 true, ptr %d4
  %t21 = load %T.L_Int, ptr %l4
  store i1 false, ptr %d4
  %t22 = load i1, ptr %d2
  br i1 %t22, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t23 = load %T.L_Int, ptr %l2
  call void @snake_drop_L_Int(%T.L_Int %t23)
  br label %drop_done7
drop_done7:
  store %T.L_Int %t21, ptr %l2
  store i1 true, ptr %d2
  %t24 = load i64, ptr %l1
  %t25 = load %T.L_Int, ptr %l2
  %t26 = extractvalue %T.L_Int %t25, 0
  %t27 = extractvalue %T.L_Int %t25, 1
  %t28 = icmp ult i64 1, %t27
  br i1 %t28, label %bounds_ok9, label %bounds_trap8
bounds_trap8:
  call void @snake_abort(ptr @.trap.2, i64 85)
  unreachable
bounds_ok9:
  %t29 = getelementptr i64, ptr %t26, i64 1
  %t30 = load i64, ptr %t29
  %t31 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t30, i64 %t24)
  %t32 = extractvalue { i64, i1 } %t31, 0
  %t33 = extractvalue { i64, i1 } %t31, 1
  br i1 %t33, label %trap10, label %ok11
trap10:
  call void @snake_abort(ptr @.trap.3, i64 85)
  unreachable
ok11:
  store i64 %t32, ptr %t29
  %t34 = load %T.S_Point, ptr %l0
  %t35 = extractvalue %T.S_Point %t34, 0
  store i64 %t35, ptr %l5
  %t36 = load i64, ptr %l5
  %t37 = load i64, ptr %l1
  %t38 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t36, i64 %t37)
  %t39 = extractvalue { i64, i1 } %t38, 0
  %t40 = extractvalue { i64, i1 } %t38, 1
  br i1 %t40, label %trap12, label %ok13
trap12:
  call void @snake_abort(ptr @.trap.4, i64 85)
  unreachable
ok13:
  store i64 %t39, ptr %l6
  %t41 = load %T.L_Int, ptr %l2
  %t42 = extractvalue %T.L_Int %t41, 0
  %t43 = extractvalue %T.L_Int %t41, 1
  %t44 = icmp ult i64 1, %t43
  br i1 %t44, label %bounds_ok15, label %bounds_trap14
bounds_trap14:
  call void @snake_abort(ptr @.trap.5, i64 86)
  unreachable
bounds_ok15:
  %t45 = getelementptr i64, ptr %t42, i64 1
  %t46 = load i64, ptr %t45
  store i64 %t46, ptr %l7
  %t47 = load i64, ptr %l6
  %t48 = load i64, ptr %l7
  %t49 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t47, i64 %t48)
  %t50 = extractvalue { i64, i1 } %t49, 0
  %t51 = extractvalue { i64, i1 } %t49, 1
  br i1 %t51, label %trap16, label %ok17
trap16:
  call void @snake_abort(ptr @.trap.6, i64 85)
  unreachable
ok17:
  store i64 %t50, ptr %l8
  %t52 = load i64, ptr %l8
  call void @snake_print_int(i64 %t52)
  %t53 = load i1, ptr %d4
  br i1 %t53, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d4
  %t54 = load %T.L_Int, ptr %l4
  call void @snake_drop_L_Int(%T.L_Int %t54)
  br label %drop_done19
drop_done19:
  %t55 = load i1, ptr %d2
  br i1 %t55, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d2
  %t56 = load %T.L_Int, ptr %l2
  call void @snake_drop_L_Int(%T.L_Int %t56)
  br label %drop_done21
drop_done21:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
