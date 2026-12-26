; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Store_0 = type { i64 }
%T.P_E_Store_1 = type {}
%T.E_Store = type { i64, %T.P_E_Store_0, %T.P_E_Store_1 }
%T.L_Int = type { ptr, i64 }
%T.S_Bag = type { %T.L_Int }
%T.S_Box$I = type { i64 }
%T.S_Box$S = type { %T.Str }
%T.S_Echo = type { i64 }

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

@.str.0 = private unnamed_addr constant [2 x i8] c"hi", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 2, i1 false }, align 8
@.str.1 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 0, i1 false }, align 8
@.str.2 = private unnamed_addr constant [1 x i8] c"k", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 1, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [82 x i8] c"tests/ui/ir_custom_index/input.snake:5:22: runtime error: list index out of bounds", align 1
@.trap.1 = private unnamed_addr constant [82 x i8] c"tests/ui/ir_custom_index/input.snake:8:15: runtime error: list index out of bounds", align 1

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
define void @snake_drop_S_Bag(%T.S_Bag %v) {
entry:
  %h0 = extractvalue %T.S_Bag %v, 0
  call void @snake_drop_L_Int(%T.L_Int %h0)
  ret void
}
define %T.S_Bag @snake_clone_S_Bag(%T.S_Bag %v) {
entry:
  %h0 = extractvalue %T.S_Bag %v, 0
  %h1 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %h0)
  %h2 = insertvalue %T.S_Bag undef, %T.L_Int %h1, 0
  ret %T.S_Bag %h2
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
define void @snake_drop_S_Box$S(%T.S_Box$S %v) {
entry:
  %h0 = extractvalue %T.S_Box$S %v, 0
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.S_Box$S @snake_clone_S_Box$S(%T.S_Box$S %v) {
entry:
  %h0 = extractvalue %T.S_Box$S %v, 0
  %h1 = call %T.Str @snake_clone_Str(%T.Str %h0)
  %h2 = insertvalue %T.S_Box$S undef, %T.Str %h1, 0
  ret %T.S_Box$S %h2
}

define i64 @snake_fn_Bag.op_index_get(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t0 = load ptr, ptr %l0
  %t1 = load %T.S_Bag, ptr %t0
  %t2 = extractvalue %T.S_Bag %t1, 0
  %t3 = extractvalue %T.L_Int %t2, 0
  %t4 = extractvalue %T.L_Int %t2, 1
  %t5 = load i64, ptr %l1
  %t6 = icmp ult i64 %t5, %t4
  br i1 %t6, label %bounds_ok1, label %bounds_trap0
bounds_trap0:
  call void @snake_abort(ptr @.trap.0, i64 82)
  unreachable
bounds_ok1:
  %t7 = getelementptr i64, ptr %t3, i64 %t5
  %t8 = load i64, ptr %t7
  store i64 %t8, ptr %l2
  %t9 = load i64, ptr %l2
  store i64 %t9, ptr %l3
  %t10 = load i64, ptr %l3
  ret i64 %t10
}
define void @snake_fn_Bag.op_index_set(ptr %arg0, i64 %arg1, i64 %arg2) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  store i64 %arg2, ptr %l2
  %t11 = load i64, ptr %l2
  %t12 = load ptr, ptr %l0
  %t13 = getelementptr %T.S_Bag, ptr %t12, i32 0, i32 0
  %t14 = load %T.L_Int, ptr %t13
  %t15 = extractvalue %T.L_Int %t14, 0
  %t16 = extractvalue %T.L_Int %t14, 1
  %t17 = load i64, ptr %l1
  %t18 = icmp ult i64 %t17, %t16
  br i1 %t18, label %bounds_ok3, label %bounds_trap2
bounds_trap2:
  call void @snake_abort(ptr @.trap.1, i64 82)
  unreachable
bounds_ok3:
  %t19 = getelementptr i64, ptr %t15, i64 %t17
  store i64 %t11, ptr %t19
  ret void
}
define i64 @snake_fn_Store.op_index_get(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  store i64 1, ptr %l2
  %t20 = load i64, ptr %l2
  ret i64 %t20
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Bag
  %l1 = alloca %T.S_Box$I
  %l2 = alloca %T.S_Box$S
  %l3 = alloca %T.S_Echo
  %l4 = alloca %T.E_Store
  %l5 = alloca %T.L_Int
  %l6 = alloca %T.S_Bag
  %l7 = alloca i64
  %l8 = alloca i64
  %l9 = alloca %T.S_Box$I
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca %T.Str
  %l13 = alloca %T.S_Box$S
  %l14 = alloca %T.Str
  %l15 = alloca %T.S_Echo
  %l16 = alloca i64
  %l17 = alloca %T.Str
  %l18 = alloca i64
  %l19 = alloca %T.E_Store
  %l20 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d12 = alloca i1
  store i1 false, ptr %d12
  %d13 = alloca i1
  store i1 false, ptr %d13
  %d14 = alloca i1
  store i1 false, ptr %d14
  %d17 = alloca i1
  store i1 false, ptr %d17
  %t21 = getelementptr i64, ptr null, i64 2
  %t22 = ptrtoint ptr %t21 to i64
  %t23 = call ptr @snake_alloc(i64 %t22)
  %t24 = getelementptr i64, ptr %t23, i64 0
  store i64 3, ptr %t24
  %t25 = getelementptr i64, ptr %t23, i64 1
  store i64 4, ptr %t25
  %t26 = insertvalue %T.L_Int undef, ptr %t23, 0
  %t27 = insertvalue %T.L_Int %t26, i64 2, 1
  %t28 = load i1, ptr %d5
  br i1 %t28, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d5
  %t29 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t29)
  br label %drop_done5
drop_done5:
  store %T.L_Int %t27, ptr %l5
  store i1 true, ptr %d5
  %t30 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t31 = insertvalue %T.S_Bag undef, %T.L_Int %t30, 0
  %t32 = load i1, ptr %d6
  br i1 %t32, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d6
  %t33 = load %T.S_Bag, ptr %l6
  call void @snake_drop_S_Bag(%T.S_Bag %t33)
  br label %drop_done7
drop_done7:
  store %T.S_Bag %t31, ptr %l6
  store i1 true, ptr %d6
  %t34 = load %T.S_Bag, ptr %l6
  store i1 false, ptr %d6
  %t35 = load i1, ptr %d0
  br i1 %t35, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d0
  %t36 = load %T.S_Bag, ptr %l0
  call void @snake_drop_S_Bag(%T.S_Bag %t36)
  br label %drop_done9
drop_done9:
  store %T.S_Bag %t34, ptr %l0
  store i1 true, ptr %d0
  %t37 = call i64 @snake_fn_Bag.op_index_get(ptr %l0, i64 1)
  store i64 %t37, ptr %l7
  %t38 = load i64, ptr %l7
  call void @snake_print_int(i64 %t38)
  call void @snake_fn_Bag.op_index_set(ptr %l0, i64 0, i64 9)
  %t39 = call i64 @snake_fn_Bag.op_index_get(ptr %l0, i64 0)
  store i64 %t39, ptr %l8
  %t40 = load i64, ptr %l8
  call void @snake_print_int(i64 %t40)
  %t41 = insertvalue %T.S_Box$I undef, i64 5, 0
  store %T.S_Box$I %t41, ptr %l9
  %t42 = load %T.S_Box$I, ptr %l9
  store %T.S_Box$I %t42, ptr %l1
  %t43 = call i64 @snake_fn_Box.op_index_get__I(ptr %l1, i64 0)
  store i64 %t43, ptr %l10
  %t44 = load i64, ptr %l10
  call void @snake_print_int(i64 %t44)
  call void @snake_fn_Box.op_index_set__I(ptr %l1, i64 1, i64 7)
  %t45 = call i64 @snake_fn_first__I(ptr %l1)
  store i64 %t45, ptr %l11
  %t46 = load i64, ptr %l11
  call void @snake_print_int(i64 %t46)
  %t47 = load %T.Str, ptr @.str.val.0
  %t48 = load %T.Str, ptr @.str.val.1
  %t49 = extractvalue %T.Str %t47, 0
  %t50 = extractvalue %T.Str %t47, 1
  %t51 = extractvalue %T.Str %t48, 0
  %t52 = extractvalue %T.Str %t48, 1
  %t53 = add i64 %t50, %t52
  %t54 = call ptr @snake_str_concat(ptr %t49, i64 %t50, ptr %t51, i64 %t52)
  %t55 = insertvalue %T.Str undef, ptr %t54, 0
  %t56 = insertvalue %T.Str %t55, i64 %t53, 1
  %t57 = insertvalue %T.Str %t56, i1 true, 2
  %t58 = load i1, ptr %d12
  br i1 %t58, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d12
  %t59 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t59)
  br label %drop_done11
drop_done11:
  store %T.Str %t57, ptr %l12
  store i1 true, ptr %d12
  %t60 = load %T.Str, ptr %l12
  store i1 false, ptr %d12
  %t61 = insertvalue %T.S_Box$S undef, %T.Str %t60, 0
  %t62 = load i1, ptr %d13
  br i1 %t62, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d13
  %t63 = load %T.S_Box$S, ptr %l13
  call void @snake_drop_S_Box$S(%T.S_Box$S %t63)
  br label %drop_done13
drop_done13:
  store %T.S_Box$S %t61, ptr %l13
  store i1 true, ptr %d13
  %t64 = load %T.S_Box$S, ptr %l13
  store i1 false, ptr %d13
  %t65 = load i1, ptr %d2
  br i1 %t65, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d2
  %t66 = load %T.S_Box$S, ptr %l2
  call void @snake_drop_S_Box$S(%T.S_Box$S %t66)
  br label %drop_done15
drop_done15:
  store %T.S_Box$S %t64, ptr %l2
  store i1 true, ptr %d2
  %t67 = call %T.Str @snake_fn_first__S(ptr %l2)
  %t68 = load i1, ptr %d14
  br i1 %t68, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d14
  %t69 = load %T.Str, ptr %l14
  call void @snake_drop_Str(%T.Str %t69)
  br label %drop_done17
drop_done17:
  store %T.Str %t67, ptr %l14
  store i1 true, ptr %d14
  %t70 = load %T.Str, ptr %l14
  %t71 = extractvalue %T.Str %t70, 0
  %t72 = extractvalue %T.Str %t70, 1
  call void @snake_print(ptr %t71, i64 %t72)
  %t73 = insertvalue %T.S_Echo undef, i64 8, 0
  store %T.S_Echo %t73, ptr %l15
  %t74 = load %T.S_Echo, ptr %l15
  store %T.S_Echo %t74, ptr %l3
  %t75 = call i64 @snake_fn_Echo.op_index_get__B(ptr %l3, i1 true)
  store i64 %t75, ptr %l16
  %t76 = load i64, ptr %l16
  call void @snake_print_int(i64 %t76)
  %t77 = load %T.Str, ptr @.str.val.2
  %t78 = load %T.Str, ptr @.str.val.1
  %t79 = extractvalue %T.Str %t77, 0
  %t80 = extractvalue %T.Str %t77, 1
  %t81 = extractvalue %T.Str %t78, 0
  %t82 = extractvalue %T.Str %t78, 1
  %t83 = add i64 %t80, %t82
  %t84 = call ptr @snake_str_concat(ptr %t79, i64 %t80, ptr %t81, i64 %t82)
  %t85 = insertvalue %T.Str undef, ptr %t84, 0
  %t86 = insertvalue %T.Str %t85, i64 %t83, 1
  %t87 = insertvalue %T.Str %t86, i1 true, 2
  %t88 = load i1, ptr %d17
  br i1 %t88, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d17
  %t89 = load %T.Str, ptr %l17
  call void @snake_drop_Str(%T.Str %t89)
  br label %drop_done19
drop_done19:
  store %T.Str %t87, ptr %l17
  store i1 true, ptr %d17
  %t90 = load %T.Str, ptr %l17
  store i1 false, ptr %d17
  %t91 = call i64 @snake_fn_Echo.op_index_get__S(ptr %l3, %T.Str %t90)
  store i64 %t91, ptr %l18
  %t92 = load i64, ptr %l18
  call void @snake_print_int(i64 %t92)
  call void @snake_fn_Echo.op_index_set__B(ptr %l3, i1 false, i64 3)
  %t93 = insertvalue %T.P_E_Store_0 undef, i64 1, 0
  %t94 = insertvalue %T.E_Store undef, i64 0, 0
  %t95 = insertvalue %T.E_Store %t94, %T.P_E_Store_0 %t93, 1
  store %T.E_Store %t95, ptr %l19
  %t96 = load %T.E_Store, ptr %l19
  store %T.E_Store %t96, ptr %l4
  %t97 = call i64 @snake_fn_Store.op_index_get(ptr %l4, i64 0)
  store i64 %t97, ptr %l20
  %t98 = load i64, ptr %l20
  call void @snake_print_int(i64 %t98)
  %t99 = load i1, ptr %d17
  br i1 %t99, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d17
  %t100 = load %T.Str, ptr %l17
  call void @snake_drop_Str(%T.Str %t100)
  br label %drop_done21
drop_done21:
  %t101 = load i1, ptr %d14
  br i1 %t101, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d14
  %t102 = load %T.Str, ptr %l14
  call void @snake_drop_Str(%T.Str %t102)
  br label %drop_done23
drop_done23:
  %t103 = load i1, ptr %d13
  br i1 %t103, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d13
  %t104 = load %T.S_Box$S, ptr %l13
  call void @snake_drop_S_Box$S(%T.S_Box$S %t104)
  br label %drop_done25
drop_done25:
  %t105 = load i1, ptr %d12
  br i1 %t105, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d12
  %t106 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t106)
  br label %drop_done27
drop_done27:
  %t107 = load i1, ptr %d6
  br i1 %t107, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d6
  %t108 = load %T.S_Bag, ptr %l6
  call void @snake_drop_S_Bag(%T.S_Bag %t108)
  br label %drop_done29
drop_done29:
  %t109 = load i1, ptr %d5
  br i1 %t109, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d5
  %t110 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t110)
  br label %drop_done31
drop_done31:
  %t111 = load i1, ptr %d2
  br i1 %t111, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d2
  %t112 = load %T.S_Box$S, ptr %l2
  call void @snake_drop_S_Box$S(%T.S_Box$S %t112)
  br label %drop_done33
drop_done33:
  %t113 = load i1, ptr %d0
  br i1 %t113, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d0
  %t114 = load %T.S_Bag, ptr %l0
  call void @snake_drop_S_Bag(%T.S_Bag %t114)
  br label %drop_done35
drop_done35:
  ret void
}
define i64 @snake_fn_Box.op_index_get__I(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t115 = load ptr, ptr %l0
  %t116 = load %T.S_Box$I, ptr %t115
  %t117 = extractvalue %T.S_Box$I %t116, 0
  store i64 %t117, ptr %l2
  %t118 = load i64, ptr %l2
  store i64 %t118, ptr %l3
  %t119 = load i64, ptr %l3
  ret i64 %t119
}
define void @snake_fn_Box.op_index_set__I(ptr %arg0, i64 %arg1, i64 %arg2) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  store i64 %arg2, ptr %l2
  %t120 = load i64, ptr %l2
  %t121 = load ptr, ptr %l0
  %t122 = getelementptr %T.S_Box$I, ptr %t121, i32 0, i32 0
  store i64 %t120, ptr %t122
  ret void
}
define i64 @snake_fn_first__I(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  %t123 = load ptr, ptr %l0
  %t124 = call i64 @snake_fn_Box.op_index_get__I(ptr %t123, i64 0)
  store i64 %t124, ptr %l1
  %t125 = load i64, ptr %l1
  store i64 %t125, ptr %l2
  %t126 = load i64, ptr %l2
  ret i64 %t126
}
define %T.Str @snake_fn_first__S(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store ptr %arg0, ptr %l0
  %t127 = load ptr, ptr %l0
  %t128 = call %T.Str @snake_fn_Box.op_index_get__S(ptr %t127, i64 0)
  %t129 = load i1, ptr %d1
  br i1 %t129, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d1
  %t130 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t130)
  br label %drop_done37
drop_done37:
  store %T.Str %t128, ptr %l1
  store i1 true, ptr %d1
  %t131 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t132 = load i1, ptr %d2
  br i1 %t132, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d2
  %t133 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t133)
  br label %drop_done39
drop_done39:
  store %T.Str %t131, ptr %l2
  store i1 true, ptr %d2
  %t134 = load i1, ptr %d1
  br i1 %t134, label %drop40, label %drop_done41
drop40:
  store i1 false, ptr %d1
  %t135 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t135)
  br label %drop_done41
drop_done41:
  %t136 = load %T.Str, ptr %l2
  ret %T.Str %t136
}
define i64 @snake_fn_Echo.op_index_get__B(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i64
  %l3 = alloca i64
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  %t137 = load ptr, ptr %l0
  %t138 = load %T.S_Echo, ptr %t137
  %t139 = extractvalue %T.S_Echo %t138, 0
  store i64 %t139, ptr %l2
  %t140 = load i64, ptr %l2
  store i64 %t140, ptr %l3
  %t141 = load i64, ptr %l3
  ret i64 %t141
}
define i64 @snake_fn_Echo.op_index_get__S(ptr %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca i64
  %d1 = alloca i1
  store i1 false, ptr %d1
  store ptr %arg0, ptr %l0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t142 = load ptr, ptr %l0
  %t143 = load %T.S_Echo, ptr %t142
  %t144 = extractvalue %T.S_Echo %t143, 0
  store i64 %t144, ptr %l2
  %t145 = load i64, ptr %l2
  store i64 %t145, ptr %l3
  %t146 = load i1, ptr %d1
  br i1 %t146, label %drop42, label %drop_done43
drop42:
  store i1 false, ptr %d1
  %t147 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t147)
  br label %drop_done43
drop_done43:
  %t148 = load i64, ptr %l3
  ret i64 %t148
}
define void @snake_fn_Echo.op_index_set__B(ptr %arg0, i1 %arg1, i64 %arg2) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  store i64 %arg2, ptr %l2
  %t149 = load i64, ptr %l2
  %t150 = load ptr, ptr %l0
  %t151 = getelementptr %T.S_Echo, ptr %t150, i32 0, i32 0
  store i64 %t149, ptr %t151
  ret void
}
define %T.Str @snake_fn_Box.op_index_get__S(ptr %arg0, i64 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca %T.Str
  %l3 = alloca %T.Str
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  store ptr %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t152 = load ptr, ptr %l0
  %t153 = load %T.S_Box$S, ptr %t152
  %t154 = extractvalue %T.S_Box$S %t153, 0
  %t155 = call %T.Str @snake_clone_Str(%T.Str %t154)
  %t156 = load i1, ptr %d2
  br i1 %t156, label %drop44, label %drop_done45
drop44:
  store i1 false, ptr %d2
  %t157 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t157)
  br label %drop_done45
drop_done45:
  store %T.Str %t155, ptr %l2
  store i1 true, ptr %d2
  %t158 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t159 = load i1, ptr %d3
  br i1 %t159, label %drop46, label %drop_done47
drop46:
  store i1 false, ptr %d3
  %t160 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t160)
  br label %drop_done47
drop_done47:
  store %T.Str %t158, ptr %l3
  store i1 true, ptr %d3
  %t161 = load i1, ptr %d2
  br i1 %t161, label %drop48, label %drop_done49
drop48:
  store i1 false, ptr %d2
  %t162 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t162)
  br label %drop_done49
drop_done49:
  %t163 = load %T.Str, ptr %l3
  ret %T.Str %t163
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
