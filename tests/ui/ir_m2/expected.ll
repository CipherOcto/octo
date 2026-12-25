; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Maybe_0 = type {  }
%T.P_E_Maybe_1 = type { i64 }
%T.E_Maybe = type { i64, %T.P_E_Maybe_0, %T.P_E_Maybe_1 }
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

@.str.0 = private unnamed_addr constant [1 x i8] c"a", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 1, i1 false }, align 8
@.str.1 = private unnamed_addr constant [1 x i8] c"b", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 1, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [72 x i8] c"tests/ui/ir_m2/input.snake:10:11: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [72 x i8] c"tests/ui/ir_m2/input.snake:14:13: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [73 x i8] c"tests/ui/ir_m2/input.snake:24:13: runtime error: list index out of bounds", align 1
@.trap.3 = private unnamed_addr constant [73 x i8] c"tests/ui/ir_m2/input.snake:24:21: runtime error: list index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [72 x i8] c"tests/ui/ir_m2/input.snake:24:17: runtime error: integer overflow in `+`", align 1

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
define void @snake_drop_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 2
  br i1 %h0, label %owned0, label %done1
owned0:
  %h1 = extractvalue %T.Str %v, 0
  call void @snake_free(ptr %h1)
  br label %done1
done1:
  ret void
}
define %T.Str @snake_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @snake_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}

define void @snake_fn_bump(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  store ptr %arg0, ptr %l0
  %t0 = load ptr, ptr %l0
  %t1 = load i64, ptr %t0
  %t2 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1, i64 1)
  %t3 = extractvalue { i64, i1 } %t2, 0
  %t4 = extractvalue { i64, i1 } %t2, 1
  br i1 %t4, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 72)
  unreachable
ok1:
  store i64 %t3, ptr %l1
  %t5 = load i64, ptr %l1
  %t6 = load ptr, ptr %l0
  store i64 %t5, ptr %t6
  ret void
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca i64
  %l2 = alloca %T.E_Maybe
  %l3 = alloca i64
  %l4 = alloca %T.L_Int
  %l5 = alloca %T.Str
  %l6 = alloca %T.Str
  %l7 = alloca %T.S_Point
  %l8 = alloca i64
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca %T.E_Maybe
  %l12 = alloca %T.E_Maybe
  %l13 = alloca %T.L_Int
  %l14 = alloca i64
  %l15 = alloca i64
  %l16 = alloca i64
  %l17 = alloca i64
  %l18 = alloca %T.Str
  %l19 = alloca %T.Str
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d13 = alloca i1
  store i1 false, ptr %d13
  %d18 = alloca i1
  store i1 false, ptr %d18
  %d19 = alloca i1
  store i1 false, ptr %d19
  %t7 = insertvalue %T.S_Point undef, i64 1, 0
  %t8 = insertvalue %T.S_Point %t7, i64 2, 1
  store %T.S_Point %t8, ptr %l7
  %t9 = load %T.S_Point, ptr %l7
  store %T.S_Point %t9, ptr %l0
  %t10 = load %T.S_Point, ptr %l0
  %t11 = extractvalue %T.S_Point %t10, 0
  store i64 %t11, ptr %l8
  %t12 = load %T.S_Point, ptr %l0
  %t13 = extractvalue %T.S_Point %t12, 1
  store i64 %t13, ptr %l9
  %t14 = load i64, ptr %l8
  %t15 = load i64, ptr %l9
  %t16 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t14, i64 %t15)
  %t17 = extractvalue { i64, i1 } %t16, 0
  %t18 = extractvalue { i64, i1 } %t16, 1
  br i1 %t18, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 72)
  unreachable
ok3:
  store i64 %t17, ptr %l10
  %t19 = load i64, ptr %l10
  store i64 %t19, ptr %l1
  call void @snake_fn_bump(ptr %l1)
  %t20 = load i64, ptr %l1
  %t21 = insertvalue %T.P_E_Maybe_1 undef, i64 %t20, 0
  %t22 = insertvalue %T.E_Maybe undef, i64 1, 0
  %t23 = insertvalue %T.E_Maybe %t22, %T.P_E_Maybe_1 %t21, 2
  store %T.E_Maybe %t23, ptr %l11
  %t24 = load %T.E_Maybe, ptr %l11
  store %T.E_Maybe %t24, ptr %l2
  %t25 = load %T.E_Maybe, ptr %l2
  store %T.E_Maybe %t25, ptr %l12
  %t26 = load %T.E_Maybe, ptr %l12
  %t27 = extractvalue %T.E_Maybe %t26, 0
  %t28 = icmp eq i64 %t27, 0
  br i1 %t28, label %match_arm5, label %match_next6
match_arm5:
  call void @snake_print_int(i64 0)
  br label %match_end4
match_next6:
  br label %match_arm7
match_arm7:
  %t29 = extractvalue %T.E_Maybe %t26, 2
  %t30 = extractvalue %T.P_E_Maybe_1 %t29, 0
  store i64 %t30, ptr %l3
  %t31 = load i64, ptr %l3
  call void @snake_print_int(i64 %t31)
  br label %match_end4
match_end4:
  %t32 = getelementptr i64, ptr null, i64 2
  %t33 = ptrtoint ptr %t32 to i64
  %t34 = call ptr @snake_alloc(i64 %t33)
  %t35 = load i64, ptr %l1
  %t36 = getelementptr i64, ptr %t34, i64 0
  store i64 %t35, ptr %t36
  %t37 = getelementptr i64, ptr %t34, i64 1
  store i64 2, ptr %t37
  %t38 = insertvalue %T.L_Int undef, ptr %t34, 0
  %t39 = insertvalue %T.L_Int %t38, i64 2, 1
  %t40 = load i1, ptr %d13
  br i1 %t40, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d13
  %t41 = load %T.L_Int, ptr %l13
  call void @snake_drop_L_Int(%T.L_Int %t41)
  br label %drop_done9
drop_done9:
  store %T.L_Int %t39, ptr %l13
  store i1 true, ptr %d13
  %t42 = load %T.L_Int, ptr %l13
  store i1 false, ptr %d13
  %t43 = load i1, ptr %d4
  br i1 %t43, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d4
  %t44 = load %T.L_Int, ptr %l4
  call void @snake_drop_L_Int(%T.L_Int %t44)
  br label %drop_done11
drop_done11:
  store %T.L_Int %t42, ptr %l4
  store i1 true, ptr %d4
  %t45 = load %T.L_Int, ptr %l4
  %t46 = extractvalue %T.L_Int %t45, 1
  store i64 %t46, ptr %l14
  %t47 = load i64, ptr %l14
  call void @snake_print_int(i64 %t47)
  %t48 = load %T.L_Int, ptr %l4
  %t49 = extractvalue %T.L_Int %t48, 0
  %t50 = extractvalue %T.L_Int %t48, 1
  %t51 = icmp ult i64 0, %t50
  br i1 %t51, label %bounds_ok13, label %bounds_trap12
bounds_trap12:
  call void @snake_abort(ptr @.trap.2, i64 73)
  unreachable
bounds_ok13:
  %t52 = getelementptr i64, ptr %t49, i64 0
  %t53 = load i64, ptr %t52
  store i64 %t53, ptr %l15
  %t54 = load %T.L_Int, ptr %l4
  %t55 = extractvalue %T.L_Int %t54, 0
  %t56 = extractvalue %T.L_Int %t54, 1
  %t57 = icmp ult i64 1, %t56
  br i1 %t57, label %bounds_ok15, label %bounds_trap14
bounds_trap14:
  call void @snake_abort(ptr @.trap.3, i64 73)
  unreachable
bounds_ok15:
  %t58 = getelementptr i64, ptr %t55, i64 1
  %t59 = load i64, ptr %t58
  store i64 %t59, ptr %l16
  %t60 = load i64, ptr %l15
  %t61 = load i64, ptr %l16
  %t62 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t60, i64 %t61)
  %t63 = extractvalue { i64, i1 } %t62, 0
  %t64 = extractvalue { i64, i1 } %t62, 1
  br i1 %t64, label %trap16, label %ok17
trap16:
  call void @snake_abort(ptr @.trap.4, i64 72)
  unreachable
ok17:
  store i64 %t63, ptr %l17
  %t65 = load i64, ptr %l17
  call void @snake_print_int(i64 %t65)
  %t66 = load %T.Str, ptr @.str.val.0
  %t67 = load %T.Str, ptr @.str.val.1
  %t68 = extractvalue %T.Str %t66, 0
  %t69 = extractvalue %T.Str %t66, 1
  %t70 = extractvalue %T.Str %t67, 0
  %t71 = extractvalue %T.Str %t67, 1
  %t72 = add i64 %t69, %t71
  %t73 = call ptr @snake_str_concat(ptr %t68, i64 %t69, ptr %t70, i64 %t71)
  %t74 = insertvalue %T.Str undef, ptr %t73, 0
  %t75 = insertvalue %T.Str %t74, i64 %t72, 1
  %t76 = insertvalue %T.Str %t75, i1 true, 2
  %t77 = load i1, ptr %d18
  br i1 %t77, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d18
  %t78 = load %T.Str, ptr %l18
  call void @snake_drop_Str(%T.Str %t78)
  br label %drop_done19
drop_done19:
  store %T.Str %t76, ptr %l18
  store i1 true, ptr %d18
  %t79 = load %T.Str, ptr %l18
  store i1 false, ptr %d18
  %t80 = load i1, ptr %d5
  br i1 %t80, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d5
  %t81 = load %T.Str, ptr %l5
  call void @snake_drop_Str(%T.Str %t81)
  br label %drop_done21
drop_done21:
  store %T.Str %t79, ptr %l5
  store i1 true, ptr %d5
  %t82 = load %T.Str, ptr %l5
  %t83 = call %T.Str @snake_clone_Str(%T.Str %t82)
  %t84 = load i1, ptr %d19
  br i1 %t84, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d19
  %t85 = load %T.Str, ptr %l19
  call void @snake_drop_Str(%T.Str %t85)
  br label %drop_done23
drop_done23:
  store %T.Str %t83, ptr %l19
  store i1 true, ptr %d19
  %t86 = load %T.Str, ptr %l19
  store i1 false, ptr %d19
  %t87 = load i1, ptr %d6
  br i1 %t87, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d6
  %t88 = load %T.Str, ptr %l6
  call void @snake_drop_Str(%T.Str %t88)
  br label %drop_done25
drop_done25:
  store %T.Str %t86, ptr %l6
  store i1 true, ptr %d6
  %t89 = load %T.Str, ptr %l6
  %t90 = extractvalue %T.Str %t89, 0
  %t91 = extractvalue %T.Str %t89, 1
  call void @snake_print(ptr %t90, i64 %t91)
  %t92 = load i1, ptr %d19
  br i1 %t92, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d19
  %t93 = load %T.Str, ptr %l19
  call void @snake_drop_Str(%T.Str %t93)
  br label %drop_done27
drop_done27:
  %t94 = load i1, ptr %d18
  br i1 %t94, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d18
  %t95 = load %T.Str, ptr %l18
  call void @snake_drop_Str(%T.Str %t95)
  br label %drop_done29
drop_done29:
  %t96 = load i1, ptr %d13
  br i1 %t96, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d13
  %t97 = load %T.L_Int, ptr %l13
  call void @snake_drop_L_Int(%T.L_Int %t97)
  br label %drop_done31
drop_done31:
  %t98 = load i1, ptr %d6
  br i1 %t98, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d6
  %t99 = load %T.Str, ptr %l6
  call void @snake_drop_Str(%T.Str %t99)
  br label %drop_done33
drop_done33:
  %t100 = load i1, ptr %d5
  br i1 %t100, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d5
  %t101 = load %T.Str, ptr %l5
  call void @snake_drop_Str(%T.Str %t101)
  br label %drop_done35
drop_done35:
  %t102 = load i1, ptr %d4
  br i1 %t102, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d4
  %t103 = load %T.L_Int, ptr %l4
  call void @snake_drop_L_Int(%T.L_Int %t103)
  br label %drop_done37
drop_done37:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
