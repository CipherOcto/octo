; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.L_S_Point = type { ptr, i64 }
%T.S_Point = type { i64 }
%T.S_Outer = type { %T.S_Point, %T.L_S_Point }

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

@.trap.0 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_place_compound/input.snake:5:21: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [84 x i8] c"tests/ui/ir_place_compound/input.snake:15:9: runtime error: list index out of bounds", align 1
@.trap.2 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_place_compound/input.snake:17:15: runtime error: list index out of bounds", align 1

define void @snake_drop_L_S_Point(%T.L_S_Point %v) {
entry:
  %h0 = extractvalue %T.L_S_Point %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define %T.L_S_Point @snake_clone_L_S_Point(%T.L_S_Point %v) {
entry:
  %h0 = extractvalue %T.L_S_Point %v, 0
  %h1 = extractvalue %T.L_S_Point %v, 1
  %h2 = getelementptr %T.S_Point, ptr null, i64 %h1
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
  %h8 = getelementptr %T.S_Point, ptr %h0, i64 %h6
  %h9 = load %T.S_Point, ptr %h8
  %h10 = getelementptr %T.S_Point, ptr %h4, i64 %h6
  store %T.S_Point %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_S_Point undef, ptr %h4, 0
  %h13 = insertvalue %T.L_S_Point %h12, i64 %h1, 1
  ret %T.L_S_Point %h13
}
define void @snake_drop_S_Outer(%T.S_Outer %v) {
entry:
  %h0 = extractvalue %T.S_Outer %v, 1
  call void @snake_drop_L_S_Point(%T.L_S_Point %h0)
  ret void
}
define %T.S_Outer @snake_clone_S_Outer(%T.S_Outer %v) {
entry:
  %h0 = extractvalue %T.S_Outer %v, 0
  %h1 = insertvalue %T.S_Outer undef, %T.S_Point %h0, 0
  %h2 = extractvalue %T.S_Outer %v, 1
  %h3 = call %T.L_S_Point @snake_clone_L_S_Point(%T.L_S_Point %h2)
  %h4 = insertvalue %T.S_Outer %h1, %T.L_S_Point %h3, 1
  ret %T.S_Outer %h4
}

define void @snake_fn_Point.op_iadd(ptr %arg0, %T.S_Point %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca %T.S_Point
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store ptr %arg0, ptr %l0
  store %T.S_Point %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Point, ptr %t0
  %t2 = extractvalue %T.S_Point %t1, 0
  store i64 %t2, ptr %l2
  %t3 = load %T.S_Point, ptr %l1
  %t4 = extractvalue %T.S_Point %t3, 0
  store i64 %t4, ptr %l3
  %t5 = load i64, ptr %l2
  %t6 = load i64, ptr %l3
  %t7 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t5, i64 %t6)
  %t8 = extractvalue { i64, i1 } %t7, 0
  %t9 = extractvalue { i64, i1 } %t7, 1
  br i1 %t9, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 83)
  unreachable
ok1:
  store i64 %t8, ptr %l4
  %t10 = load i64, ptr %l4
  %t11 = load ptr, ptr %l0
  %t12 = getelementptr %T.S_Point, ptr %t11, i32 0, i32 0
  store i64 %t10, ptr %t12
  ret void
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Outer
  %l1 = alloca %T.S_Point
  %l2 = alloca %T.S_Point
  %l3 = alloca %T.S_Point
  %l4 = alloca %T.L_S_Point
  %l5 = alloca %T.S_Outer
  %l6 = alloca %T.S_Point
  %l7 = alloca i64
  %l8 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %t13 = insertvalue %T.S_Point undef, i64 1, 0
  store %T.S_Point %t13, ptr %l2
  %t14 = insertvalue %T.S_Point undef, i64 2, 0
  store %T.S_Point %t14, ptr %l3
  %t15 = getelementptr %T.S_Point, ptr null, i64 1
  %t16 = ptrtoint ptr %t15 to i64
  %t17 = call ptr @snake_alloc(i64 %t16)
  %t18 = load %T.S_Point, ptr %l3
  %t19 = getelementptr %T.S_Point, ptr %t17, i64 0
  store %T.S_Point %t18, ptr %t19
  %t20 = insertvalue %T.L_S_Point undef, ptr %t17, 0
  %t21 = insertvalue %T.L_S_Point %t20, i64 1, 1
  %t22 = load i1, ptr %d4
  br i1 %t22, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d4
  %t23 = load %T.L_S_Point, ptr %l4
  call void @snake_drop_L_S_Point(%T.L_S_Point %t23)
  br label %drop_done3
drop_done3:
  store %T.L_S_Point %t21, ptr %l4
  store i1 true, ptr %d4
  %t24 = load %T.S_Point, ptr %l2
  %t25 = insertvalue %T.S_Outer undef, %T.S_Point %t24, 0
  %t26 = load %T.L_S_Point, ptr %l4
  store i1 false, ptr %d4
  %t27 = insertvalue %T.S_Outer %t25, %T.L_S_Point %t26, 1
  %t28 = load i1, ptr %d5
  br i1 %t28, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d5
  %t29 = load %T.S_Outer, ptr %l5
  call void @snake_drop_S_Outer(%T.S_Outer %t29)
  br label %drop_done5
drop_done5:
  store %T.S_Outer %t27, ptr %l5
  store i1 true, ptr %d5
  %t30 = load %T.S_Outer, ptr %l5
  store i1 false, ptr %d5
  %t31 = load i1, ptr %d0
  br i1 %t31, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d0
  %t32 = load %T.S_Outer, ptr %l0
  call void @snake_drop_S_Outer(%T.S_Outer %t32)
  br label %drop_done7
drop_done7:
  store %T.S_Outer %t30, ptr %l0
  store i1 true, ptr %d0
  %t33 = insertvalue %T.S_Point undef, i64 3, 0
  store %T.S_Point %t33, ptr %l6
  %t34 = load %T.S_Point, ptr %l6
  store %T.S_Point %t34, ptr %l1
  %t35 = getelementptr %T.S_Outer, ptr %l0, i32 0, i32 0
  %t36 = load %T.S_Point, ptr %l1
  call void @snake_fn_Point.op_iadd(ptr %t35, %T.S_Point %t36)
  %t37 = getelementptr %T.S_Outer, ptr %l0, i32 0, i32 1
  %t38 = load %T.L_S_Point, ptr %t37
  %t39 = extractvalue %T.L_S_Point %t38, 0
  %t40 = extractvalue %T.L_S_Point %t38, 1
  %t41 = icmp ult i64 0, %t40
  br i1 %t41, label %bounds_ok9, label %bounds_trap8
bounds_trap8:
  call void @snake_abort(ptr @.trap.1, i64 84)
  unreachable
bounds_ok9:
  %t42 = getelementptr %T.S_Point, ptr %t39, i64 0
  %t43 = load %T.S_Point, ptr %l1
  call void @snake_fn_Point.op_iadd(ptr %t42, %T.S_Point %t43)
  %t44 = load %T.S_Outer, ptr %l0
  %t45 = extractvalue %T.S_Outer %t44, 0
  %t46 = extractvalue %T.S_Point %t45, 0
  store i64 %t46, ptr %l7
  %t47 = load i64, ptr %l7
  call void @snake_print_int(i64 %t47)
  %t48 = load %T.S_Outer, ptr %l0
  %t49 = extractvalue %T.S_Outer %t48, 1
  %t50 = extractvalue %T.L_S_Point %t49, 0
  %t51 = extractvalue %T.L_S_Point %t49, 1
  %t52 = icmp ult i64 0, %t51
  br i1 %t52, label %bounds_ok11, label %bounds_trap10
bounds_trap10:
  call void @snake_abort(ptr @.trap.2, i64 85)
  unreachable
bounds_ok11:
  %t53 = getelementptr %T.S_Point, ptr %t50, i64 0
  %t54 = load %T.S_Point, ptr %t53
  %t55 = extractvalue %T.S_Point %t54, 0
  store i64 %t55, ptr %l8
  %t56 = load i64, ptr %l8
  call void @snake_print_int(i64 %t56)
  %t57 = load i1, ptr %d5
  br i1 %t57, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d5
  %t58 = load %T.S_Outer, ptr %l5
  call void @snake_drop_S_Outer(%T.S_Outer %t58)
  br label %drop_done13
drop_done13:
  %t59 = load i1, ptr %d4
  br i1 %t59, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d4
  %t60 = load %T.L_S_Point, ptr %l4
  call void @snake_drop_L_S_Point(%T.L_S_Point %t60)
  br label %drop_done15
drop_done15:
  %t61 = load i1, ptr %d0
  br i1 %t61, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t62 = load %T.S_Outer, ptr %l0
  call void @snake_drop_S_Outer(%T.S_Outer %t62)
  br label %drop_done17
drop_done17:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
