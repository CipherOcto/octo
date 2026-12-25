; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.L_Bool = type { ptr, i64 }
%T.L_Int = type { ptr, i64 }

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

declare i64 @ext_sum(%T.CList)
declare %T.CList @ext_toggle(%T.CList)

@.trap.0 = private unnamed_addr constant [79 x i8] c"tests/ui/ir_cabi_list/input.snake:9:15: runtime error: list index out of bounds", align 1
@.trap.1 = private unnamed_addr constant [78 x i8] c"tests/ui/ir_cabi_list/input.snake:9:19: runtime error: integer overflow in `*`", align 1
@.trap.2 = private unnamed_addr constant [79 x i8] c"tests/ui/ir_cabi_list/input.snake:9:26: runtime error: list index out of bounds", align 1
@.trap.3 = private unnamed_addr constant [78 x i8] c"tests/ui/ir_cabi_list/input.snake:9:30: runtime error: integer overflow in `*`", align 1

define void @snake_drop_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define %T.L_Bool @snake_clone_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  %h1 = extractvalue %T.L_Bool %v, 1
  %h2 = getelementptr i1, ptr null, i64 %h1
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
  %h8 = getelementptr i1, ptr %h0, i64 %h6
  %h9 = load i1, ptr %h8
  %h10 = getelementptr i1, ptr %h4, i64 %h6
  store i1 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Bool undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Bool %h12, i64 %h1, 1
  ret %T.L_Bool %h13
}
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

define i64 @snake_fn_exp_count(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i64
  %l2 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  %t0 = load %T.L_Bool, ptr %l0
  %t1 = extractvalue %T.L_Bool %t0, 1
  store i64 %t1, ptr %l1
  %t2 = load i64, ptr %l1
  store i64 %t2, ptr %l2
  %t3 = load i1, ptr %d0
  br i1 %t3, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d0
  %t4 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t4)
  br label %drop_done1
drop_done1:
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define %T.L_Int @snake_fn_exp_twice(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca %T.L_Int
  %l6 = alloca %T.L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t6 = load %T.L_Int, ptr %l0
  %t7 = extractvalue %T.L_Int %t6, 0
  %t8 = extractvalue %T.L_Int %t6, 1
  %t9 = icmp ult i64 0, %t8
  br i1 %t9, label %bounds_ok3, label %bounds_trap2
bounds_trap2:
  call void @snake_abort(ptr @.trap.0, i64 79)
  unreachable
bounds_ok3:
  %t10 = getelementptr i64, ptr %t7, i64 0
  %t11 = load i64, ptr %t10
  store i64 %t11, ptr %l1
  %t12 = load i64, ptr %l1
  %t13 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t12, i64 2)
  %t14 = extractvalue { i64, i1 } %t13, 0
  %t15 = extractvalue { i64, i1 } %t13, 1
  br i1 %t15, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.1, i64 78)
  unreachable
ok5:
  store i64 %t14, ptr %l2
  %t16 = load %T.L_Int, ptr %l0
  %t17 = extractvalue %T.L_Int %t16, 0
  %t18 = extractvalue %T.L_Int %t16, 1
  %t19 = icmp ult i64 1, %t18
  br i1 %t19, label %bounds_ok7, label %bounds_trap6
bounds_trap6:
  call void @snake_abort(ptr @.trap.2, i64 79)
  unreachable
bounds_ok7:
  %t20 = getelementptr i64, ptr %t17, i64 1
  %t21 = load i64, ptr %t20
  store i64 %t21, ptr %l3
  %t22 = load i64, ptr %l3
  %t23 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t22, i64 2)
  %t24 = extractvalue { i64, i1 } %t23, 0
  %t25 = extractvalue { i64, i1 } %t23, 1
  br i1 %t25, label %trap8, label %ok9
trap8:
  call void @snake_abort(ptr @.trap.3, i64 78)
  unreachable
ok9:
  store i64 %t24, ptr %l4
  %t26 = getelementptr i64, ptr null, i64 2
  %t27 = ptrtoint ptr %t26 to i64
  %t28 = call ptr @snake_alloc(i64 %t27)
  %t29 = load i64, ptr %l2
  %t30 = getelementptr i64, ptr %t28, i64 0
  store i64 %t29, ptr %t30
  %t31 = load i64, ptr %l4
  %t32 = getelementptr i64, ptr %t28, i64 1
  store i64 %t31, ptr %t32
  %t33 = insertvalue %T.L_Int undef, ptr %t28, 0
  %t34 = insertvalue %T.L_Int %t33, i64 2, 1
  %t35 = load i1, ptr %d5
  br i1 %t35, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d5
  %t36 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t36)
  br label %drop_done11
drop_done11:
  store %T.L_Int %t34, ptr %l5
  store i1 true, ptr %d5
  %t37 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t38 = load i1, ptr %d6
  br i1 %t38, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d6
  %t39 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t39)
  br label %drop_done13
drop_done13:
  store %T.L_Int %t37, ptr %l6
  store i1 true, ptr %d6
  %t40 = load i1, ptr %d5
  br i1 %t40, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d5
  %t41 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t41)
  br label %drop_done15
drop_done15:
  %t42 = load i1, ptr %d0
  br i1 %t42, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t43 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t43)
  br label %drop_done17
drop_done17:
  %t44 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t44
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca %T.L_Int
  %l2 = alloca i64
  %l3 = alloca %T.L_Bool
  %l4 = alloca %T.L_Bool
  %l5 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %t45 = getelementptr i64, ptr null, i64 2
  %t46 = ptrtoint ptr %t45 to i64
  %t47 = call ptr @snake_alloc(i64 %t46)
  %t48 = getelementptr i64, ptr %t47, i64 0
  store i64 1, ptr %t48
  %t49 = getelementptr i64, ptr %t47, i64 1
  store i64 2, ptr %t49
  %t50 = insertvalue %T.L_Int undef, ptr %t47, 0
  %t51 = insertvalue %T.L_Int %t50, i64 2, 1
  %t52 = load i1, ptr %d1
  br i1 %t52, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d1
  %t53 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t53)
  br label %drop_done19
drop_done19:
  store %T.L_Int %t51, ptr %l1
  store i1 true, ptr %d1
  %t54 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t55 = extractvalue %T.L_Int %t54, 0
  %t56 = extractvalue %T.L_Int %t54, 1
  %t57 = insertvalue %T.CList undef, ptr %t55, 0
  %t58 = insertvalue %T.CList %t57, i64 %t56, 1
  %t59 = call i64 @ext_sum(%T.CList %t58)
  store i64 %t59, ptr %l2
  %t60 = load i64, ptr %l2
  call void @snake_print_int(i64 %t60)
  %t61 = getelementptr i1, ptr null, i64 2
  %t62 = ptrtoint ptr %t61 to i64
  %t63 = call ptr @snake_alloc(i64 %t62)
  %t64 = getelementptr i1, ptr %t63, i64 0
  store i1 true, ptr %t64
  %t65 = getelementptr i1, ptr %t63, i64 1
  store i1 false, ptr %t65
  %t66 = insertvalue %T.L_Bool undef, ptr %t63, 0
  %t67 = insertvalue %T.L_Bool %t66, i64 2, 1
  %t68 = load i1, ptr %d3
  br i1 %t68, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d3
  %t69 = load %T.L_Bool, ptr %l3
  call void @snake_drop_L_Bool(%T.L_Bool %t69)
  br label %drop_done21
drop_done21:
  store %T.L_Bool %t67, ptr %l3
  store i1 true, ptr %d3
  %t70 = load %T.L_Bool, ptr %l3
  store i1 false, ptr %d3
  %t71 = extractvalue %T.L_Bool %t70, 0
  %t72 = extractvalue %T.L_Bool %t70, 1
  %t73 = insertvalue %T.CList undef, ptr %t71, 0
  %t74 = insertvalue %T.CList %t73, i64 %t72, 1
  %t75 = call %T.CList @ext_toggle(%T.CList %t74)
  %t76 = extractvalue %T.CList %t75, 0
  %t77 = extractvalue %T.CList %t75, 1
  %t78 = insertvalue %T.L_Bool undef, ptr %t76, 0
  %t79 = insertvalue %T.L_Bool %t78, i64 %t77, 1
  %t80 = load i1, ptr %d4
  br i1 %t80, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d4
  %t81 = load %T.L_Bool, ptr %l4
  call void @snake_drop_L_Bool(%T.L_Bool %t81)
  br label %drop_done23
drop_done23:
  store %T.L_Bool %t79, ptr %l4
  store i1 true, ptr %d4
  %t82 = load %T.L_Bool, ptr %l4
  store i1 false, ptr %d4
  %t83 = load i1, ptr %d0
  br i1 %t83, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d0
  %t84 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t84)
  br label %drop_done25
drop_done25:
  store %T.L_Bool %t82, ptr %l0
  store i1 true, ptr %d0
  %t85 = load %T.L_Bool, ptr %l0
  store i1 false, ptr %d0
  %t86 = call i64 @snake_fn_exp_count(%T.L_Bool %t85)
  store i64 %t86, ptr %l5
  %t87 = load i64, ptr %l5
  call void @snake_print_int(i64 %t87)
  %t88 = load i1, ptr %d4
  br i1 %t88, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d4
  %t89 = load %T.L_Bool, ptr %l4
  call void @snake_drop_L_Bool(%T.L_Bool %t89)
  br label %drop_done27
drop_done27:
  %t90 = load i1, ptr %d3
  br i1 %t90, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d3
  %t91 = load %T.L_Bool, ptr %l3
  call void @snake_drop_L_Bool(%T.L_Bool %t91)
  br label %drop_done29
drop_done29:
  %t92 = load i1, ptr %d1
  br i1 %t92, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d1
  %t93 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t93)
  br label %drop_done31
drop_done31:
  %t94 = load i1, ptr %d0
  br i1 %t94, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d0
  %t95 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t95)
  br label %drop_done33
drop_done33:
  ret void
}
define i64 @exp_count(%T.CList %arg0) {
entry:
  %t96 = extractvalue %T.CList %arg0, 0
  %t97 = extractvalue %T.CList %arg0, 1
  %t98 = insertvalue %T.L_Bool undef, ptr %t96, 0
  %t99 = insertvalue %T.L_Bool %t98, i64 %t97, 1
  %t100 = call i64 @snake_fn_exp_count(%T.L_Bool %t99)
  ret i64 %t100
}
define %T.CList @exp_twice(%T.CList %arg0) {
entry:
  %t101 = extractvalue %T.CList %arg0, 0
  %t102 = extractvalue %T.CList %arg0, 1
  %t103 = insertvalue %T.L_Int undef, ptr %t101, 0
  %t104 = insertvalue %T.L_Int %t103, i64 %t102, 1
  %t105 = call %T.L_Int @snake_fn_exp_twice(%T.L_Int %t104)
  %t106 = extractvalue %T.L_Int %t105, 0
  %t107 = extractvalue %T.L_Int %t105, 1
  %t108 = insertvalue %T.CList undef, ptr %t106, 0
  %t109 = insertvalue %T.CList %t108, i64 %t107, 1
  ret %T.CList %t109
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
