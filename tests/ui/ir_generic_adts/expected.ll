; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Maybe$I_0 = type { i64 }
%T.P_E_Maybe$I_1 = type {}
%T.E_Maybe$I = type { i64, %T.P_E_Maybe$I_0, %T.P_E_Maybe$I_1 }
%T.P_E_Maybe$S_0 = type { %T.Str }
%T.P_E_Maybe$S_1 = type {}
%T.E_Maybe$S = type { i64, %T.P_E_Maybe$S_0, %T.P_E_Maybe$S_1 }
%T.S_Box$I = type { i64 }
%T.S_Box$S = type { %T.Str }
%T.S_Box$S5_Box$I = type { %T.S_Box$I }
%T.S_Pair$I$B = type { i64, i1 }
%T.S_Pair$I$I = type { i64, i64 }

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

@.str.0 = private unnamed_addr constant [1 x i8] c"x", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 1, i1 false }, align 8
@.str.1 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 0, i1 false }, align 8
@.str.2 = private unnamed_addr constant [8 x i8] c"fallback", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 8, i1 false }, align 8
@.str.3 = private unnamed_addr constant [2 x i8] c"hi", align 1
@.str.val.3 = private unnamed_addr constant %T.Str { ptr @.str.3, i64 2, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [82 x i8] c"tests/ui/ir_generic_adts/input.snake:43:22: runtime error: integer overflow in `+`", align 1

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
define void @snake_drop_E_Maybe$S(%T.E_Maybe$S %v) {
entry:
  %h0 = extractvalue %T.E_Maybe$S %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.E_Maybe$S %v, 1
  %h3 = extractvalue %T.P_E_Maybe$S_0 %h2, 0
  call void @snake_drop_Str(%T.Str %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.E_Maybe$S %v, 2
  br label %done0
done0:
  ret void
}
define %T.E_Maybe$S @snake_clone_E_Maybe$S(%T.E_Maybe$S %v) {
entry:
  %h0 = alloca %T.E_Maybe$S
  %h1 = extractvalue %T.E_Maybe$S %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.E_Maybe$S %v, 1
  %h4 = extractvalue %T.P_E_Maybe$S_0 %h3, 0
  %h5 = call %T.Str @snake_clone_Str(%T.Str %h4)
  %h6 = insertvalue %T.P_E_Maybe$S_0 undef, %T.Str %h5, 0
  %h7 = insertvalue %T.E_Maybe$S undef, i64 0, 0
  %h8 = insertvalue %T.E_Maybe$S %h7, %T.P_E_Maybe$S_0 %h6, 1
  store %T.E_Maybe$S %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = insertvalue %T.E_Maybe$S undef, i64 1, 0
  store %T.E_Maybe$S %h9, ptr %h0
  br label %done0
done0:
  %h10 = load %T.E_Maybe$S, ptr %h0
  ret %T.E_Maybe$S %h10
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

define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Box$I
  %l1 = alloca %T.S_Pair$I$B
  %l2 = alloca %T.E_Maybe$I
  %l3 = alloca %T.E_Maybe$I
  %l4 = alloca %T.E_Maybe$S
  %l5 = alloca %T.S_Box$S
  %l6 = alloca %T.S_Box$S5_Box$I
  %l7 = alloca %T.S_Pair$I$I
  %l8 = alloca %T.S_Box$I
  %l9 = alloca i64
  %l10 = alloca %T.S_Pair$I$B
  %l11 = alloca i64
  %l12 = alloca i1
  %l13 = alloca %T.E_Maybe$I
  %l14 = alloca i64
  %l15 = alloca %T.E_Maybe$I
  %l16 = alloca i64
  %l17 = alloca %T.Str
  %l18 = alloca %T.E_Maybe$S
  %l19 = alloca %T.Str
  %l20 = alloca %T.Str
  %l21 = alloca %T.Str
  %l22 = alloca %T.S_Box$S
  %l23 = alloca %T.Str
  %l24 = alloca %T.Str
  %l25 = alloca %T.S_Box$I
  %l26 = alloca %T.S_Box$S5_Box$I
  %l27 = alloca i64
  %l28 = alloca %T.S_Pair$I$I
  %l29 = alloca i64
  %l30 = alloca i64
  %l31 = alloca i64
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d17 = alloca i1
  store i1 false, ptr %d17
  %d18 = alloca i1
  store i1 false, ptr %d18
  %d19 = alloca i1
  store i1 false, ptr %d19
  %d20 = alloca i1
  store i1 false, ptr %d20
  %d21 = alloca i1
  store i1 false, ptr %d21
  %d22 = alloca i1
  store i1 false, ptr %d22
  %d23 = alloca i1
  store i1 false, ptr %d23
  %d24 = alloca i1
  store i1 false, ptr %d24
  %t0 = insertvalue %T.S_Box$I undef, i64 41, 0
  store %T.S_Box$I %t0, ptr %l8
  %t1 = load %T.S_Box$I, ptr %l8
  store %T.S_Box$I %t1, ptr %l0
  %t2 = call i64 @snake_fn_Box.get__I(ptr %l0)
  store i64 %t2, ptr %l9
  %t3 = load i64, ptr %l9
  call void @snake_print_int(i64 %t3)
  %t4 = insertvalue %T.S_Pair$I$B undef, i64 1, 0
  %t5 = insertvalue %T.S_Pair$I$B %t4, i1 true, 1
  store %T.S_Pair$I$B %t5, ptr %l10
  %t6 = load %T.S_Pair$I$B, ptr %l10
  store %T.S_Pair$I$B %t6, ptr %l1
  %t7 = load %T.S_Pair$I$B, ptr %l1
  %t8 = extractvalue %T.S_Pair$I$B %t7, 0
  store i64 %t8, ptr %l11
  %t9 = load i64, ptr %l11
  call void @snake_print_int(i64 %t9)
  %t10 = load %T.S_Pair$I$B, ptr %l1
  %t11 = extractvalue %T.S_Pair$I$B %t10, 1
  store i1 %t11, ptr %l12
  %t12 = load i1, ptr %l12
  %t13 = zext i1 %t12 to i8
  call void @snake_print_bool(i8 %t13)
  %t14 = insertvalue %T.P_E_Maybe$I_0 undef, i64 7, 0
  %t15 = insertvalue %T.E_Maybe$I undef, i64 0, 0
  %t16 = insertvalue %T.E_Maybe$I %t15, %T.P_E_Maybe$I_0 %t14, 1
  store %T.E_Maybe$I %t16, ptr %l13
  %t17 = load %T.E_Maybe$I, ptr %l13
  store %T.E_Maybe$I %t17, ptr %l2
  %t18 = load %T.E_Maybe$I, ptr %l2
  %t19 = call i64 @snake_fn_keep__I(%T.E_Maybe$I %t18, i64 0)
  store i64 %t19, ptr %l14
  %t20 = load i64, ptr %l14
  call void @snake_print_int(i64 %t20)
  %t21 = insertvalue %T.E_Maybe$I undef, i64 1, 0
  store %T.E_Maybe$I %t21, ptr %l15
  %t22 = load %T.E_Maybe$I, ptr %l15
  store %T.E_Maybe$I %t22, ptr %l3
  %t23 = load %T.E_Maybe$I, ptr %l3
  %t24 = call i64 @snake_fn_keep__I(%T.E_Maybe$I %t23, i64 3)
  store i64 %t24, ptr %l16
  %t25 = load i64, ptr %l16
  call void @snake_print_int(i64 %t25)
  %t26 = load %T.Str, ptr @.str.val.0
  %t27 = load %T.Str, ptr @.str.val.1
  %t28 = extractvalue %T.Str %t26, 0
  %t29 = extractvalue %T.Str %t26, 1
  %t30 = extractvalue %T.Str %t27, 0
  %t31 = extractvalue %T.Str %t27, 1
  %t32 = add i64 %t29, %t31
  %t33 = call ptr @snake_str_concat(ptr %t28, i64 %t29, ptr %t30, i64 %t31)
  %t34 = insertvalue %T.Str undef, ptr %t33, 0
  %t35 = insertvalue %T.Str %t34, i64 %t32, 1
  %t36 = insertvalue %T.Str %t35, i1 true, 2
  %t37 = load i1, ptr %d17
  br i1 %t37, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d17
  %t38 = load %T.Str, ptr %l17
  call void @snake_drop_Str(%T.Str %t38)
  br label %drop_done1
drop_done1:
  store %T.Str %t36, ptr %l17
  store i1 true, ptr %d17
  %t39 = load %T.Str, ptr %l17
  store i1 false, ptr %d17
  %t40 = insertvalue %T.P_E_Maybe$S_0 undef, %T.Str %t39, 0
  %t41 = insertvalue %T.E_Maybe$S undef, i64 0, 0
  %t42 = insertvalue %T.E_Maybe$S %t41, %T.P_E_Maybe$S_0 %t40, 1
  %t43 = load i1, ptr %d18
  br i1 %t43, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d18
  %t44 = load %T.E_Maybe$S, ptr %l18
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t44)
  br label %drop_done3
drop_done3:
  store %T.E_Maybe$S %t42, ptr %l18
  store i1 true, ptr %d18
  %t45 = load %T.E_Maybe$S, ptr %l18
  store i1 false, ptr %d18
  %t46 = load i1, ptr %d4
  br i1 %t46, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d4
  %t47 = load %T.E_Maybe$S, ptr %l4
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t47)
  br label %drop_done5
drop_done5:
  store %T.E_Maybe$S %t45, ptr %l4
  store i1 true, ptr %d4
  %t48 = load %T.Str, ptr @.str.val.2
  %t49 = load %T.Str, ptr @.str.val.1
  %t50 = extractvalue %T.Str %t48, 0
  %t51 = extractvalue %T.Str %t48, 1
  %t52 = extractvalue %T.Str %t49, 0
  %t53 = extractvalue %T.Str %t49, 1
  %t54 = add i64 %t51, %t53
  %t55 = call ptr @snake_str_concat(ptr %t50, i64 %t51, ptr %t52, i64 %t53)
  %t56 = insertvalue %T.Str undef, ptr %t55, 0
  %t57 = insertvalue %T.Str %t56, i64 %t54, 1
  %t58 = insertvalue %T.Str %t57, i1 true, 2
  %t59 = load i1, ptr %d19
  br i1 %t59, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d19
  %t60 = load %T.Str, ptr %l19
  call void @snake_drop_Str(%T.Str %t60)
  br label %drop_done7
drop_done7:
  store %T.Str %t58, ptr %l19
  store i1 true, ptr %d19
  %t61 = load %T.E_Maybe$S, ptr %l4
  store i1 false, ptr %d4
  %t62 = load %T.Str, ptr %l19
  store i1 false, ptr %d19
  %t63 = call %T.Str @snake_fn_keep__S(%T.E_Maybe$S %t61, %T.Str %t62)
  %t64 = load i1, ptr %d20
  br i1 %t64, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d20
  %t65 = load %T.Str, ptr %l20
  call void @snake_drop_Str(%T.Str %t65)
  br label %drop_done9
drop_done9:
  store %T.Str %t63, ptr %l20
  store i1 true, ptr %d20
  %t66 = load %T.Str, ptr %l20
  %t67 = extractvalue %T.Str %t66, 0
  %t68 = extractvalue %T.Str %t66, 1
  call void @snake_print(ptr %t67, i64 %t68)
  %t69 = load %T.Str, ptr @.str.val.3
  %t70 = load %T.Str, ptr @.str.val.1
  %t71 = extractvalue %T.Str %t69, 0
  %t72 = extractvalue %T.Str %t69, 1
  %t73 = extractvalue %T.Str %t70, 0
  %t74 = extractvalue %T.Str %t70, 1
  %t75 = add i64 %t72, %t74
  %t76 = call ptr @snake_str_concat(ptr %t71, i64 %t72, ptr %t73, i64 %t74)
  %t77 = insertvalue %T.Str undef, ptr %t76, 0
  %t78 = insertvalue %T.Str %t77, i64 %t75, 1
  %t79 = insertvalue %T.Str %t78, i1 true, 2
  %t80 = load i1, ptr %d21
  br i1 %t80, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d21
  %t81 = load %T.Str, ptr %l21
  call void @snake_drop_Str(%T.Str %t81)
  br label %drop_done11
drop_done11:
  store %T.Str %t79, ptr %l21
  store i1 true, ptr %d21
  %t82 = load %T.Str, ptr %l21
  store i1 false, ptr %d21
  %t83 = insertvalue %T.S_Box$S undef, %T.Str %t82, 0
  %t84 = load i1, ptr %d22
  br i1 %t84, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d22
  %t85 = load %T.S_Box$S, ptr %l22
  call void @snake_drop_S_Box$S(%T.S_Box$S %t85)
  br label %drop_done13
drop_done13:
  store %T.S_Box$S %t83, ptr %l22
  store i1 true, ptr %d22
  %t86 = load %T.S_Box$S, ptr %l22
  store i1 false, ptr %d22
  %t87 = load i1, ptr %d5
  br i1 %t87, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d5
  %t88 = load %T.S_Box$S, ptr %l5
  call void @snake_drop_S_Box$S(%T.S_Box$S %t88)
  br label %drop_done15
drop_done15:
  store %T.S_Box$S %t86, ptr %l5
  store i1 true, ptr %d5
  %t89 = call %T.Str @snake_fn_Box.get__S(ptr %l5)
  %t90 = load i1, ptr %d23
  br i1 %t90, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d23
  %t91 = load %T.Str, ptr %l23
  call void @snake_drop_Str(%T.Str %t91)
  br label %drop_done17
drop_done17:
  store %T.Str %t89, ptr %l23
  store i1 true, ptr %d23
  %t92 = load %T.Str, ptr %l23
  %t93 = extractvalue %T.Str %t92, 0
  %t94 = extractvalue %T.Str %t92, 1
  call void @snake_print(ptr %t93, i64 %t94)
  %t95 = call %T.Str @snake_fn_Box.get__S(ptr %l5)
  %t96 = load i1, ptr %d24
  br i1 %t96, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d24
  %t97 = load %T.Str, ptr %l24
  call void @snake_drop_Str(%T.Str %t97)
  br label %drop_done19
drop_done19:
  store %T.Str %t95, ptr %l24
  store i1 true, ptr %d24
  %t98 = load %T.Str, ptr %l24
  %t99 = extractvalue %T.Str %t98, 0
  %t100 = extractvalue %T.Str %t98, 1
  call void @snake_print(ptr %t99, i64 %t100)
  %t101 = insertvalue %T.S_Box$I undef, i64 9, 0
  store %T.S_Box$I %t101, ptr %l25
  %t102 = load %T.S_Box$I, ptr %l25
  %t103 = insertvalue %T.S_Box$S5_Box$I undef, %T.S_Box$I %t102, 0
  store %T.S_Box$S5_Box$I %t103, ptr %l26
  %t104 = load %T.S_Box$S5_Box$I, ptr %l26
  store %T.S_Box$S5_Box$I %t104, ptr %l6
  %t105 = load %T.S_Box$S5_Box$I, ptr %l6
  %t106 = extractvalue %T.S_Box$S5_Box$I %t105, 0
  %t107 = extractvalue %T.S_Box$I %t106, 0
  store i64 %t107, ptr %l27
  %t108 = load i64, ptr %l27
  call void @snake_print_int(i64 %t108)
  %t109 = call %T.S_Pair$I$I @snake_fn_make_pair__I(i64 2, i64 5)
  store %T.S_Pair$I$I %t109, ptr %l28
  %t110 = load %T.S_Pair$I$I, ptr %l28
  store %T.S_Pair$I$I %t110, ptr %l7
  %t111 = load %T.S_Pair$I$I, ptr %l7
  %t112 = extractvalue %T.S_Pair$I$I %t111, 0
  store i64 %t112, ptr %l29
  %t113 = load %T.S_Pair$I$I, ptr %l7
  %t114 = extractvalue %T.S_Pair$I$I %t113, 1
  store i64 %t114, ptr %l30
  %t115 = load i64, ptr %l29
  %t116 = load i64, ptr %l30
  %t117 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t115, i64 %t116)
  %t118 = extractvalue { i64, i1 } %t117, 0
  %t119 = extractvalue { i64, i1 } %t117, 1
  br i1 %t119, label %trap20, label %ok21
trap20:
  call void @snake_abort(ptr @.trap.0, i64 82)
  unreachable
ok21:
  store i64 %t118, ptr %l31
  %t120 = load i64, ptr %l31
  call void @snake_print_int(i64 %t120)
  %t121 = load i1, ptr %d24
  br i1 %t121, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d24
  %t122 = load %T.Str, ptr %l24
  call void @snake_drop_Str(%T.Str %t122)
  br label %drop_done23
drop_done23:
  %t123 = load i1, ptr %d23
  br i1 %t123, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d23
  %t124 = load %T.Str, ptr %l23
  call void @snake_drop_Str(%T.Str %t124)
  br label %drop_done25
drop_done25:
  %t125 = load i1, ptr %d22
  br i1 %t125, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d22
  %t126 = load %T.S_Box$S, ptr %l22
  call void @snake_drop_S_Box$S(%T.S_Box$S %t126)
  br label %drop_done27
drop_done27:
  %t127 = load i1, ptr %d21
  br i1 %t127, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d21
  %t128 = load %T.Str, ptr %l21
  call void @snake_drop_Str(%T.Str %t128)
  br label %drop_done29
drop_done29:
  %t129 = load i1, ptr %d20
  br i1 %t129, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d20
  %t130 = load %T.Str, ptr %l20
  call void @snake_drop_Str(%T.Str %t130)
  br label %drop_done31
drop_done31:
  %t131 = load i1, ptr %d19
  br i1 %t131, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d19
  %t132 = load %T.Str, ptr %l19
  call void @snake_drop_Str(%T.Str %t132)
  br label %drop_done33
drop_done33:
  %t133 = load i1, ptr %d18
  br i1 %t133, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d18
  %t134 = load %T.E_Maybe$S, ptr %l18
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t134)
  br label %drop_done35
drop_done35:
  %t135 = load i1, ptr %d17
  br i1 %t135, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d17
  %t136 = load %T.Str, ptr %l17
  call void @snake_drop_Str(%T.Str %t136)
  br label %drop_done37
drop_done37:
  %t137 = load i1, ptr %d5
  br i1 %t137, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d5
  %t138 = load %T.S_Box$S, ptr %l5
  call void @snake_drop_S_Box$S(%T.S_Box$S %t138)
  br label %drop_done39
drop_done39:
  %t139 = load i1, ptr %d4
  br i1 %t139, label %drop40, label %drop_done41
drop40:
  store i1 false, ptr %d4
  %t140 = load %T.E_Maybe$S, ptr %l4
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t140)
  br label %drop_done41
drop_done41:
  ret void
}
define i64 @snake_fn_Box.get__I(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca i64
  store ptr %arg0, ptr %l0
  %t141 = load ptr, ptr %l0
  %t142 = load %T.S_Box$I, ptr %t141
  %t143 = extractvalue %T.S_Box$I %t142, 0
  store i64 %t143, ptr %l1
  %t144 = load i64, ptr %l1
  store i64 %t144, ptr %l2
  %t145 = load i64, ptr %l2
  ret i64 %t145
}
define i64 @snake_fn_keep__I(%T.E_Maybe$I %arg0, i64 %arg1) {
entry:
  %l0 = alloca %T.E_Maybe$I
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca %T.E_Maybe$I
  %l4 = alloca i64
  %l5 = alloca i64
  store %T.E_Maybe$I %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t146 = load %T.E_Maybe$I, ptr %l0
  store %T.E_Maybe$I %t146, ptr %l3
  %t147 = load %T.E_Maybe$I, ptr %l3
  %t148 = extractvalue %T.E_Maybe$I %t147, 0
  %t149 = icmp eq i64 %t148, 0
  br i1 %t149, label %match_arm43, label %match_next44
match_arm43:
  %t150 = extractvalue %T.E_Maybe$I %t147, 1
  %t151 = extractvalue %T.P_E_Maybe$I_0 %t150, 0
  store i64 %t151, ptr %l2
  %t152 = load i64, ptr %l2
  store i64 %t152, ptr %l4
  %t153 = load i64, ptr %l4
  ret i64 %t153
match_next44:
  br label %match_arm45
match_arm45:
  %t154 = load i64, ptr %l1
  store i64 %t154, ptr %l5
  %t155 = load i64, ptr %l5
  ret i64 %t155
}
define %T.Str @snake_fn_keep__S(%T.E_Maybe$S %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.E_Maybe$S
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %l3 = alloca %T.E_Maybe$S
  %l4 = alloca %T.Str
  %l5 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  store %T.E_Maybe$S %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t156 = load %T.E_Maybe$S, ptr %l0
  store i1 false, ptr %d0
  %t157 = load i1, ptr %d3
  br i1 %t157, label %drop46, label %drop_done47
drop46:
  store i1 false, ptr %d3
  %t158 = load %T.E_Maybe$S, ptr %l3
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t158)
  br label %drop_done47
drop_done47:
  store %T.E_Maybe$S %t156, ptr %l3
  store i1 true, ptr %d3
  %t159 = load %T.E_Maybe$S, ptr %l3
  %t160 = extractvalue %T.E_Maybe$S %t159, 0
  %t161 = icmp eq i64 %t160, 0
  br i1 %t161, label %match_arm49, label %match_next50
match_arm49:
  %t162 = extractvalue %T.E_Maybe$S %t159, 1
  %t163 = extractvalue %T.P_E_Maybe$S_0 %t162, 0
  store %T.Str %t163, ptr %l2
  store i1 true, ptr %d2
  %t164 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t165 = load i1, ptr %d4
  br i1 %t165, label %drop51, label %drop_done52
drop51:
  store i1 false, ptr %d4
  %t166 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t166)
  br label %drop_done52
drop_done52:
  store %T.Str %t164, ptr %l4
  store i1 true, ptr %d4
  %t167 = load i1, ptr %d2
  br i1 %t167, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d2
  %t168 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t168)
  br label %drop_done54
drop_done54:
  %t169 = load i1, ptr %d1
  br i1 %t169, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d1
  %t170 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t170)
  br label %drop_done56
drop_done56:
  %t171 = load i1, ptr %d0
  br i1 %t171, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d0
  %t172 = load %T.E_Maybe$S, ptr %l0
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t172)
  br label %drop_done58
drop_done58:
  %t173 = load %T.Str, ptr %l4
  ret %T.Str %t173
match_next50:
  br label %match_arm59
match_arm59:
  %t174 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t175 = load i1, ptr %d5
  br i1 %t175, label %drop60, label %drop_done61
drop60:
  store i1 false, ptr %d5
  %t176 = load %T.Str, ptr %l5
  call void @snake_drop_Str(%T.Str %t176)
  br label %drop_done61
drop_done61:
  store %T.Str %t174, ptr %l5
  store i1 true, ptr %d5
  %t177 = load i1, ptr %d1
  br i1 %t177, label %drop62, label %drop_done63
drop62:
  store i1 false, ptr %d1
  %t178 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t178)
  br label %drop_done63
drop_done63:
  %t179 = load i1, ptr %d0
  br i1 %t179, label %drop64, label %drop_done65
drop64:
  store i1 false, ptr %d0
  %t180 = load %T.E_Maybe$S, ptr %l0
  call void @snake_drop_E_Maybe$S(%T.E_Maybe$S %t180)
  br label %drop_done65
drop_done65:
  %t181 = load %T.Str, ptr %l5
  ret %T.Str %t181
}
define %T.Str @snake_fn_Box.get__S(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store ptr %arg0, ptr %l0
  %t182 = load ptr, ptr %l0
  %t183 = load %T.S_Box$S, ptr %t182
  %t184 = extractvalue %T.S_Box$S %t183, 0
  %t185 = call %T.Str @snake_clone_Str(%T.Str %t184)
  %t186 = load i1, ptr %d1
  br i1 %t186, label %drop66, label %drop_done67
drop66:
  store i1 false, ptr %d1
  %t187 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t187)
  br label %drop_done67
drop_done67:
  store %T.Str %t185, ptr %l1
  store i1 true, ptr %d1
  %t188 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t189 = load i1, ptr %d2
  br i1 %t189, label %drop68, label %drop_done69
drop68:
  store i1 false, ptr %d2
  %t190 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t190)
  br label %drop_done69
drop_done69:
  store %T.Str %t188, ptr %l2
  store i1 true, ptr %d2
  %t191 = load i1, ptr %d1
  br i1 %t191, label %drop70, label %drop_done71
drop70:
  store i1 false, ptr %d1
  %t192 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t192)
  br label %drop_done71
drop_done71:
  %t193 = load %T.Str, ptr %l2
  ret %T.Str %t193
}
define %T.S_Pair$I$I @snake_fn_make_pair__I(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca %T.S_Pair$I$I
  %l3 = alloca %T.S_Pair$I$I
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t194 = load i64, ptr %l0
  %t195 = insertvalue %T.S_Pair$I$I undef, i64 %t194, 0
  %t196 = load i64, ptr %l1
  %t197 = insertvalue %T.S_Pair$I$I %t195, i64 %t196, 1
  store %T.S_Pair$I$I %t197, ptr %l2
  %t198 = load %T.S_Pair$I$I, ptr %l2
  store %T.S_Pair$I$I %t198, ptr %l3
  %t199 = load %T.S_Pair$I$I, ptr %l3
  ret %T.S_Pair$I$I %t199
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
