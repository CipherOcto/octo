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
declare { <4 x i64>, <4 x i1> } @llvm.ssub.with.overflow.v4i64(<4 x i64>, <4 x i64>)
declare { <4 x i64>, <4 x i1> } @llvm.smul.with.overflow.v4i64(<4 x i64>, <4 x i64>)

@.trap.0 = private unnamed_addr constant [75 x i8] c"tests/ui/ir_vector/input.snake:2:27: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [75 x i8] c"tests/ui/ir_vector/input.snake:3:27: runtime error: integer overflow in `-`", align 1
@.trap.2 = private unnamed_addr constant [75 x i8] c"tests/ui/ir_vector/input.snake:4:27: runtime error: integer overflow in `*`", align 1
@.trap.3 = private unnamed_addr constant [68 x i8] c"tests/ui/ir_vector/input.snake:5:27: runtime error: division by zero", align 1
@.trap.4 = private unnamed_addr constant [75 x i8] c"tests/ui/ir_vector/input.snake:5:27: runtime error: integer overflow in `/`", align 1
@.trap.5 = private unnamed_addr constant [69 x i8] c"tests/ui/ir_vector/input.snake:6:27: runtime error: remainder by zero", align 1
@.trap.6 = private unnamed_addr constant [75 x i8] c"tests/ui/ir_vector/input.snake:6:27: runtime error: integer overflow in `%`", align 1
@.trap.7 = private unnamed_addr constant [81 x i8] c"tests/ui/ir_vector/input.snake:7:25: runtime error: integer overflow in unary `-`", align 1
@.trap.8 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_vector/input.snake:8:42: runtime error: vector lane index out of bounds", align 1
@.trap.9 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_vector/input.snake:8:27: runtime error: vector lane index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:14: runtime error: integer overflow in `+`", align 1
@.trap.11 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:31: runtime error: integer overflow in `+`", align 1
@.trap.12 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:27: runtime error: integer overflow in `+`", align 1
@.trap.13 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:48: runtime error: integer overflow in `+`", align 1
@.trap.14 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:44: runtime error: integer overflow in `+`", align 1
@.trap.15 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:65: runtime error: integer overflow in `+`", align 1
@.trap.16 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:61: runtime error: integer overflow in `+`", align 1
@.trap.17 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:82: runtime error: integer overflow in `+`", align 1
@.trap.18 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:78: runtime error: integer overflow in `+`", align 1
@.trap.19 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:99: runtime error: integer overflow in `+`", align 1
@.trap.20 = private unnamed_addr constant [76 x i8] c"tests/ui/ir_vector/input.snake:17:95: runtime error: integer overflow in `+`", align 1
@.trap.21 = private unnamed_addr constant [77 x i8] c"tests/ui/ir_vector/input.snake:17:121: runtime error: integer overflow in `+`", align 1
@.trap.22 = private unnamed_addr constant [77 x i8] c"tests/ui/ir_vector/input.snake:17:112: runtime error: integer overflow in `+`", align 1
@.trap.23 = private unnamed_addr constant [77 x i8] c"tests/ui/ir_vector/input.snake:17:134: runtime error: integer overflow in `+`", align 1
@.trap.24 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_vector/input.snake:17:145: runtime error: vector lane index out of bounds", align 1
@.trap.25 = private unnamed_addr constant [77 x i8] c"tests/ui/ir_vector/input.snake:17:141: runtime error: integer overflow in `+`", align 1


define i64 @snake_fn_combine(<4 x i64> %arg0, <4 x i64> %arg1) {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca <4 x i64>
  %l2 = alloca <4 x i64>
  %l3 = alloca <4 x i64>
  %l4 = alloca <4 x i64>
  %l5 = alloca <4 x i64>
  %l6 = alloca <4 x i64>
  %l7 = alloca <4 x i64>
  %l8 = alloca <4 x i64>
  %l9 = alloca <4 x i1>
  %l10 = alloca <4 x i1>
  %l11 = alloca <4 x i64>
  %l12 = alloca i64
  %l13 = alloca <4 x i64>
  %l14 = alloca <4 x i64>
  %l15 = alloca <4 x i64>
  %l16 = alloca <4 x i64>
  %l17 = alloca <4 x i64>
  %l18 = alloca <4 x i64>
  %l19 = alloca i64
  %l20 = alloca <4 x i64>
  %l21 = alloca <4 x i1>
  %l22 = alloca <4 x i1>
  %l23 = alloca <4 x i1>
  %l24 = alloca <4 x i64>
  %l25 = alloca i1
  %l26 = alloca i1
  %l27 = alloca i1
  %l28 = alloca i1
  %l29 = alloca i64
  %l30 = alloca i64
  %l31 = alloca i64
  %l32 = alloca i64
  %l33 = alloca i64
  %l34 = alloca i64
  %l35 = alloca i64
  %l36 = alloca i64
  %l37 = alloca i64
  %l38 = alloca i64
  %l39 = alloca i64
  %l40 = alloca i64
  %l41 = alloca i64
  %l42 = alloca i64
  %l43 = alloca i64
  %l44 = alloca i64
  %l45 = alloca i64
  store <4 x i64> %arg0, ptr %l0
  store <4 x i64> %arg1, ptr %l1
  %t0 = load <4 x i64>, ptr %l0
  %t1 = load <4 x i64>, ptr %l1
  %t2 = call { <4 x i64>, <4 x i1> } @llvm.sadd.with.overflow.v4i64(<4 x i64> %t0, <4 x i64> %t1)
  %t3 = extractvalue { <4 x i64>, <4 x i1> } %t2, 0
  %t4 = extractvalue { <4 x i64>, <4 x i1> } %t2, 1
  %t5 = extractelement <4 x i1> %t4, i32 0
  %t6 = extractelement <4 x i1> %t4, i32 1
  %t7 = or i1 %t5, %t6
  %t8 = extractelement <4 x i1> %t4, i32 2
  %t9 = or i1 %t7, %t8
  %t10 = extractelement <4 x i1> %t4, i32 3
  %t11 = or i1 %t9, %t10
  br i1 %t11, label %vec_ovf0, label %vec_ok1
vec_ovf0:
  call void @snake_abort(ptr @.trap.0, i64 75)
  unreachable
vec_ok1:
  store <4 x i64> %t3, ptr %l13
  %t12 = load <4 x i64>, ptr %l13
  store <4 x i64> %t12, ptr %l2
  %t13 = load <4 x i64>, ptr %l0
  %t14 = load <4 x i64>, ptr %l1
  %t15 = call { <4 x i64>, <4 x i1> } @llvm.ssub.with.overflow.v4i64(<4 x i64> %t13, <4 x i64> %t14)
  %t16 = extractvalue { <4 x i64>, <4 x i1> } %t15, 0
  %t17 = extractvalue { <4 x i64>, <4 x i1> } %t15, 1
  %t18 = extractelement <4 x i1> %t17, i32 0
  %t19 = extractelement <4 x i1> %t17, i32 1
  %t20 = or i1 %t18, %t19
  %t21 = extractelement <4 x i1> %t17, i32 2
  %t22 = or i1 %t20, %t21
  %t23 = extractelement <4 x i1> %t17, i32 3
  %t24 = or i1 %t22, %t23
  br i1 %t24, label %vec_ovf2, label %vec_ok3
vec_ovf2:
  call void @snake_abort(ptr @.trap.1, i64 75)
  unreachable
vec_ok3:
  store <4 x i64> %t16, ptr %l14
  %t25 = load <4 x i64>, ptr %l14
  store <4 x i64> %t25, ptr %l3
  %t26 = load <4 x i64>, ptr %l0
  %t27 = load <4 x i64>, ptr %l1
  %t28 = call { <4 x i64>, <4 x i1> } @llvm.smul.with.overflow.v4i64(<4 x i64> %t26, <4 x i64> %t27)
  %t29 = extractvalue { <4 x i64>, <4 x i1> } %t28, 0
  %t30 = extractvalue { <4 x i64>, <4 x i1> } %t28, 1
  %t31 = extractelement <4 x i1> %t30, i32 0
  %t32 = extractelement <4 x i1> %t30, i32 1
  %t33 = or i1 %t31, %t32
  %t34 = extractelement <4 x i1> %t30, i32 2
  %t35 = or i1 %t33, %t34
  %t36 = extractelement <4 x i1> %t30, i32 3
  %t37 = or i1 %t35, %t36
  br i1 %t37, label %vec_ovf4, label %vec_ok5
vec_ovf4:
  call void @snake_abort(ptr @.trap.2, i64 75)
  unreachable
vec_ok5:
  store <4 x i64> %t29, ptr %l15
  %t38 = load <4 x i64>, ptr %l15
  store <4 x i64> %t38, ptr %l4
  %t39 = load <4 x i64>, ptr %l0
  %t40 = load <4 x i64>, ptr %l1
  %t41 = extractelement <4 x i64> %t39, i32 0
  %t42 = extractelement <4 x i64> %t40, i32 0
  %t43 = icmp eq i64 %t42, 0
  br i1 %t43, label %lane_zero6, label %lane_check7
lane_zero6:
  call void @snake_abort(ptr @.trap.3, i64 68)
  unreachable
lane_check7:
  %t44 = icmp eq i64 %t41, -9223372036854775808
  %t45 = icmp eq i64 %t42, -1
  %t46 = and i1 %t44, %t45
  br i1 %t46, label %lane_overflow8, label %lane_calc9
lane_overflow8:
  call void @snake_abort(ptr @.trap.4, i64 75)
  unreachable
lane_calc9:
  %t47 = sdiv i64 %t41, %t42
  %t48 = insertelement <4 x i64> undef, i64 %t47, i32 0
  %t49 = extractelement <4 x i64> %t39, i32 1
  %t50 = extractelement <4 x i64> %t40, i32 1
  %t51 = icmp eq i64 %t50, 0
  br i1 %t51, label %lane_zero10, label %lane_check11
lane_zero10:
  call void @snake_abort(ptr @.trap.3, i64 68)
  unreachable
lane_check11:
  %t52 = icmp eq i64 %t49, -9223372036854775808
  %t53 = icmp eq i64 %t50, -1
  %t54 = and i1 %t52, %t53
  br i1 %t54, label %lane_overflow12, label %lane_calc13
lane_overflow12:
  call void @snake_abort(ptr @.trap.4, i64 75)
  unreachable
lane_calc13:
  %t55 = sdiv i64 %t49, %t50
  %t56 = insertelement <4 x i64> %t48, i64 %t55, i32 1
  %t57 = extractelement <4 x i64> %t39, i32 2
  %t58 = extractelement <4 x i64> %t40, i32 2
  %t59 = icmp eq i64 %t58, 0
  br i1 %t59, label %lane_zero14, label %lane_check15
lane_zero14:
  call void @snake_abort(ptr @.trap.3, i64 68)
  unreachable
lane_check15:
  %t60 = icmp eq i64 %t57, -9223372036854775808
  %t61 = icmp eq i64 %t58, -1
  %t62 = and i1 %t60, %t61
  br i1 %t62, label %lane_overflow16, label %lane_calc17
lane_overflow16:
  call void @snake_abort(ptr @.trap.4, i64 75)
  unreachable
lane_calc17:
  %t63 = sdiv i64 %t57, %t58
  %t64 = insertelement <4 x i64> %t56, i64 %t63, i32 2
  %t65 = extractelement <4 x i64> %t39, i32 3
  %t66 = extractelement <4 x i64> %t40, i32 3
  %t67 = icmp eq i64 %t66, 0
  br i1 %t67, label %lane_zero18, label %lane_check19
lane_zero18:
  call void @snake_abort(ptr @.trap.3, i64 68)
  unreachable
lane_check19:
  %t68 = icmp eq i64 %t65, -9223372036854775808
  %t69 = icmp eq i64 %t66, -1
  %t70 = and i1 %t68, %t69
  br i1 %t70, label %lane_overflow20, label %lane_calc21
lane_overflow20:
  call void @snake_abort(ptr @.trap.4, i64 75)
  unreachable
lane_calc21:
  %t71 = sdiv i64 %t65, %t66
  %t72 = insertelement <4 x i64> %t64, i64 %t71, i32 3
  store <4 x i64> %t72, ptr %l16
  %t73 = load <4 x i64>, ptr %l16
  store <4 x i64> %t73, ptr %l5
  %t74 = load <4 x i64>, ptr %l0
  %t75 = load <4 x i64>, ptr %l1
  %t76 = extractelement <4 x i64> %t74, i32 0
  %t77 = extractelement <4 x i64> %t75, i32 0
  %t78 = icmp eq i64 %t77, 0
  br i1 %t78, label %lane_zero22, label %lane_check23
lane_zero22:
  call void @snake_abort(ptr @.trap.5, i64 69)
  unreachable
lane_check23:
  %t79 = icmp eq i64 %t76, -9223372036854775808
  %t80 = icmp eq i64 %t77, -1
  %t81 = and i1 %t79, %t80
  br i1 %t81, label %lane_overflow24, label %lane_calc25
lane_overflow24:
  call void @snake_abort(ptr @.trap.6, i64 75)
  unreachable
lane_calc25:
  %t82 = srem i64 %t76, %t77
  %t83 = insertelement <4 x i64> undef, i64 %t82, i32 0
  %t84 = extractelement <4 x i64> %t74, i32 1
  %t85 = extractelement <4 x i64> %t75, i32 1
  %t86 = icmp eq i64 %t85, 0
  br i1 %t86, label %lane_zero26, label %lane_check27
lane_zero26:
  call void @snake_abort(ptr @.trap.5, i64 69)
  unreachable
lane_check27:
  %t87 = icmp eq i64 %t84, -9223372036854775808
  %t88 = icmp eq i64 %t85, -1
  %t89 = and i1 %t87, %t88
  br i1 %t89, label %lane_overflow28, label %lane_calc29
lane_overflow28:
  call void @snake_abort(ptr @.trap.6, i64 75)
  unreachable
lane_calc29:
  %t90 = srem i64 %t84, %t85
  %t91 = insertelement <4 x i64> %t83, i64 %t90, i32 1
  %t92 = extractelement <4 x i64> %t74, i32 2
  %t93 = extractelement <4 x i64> %t75, i32 2
  %t94 = icmp eq i64 %t93, 0
  br i1 %t94, label %lane_zero30, label %lane_check31
lane_zero30:
  call void @snake_abort(ptr @.trap.5, i64 69)
  unreachable
lane_check31:
  %t95 = icmp eq i64 %t92, -9223372036854775808
  %t96 = icmp eq i64 %t93, -1
  %t97 = and i1 %t95, %t96
  br i1 %t97, label %lane_overflow32, label %lane_calc33
lane_overflow32:
  call void @snake_abort(ptr @.trap.6, i64 75)
  unreachable
lane_calc33:
  %t98 = srem i64 %t92, %t93
  %t99 = insertelement <4 x i64> %t91, i64 %t98, i32 2
  %t100 = extractelement <4 x i64> %t74, i32 3
  %t101 = extractelement <4 x i64> %t75, i32 3
  %t102 = icmp eq i64 %t101, 0
  br i1 %t102, label %lane_zero34, label %lane_check35
lane_zero34:
  call void @snake_abort(ptr @.trap.5, i64 69)
  unreachable
lane_check35:
  %t103 = icmp eq i64 %t100, -9223372036854775808
  %t104 = icmp eq i64 %t101, -1
  %t105 = and i1 %t103, %t104
  br i1 %t105, label %lane_overflow36, label %lane_calc37
lane_overflow36:
  call void @snake_abort(ptr @.trap.6, i64 75)
  unreachable
lane_calc37:
  %t106 = srem i64 %t100, %t101
  %t107 = insertelement <4 x i64> %t99, i64 %t106, i32 3
  store <4 x i64> %t107, ptr %l17
  %t108 = load <4 x i64>, ptr %l17
  store <4 x i64> %t108, ptr %l6
  %t109 = load <4 x i64>, ptr %l0
  %t110 = extractelement <4 x i64> %t109, i32 0
  %t111 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t110)
  %t112 = extractvalue { i64, i1 } %t111, 0
  %t113 = extractvalue { i64, i1 } %t111, 1
  br i1 %t113, label %trap38, label %ok39
trap38:
  call void @snake_abort(ptr @.trap.7, i64 81)
  unreachable
ok39:
  %t114 = insertelement <4 x i64> undef, i64 %t112, i32 0
  %t115 = extractelement <4 x i64> %t109, i32 1
  %t116 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t115)
  %t117 = extractvalue { i64, i1 } %t116, 0
  %t118 = extractvalue { i64, i1 } %t116, 1
  br i1 %t118, label %trap40, label %ok41
trap40:
  call void @snake_abort(ptr @.trap.7, i64 81)
  unreachable
ok41:
  %t119 = insertelement <4 x i64> %t114, i64 %t117, i32 1
  %t120 = extractelement <4 x i64> %t109, i32 2
  %t121 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t120)
  %t122 = extractvalue { i64, i1 } %t121, 0
  %t123 = extractvalue { i64, i1 } %t121, 1
  br i1 %t123, label %trap42, label %ok43
trap42:
  call void @snake_abort(ptr @.trap.7, i64 81)
  unreachable
ok43:
  %t124 = insertelement <4 x i64> %t119, i64 %t122, i32 2
  %t125 = extractelement <4 x i64> %t109, i32 3
  %t126 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t125)
  %t127 = extractvalue { i64, i1 } %t126, 0
  %t128 = extractvalue { i64, i1 } %t126, 1
  br i1 %t128, label %trap44, label %ok45
trap44:
  call void @snake_abort(ptr @.trap.7, i64 81)
  unreachable
ok45:
  %t129 = insertelement <4 x i64> %t124, i64 %t127, i32 3
  store <4 x i64> %t129, ptr %l18
  %t130 = load <4 x i64>, ptr %l18
  store <4 x i64> %t130, ptr %l7
  %t131 = load <4 x i64>, ptr %l1
  %t132 = icmp ult i64 1, 4
  br i1 %t132, label %lane_ok47, label %lane_trap46
lane_trap46:
  call void @snake_abort(ptr @.trap.8, i64 83)
  unreachable
lane_ok47:
  %t133 = trunc i64 1 to i32
  %t134 = extractelement <4 x i64> %t131, i32 %t133
  store i64 %t134, ptr %l19
  %t135 = load <4 x i64>, ptr %l0
  %t136 = load i64, ptr %l19
  %t137 = icmp ult i64 0, 4
  br i1 %t137, label %lane_ok49, label %lane_trap48
lane_trap48:
  call void @snake_abort(ptr @.trap.9, i64 83)
  unreachable
lane_ok49:
  %t138 = trunc i64 0 to i32
  %t139 = insertelement <4 x i64> %t135, i64 %t136, i32 %t138
  store <4 x i64> %t139, ptr %l20
  %t140 = load <4 x i64>, ptr %l20
  store <4 x i64> %t140, ptr %l8
  %t141 = load <4 x i64>, ptr %l0
  %t142 = load <4 x i64>, ptr %l8
  %t143 = icmp sle <4 x i64> %t141, %t142
  store <4 x i1> %t143, ptr %l21
  %t144 = load <4 x i1>, ptr %l21
  store <4 x i1> %t144, ptr %l9
  %t145 = load <4 x i1>, ptr %l9
  %t146 = insertelement <4 x i1> undef, i1 true, i32 0
  %t147 = insertelement <4 x i1> %t146, i1 true, i32 1
  %t148 = insertelement <4 x i1> %t147, i1 true, i32 2
  %t149 = insertelement <4 x i1> %t148, i1 true, i32 3
  %t150 = xor <4 x i1> %t145, %t149
  store <4 x i1> %t150, ptr %l22
  %t151 = load <4 x i1>, ptr %l9
  %t152 = load <4 x i1>, ptr %l22
  %t153 = and <4 x i1> %t151, %t152
  store <4 x i1> %t153, ptr %l23
  %t154 = load <4 x i1>, ptr %l23
  store <4 x i1> %t154, ptr %l10
  %t155 = load <4 x i1>, ptr %l9
  %t156 = load <4 x i64>, ptr %l0
  %t157 = load <4 x i64>, ptr %l1
  %t158 = select <4 x i1> %t155, <4 x i64> %t156, <4 x i64> %t157
  store <4 x i64> %t158, ptr %l24
  %t159 = load <4 x i64>, ptr %l24
  store <4 x i64> %t159, ptr %l11
  store i64 0, ptr %l12
  %t160 = load <4 x i1>, ptr %l10
  %t161 = extractelement <4 x i1> %t160, i32 0
  %t162 = extractelement <4 x i1> %t160, i32 1
  %t163 = or i1 %t161, %t162
  %t164 = extractelement <4 x i1> %t160, i32 2
  %t165 = or i1 %t163, %t164
  %t166 = extractelement <4 x i1> %t160, i32 3
  %t167 = or i1 %t165, %t166
  store i1 %t167, ptr %l25
  %t168 = load i1, ptr %l25
  store i1 %t168, ptr %l26
  %t169 = load i1, ptr %l26
  br i1 %t169, label %if_then50, label %if_else51
if_then50:
  store i64 1, ptr %l12
  br label %if_end52
if_else51:
  br label %if_end52
if_end52:
  %t170 = load <4 x i1>, ptr %l10
  %t171 = extractelement <4 x i1> %t170, i32 0
  %t172 = extractelement <4 x i1> %t170, i32 1
  %t173 = and i1 %t171, %t172
  %t174 = extractelement <4 x i1> %t170, i32 2
  %t175 = and i1 %t173, %t174
  %t176 = extractelement <4 x i1> %t170, i32 3
  %t177 = and i1 %t175, %t176
  store i1 %t177, ptr %l27
  %t178 = load i1, ptr %l27
  store i1 %t178, ptr %l28
  %t179 = load i1, ptr %l28
  br i1 %t179, label %if_then53, label %if_else54
if_then53:
  store i64 2, ptr %l12
  br label %if_end55
if_else54:
  br label %if_end55
if_end55:
  %t180 = load <4 x i64>, ptr %l2
  %t181 = extractelement <4 x i64> %t180, i32 0
  %t182 = extractelement <4 x i64> %t180, i32 1
  %t183 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t181, i64 %t182)
  %t184 = extractvalue { i64, i1 } %t183, 0
  %t185 = extractvalue { i64, i1 } %t183, 1
  br i1 %t185, label %trap56, label %ok57
trap56:
  call void @snake_abort(ptr @.trap.10, i64 76)
  unreachable
ok57:
  %t186 = extractelement <4 x i64> %t180, i32 2
  %t187 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t184, i64 %t186)
  %t188 = extractvalue { i64, i1 } %t187, 0
  %t189 = extractvalue { i64, i1 } %t187, 1
  br i1 %t189, label %trap58, label %ok59
trap58:
  call void @snake_abort(ptr @.trap.10, i64 76)
  unreachable
ok59:
  %t190 = extractelement <4 x i64> %t180, i32 3
  %t191 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t188, i64 %t190)
  %t192 = extractvalue { i64, i1 } %t191, 0
  %t193 = extractvalue { i64, i1 } %t191, 1
  br i1 %t193, label %trap60, label %ok61
trap60:
  call void @snake_abort(ptr @.trap.10, i64 76)
  unreachable
ok61:
  store i64 %t192, ptr %l29
  %t194 = load <4 x i64>, ptr %l3
  %t195 = extractelement <4 x i64> %t194, i32 0
  %t196 = extractelement <4 x i64> %t194, i32 1
  %t197 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t195, i64 %t196)
  %t198 = extractvalue { i64, i1 } %t197, 0
  %t199 = extractvalue { i64, i1 } %t197, 1
  br i1 %t199, label %trap62, label %ok63
trap62:
  call void @snake_abort(ptr @.trap.11, i64 76)
  unreachable
ok63:
  %t200 = extractelement <4 x i64> %t194, i32 2
  %t201 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t198, i64 %t200)
  %t202 = extractvalue { i64, i1 } %t201, 0
  %t203 = extractvalue { i64, i1 } %t201, 1
  br i1 %t203, label %trap64, label %ok65
trap64:
  call void @snake_abort(ptr @.trap.11, i64 76)
  unreachable
ok65:
  %t204 = extractelement <4 x i64> %t194, i32 3
  %t205 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t202, i64 %t204)
  %t206 = extractvalue { i64, i1 } %t205, 0
  %t207 = extractvalue { i64, i1 } %t205, 1
  br i1 %t207, label %trap66, label %ok67
trap66:
  call void @snake_abort(ptr @.trap.11, i64 76)
  unreachable
ok67:
  store i64 %t206, ptr %l30
  %t208 = load i64, ptr %l29
  %t209 = load i64, ptr %l30
  %t210 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t208, i64 %t209)
  %t211 = extractvalue { i64, i1 } %t210, 0
  %t212 = extractvalue { i64, i1 } %t210, 1
  br i1 %t212, label %trap68, label %ok69
trap68:
  call void @snake_abort(ptr @.trap.12, i64 76)
  unreachable
ok69:
  store i64 %t211, ptr %l31
  %t213 = load <4 x i64>, ptr %l4
  %t214 = extractelement <4 x i64> %t213, i32 0
  %t215 = extractelement <4 x i64> %t213, i32 1
  %t216 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t214, i64 %t215)
  %t217 = extractvalue { i64, i1 } %t216, 0
  %t218 = extractvalue { i64, i1 } %t216, 1
  br i1 %t218, label %trap70, label %ok71
trap70:
  call void @snake_abort(ptr @.trap.13, i64 76)
  unreachable
ok71:
  %t219 = extractelement <4 x i64> %t213, i32 2
  %t220 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t217, i64 %t219)
  %t221 = extractvalue { i64, i1 } %t220, 0
  %t222 = extractvalue { i64, i1 } %t220, 1
  br i1 %t222, label %trap72, label %ok73
trap72:
  call void @snake_abort(ptr @.trap.13, i64 76)
  unreachable
ok73:
  %t223 = extractelement <4 x i64> %t213, i32 3
  %t224 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t221, i64 %t223)
  %t225 = extractvalue { i64, i1 } %t224, 0
  %t226 = extractvalue { i64, i1 } %t224, 1
  br i1 %t226, label %trap74, label %ok75
trap74:
  call void @snake_abort(ptr @.trap.13, i64 76)
  unreachable
ok75:
  store i64 %t225, ptr %l32
  %t227 = load i64, ptr %l31
  %t228 = load i64, ptr %l32
  %t229 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t227, i64 %t228)
  %t230 = extractvalue { i64, i1 } %t229, 0
  %t231 = extractvalue { i64, i1 } %t229, 1
  br i1 %t231, label %trap76, label %ok77
trap76:
  call void @snake_abort(ptr @.trap.14, i64 76)
  unreachable
ok77:
  store i64 %t230, ptr %l33
  %t232 = load <4 x i64>, ptr %l5
  %t233 = extractelement <4 x i64> %t232, i32 0
  %t234 = extractelement <4 x i64> %t232, i32 1
  %t235 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t233, i64 %t234)
  %t236 = extractvalue { i64, i1 } %t235, 0
  %t237 = extractvalue { i64, i1 } %t235, 1
  br i1 %t237, label %trap78, label %ok79
trap78:
  call void @snake_abort(ptr @.trap.15, i64 76)
  unreachable
ok79:
  %t238 = extractelement <4 x i64> %t232, i32 2
  %t239 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t236, i64 %t238)
  %t240 = extractvalue { i64, i1 } %t239, 0
  %t241 = extractvalue { i64, i1 } %t239, 1
  br i1 %t241, label %trap80, label %ok81
trap80:
  call void @snake_abort(ptr @.trap.15, i64 76)
  unreachable
ok81:
  %t242 = extractelement <4 x i64> %t232, i32 3
  %t243 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t240, i64 %t242)
  %t244 = extractvalue { i64, i1 } %t243, 0
  %t245 = extractvalue { i64, i1 } %t243, 1
  br i1 %t245, label %trap82, label %ok83
trap82:
  call void @snake_abort(ptr @.trap.15, i64 76)
  unreachable
ok83:
  store i64 %t244, ptr %l34
  %t246 = load i64, ptr %l33
  %t247 = load i64, ptr %l34
  %t248 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t246, i64 %t247)
  %t249 = extractvalue { i64, i1 } %t248, 0
  %t250 = extractvalue { i64, i1 } %t248, 1
  br i1 %t250, label %trap84, label %ok85
trap84:
  call void @snake_abort(ptr @.trap.16, i64 76)
  unreachable
ok85:
  store i64 %t249, ptr %l35
  %t251 = load <4 x i64>, ptr %l6
  %t252 = extractelement <4 x i64> %t251, i32 0
  %t253 = extractelement <4 x i64> %t251, i32 1
  %t254 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t252, i64 %t253)
  %t255 = extractvalue { i64, i1 } %t254, 0
  %t256 = extractvalue { i64, i1 } %t254, 1
  br i1 %t256, label %trap86, label %ok87
trap86:
  call void @snake_abort(ptr @.trap.17, i64 76)
  unreachable
ok87:
  %t257 = extractelement <4 x i64> %t251, i32 2
  %t258 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t255, i64 %t257)
  %t259 = extractvalue { i64, i1 } %t258, 0
  %t260 = extractvalue { i64, i1 } %t258, 1
  br i1 %t260, label %trap88, label %ok89
trap88:
  call void @snake_abort(ptr @.trap.17, i64 76)
  unreachable
ok89:
  %t261 = extractelement <4 x i64> %t251, i32 3
  %t262 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t259, i64 %t261)
  %t263 = extractvalue { i64, i1 } %t262, 0
  %t264 = extractvalue { i64, i1 } %t262, 1
  br i1 %t264, label %trap90, label %ok91
trap90:
  call void @snake_abort(ptr @.trap.17, i64 76)
  unreachable
ok91:
  store i64 %t263, ptr %l36
  %t265 = load i64, ptr %l35
  %t266 = load i64, ptr %l36
  %t267 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t265, i64 %t266)
  %t268 = extractvalue { i64, i1 } %t267, 0
  %t269 = extractvalue { i64, i1 } %t267, 1
  br i1 %t269, label %trap92, label %ok93
trap92:
  call void @snake_abort(ptr @.trap.18, i64 76)
  unreachable
ok93:
  store i64 %t268, ptr %l37
  %t270 = load <4 x i64>, ptr %l7
  %t271 = extractelement <4 x i64> %t270, i32 0
  %t272 = extractelement <4 x i64> %t270, i32 1
  %t273 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t271, i64 %t272)
  %t274 = extractvalue { i64, i1 } %t273, 0
  %t275 = extractvalue { i64, i1 } %t273, 1
  br i1 %t275, label %trap94, label %ok95
trap94:
  call void @snake_abort(ptr @.trap.19, i64 76)
  unreachable
ok95:
  %t276 = extractelement <4 x i64> %t270, i32 2
  %t277 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t274, i64 %t276)
  %t278 = extractvalue { i64, i1 } %t277, 0
  %t279 = extractvalue { i64, i1 } %t277, 1
  br i1 %t279, label %trap96, label %ok97
trap96:
  call void @snake_abort(ptr @.trap.19, i64 76)
  unreachable
ok97:
  %t280 = extractelement <4 x i64> %t270, i32 3
  %t281 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t278, i64 %t280)
  %t282 = extractvalue { i64, i1 } %t281, 0
  %t283 = extractvalue { i64, i1 } %t281, 1
  br i1 %t283, label %trap98, label %ok99
trap98:
  call void @snake_abort(ptr @.trap.19, i64 76)
  unreachable
ok99:
  store i64 %t282, ptr %l38
  %t284 = load i64, ptr %l37
  %t285 = load i64, ptr %l38
  %t286 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t284, i64 %t285)
  %t287 = extractvalue { i64, i1 } %t286, 0
  %t288 = extractvalue { i64, i1 } %t286, 1
  br i1 %t288, label %trap100, label %ok101
trap100:
  call void @snake_abort(ptr @.trap.20, i64 76)
  unreachable
ok101:
  store i64 %t287, ptr %l39
  %t289 = load <4 x i64>, ptr %l11
  %t290 = extractelement <4 x i64> %t289, i32 0
  %t291 = extractelement <4 x i64> %t289, i32 1
  %t292 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t290, i64 %t291)
  %t293 = extractvalue { i64, i1 } %t292, 0
  %t294 = extractvalue { i64, i1 } %t292, 1
  br i1 %t294, label %trap102, label %ok103
trap102:
  call void @snake_abort(ptr @.trap.21, i64 77)
  unreachable
ok103:
  %t295 = extractelement <4 x i64> %t289, i32 2
  %t296 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t293, i64 %t295)
  %t297 = extractvalue { i64, i1 } %t296, 0
  %t298 = extractvalue { i64, i1 } %t296, 1
  br i1 %t298, label %trap104, label %ok105
trap104:
  call void @snake_abort(ptr @.trap.21, i64 77)
  unreachable
ok105:
  %t299 = extractelement <4 x i64> %t289, i32 3
  %t300 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t297, i64 %t299)
  %t301 = extractvalue { i64, i1 } %t300, 0
  %t302 = extractvalue { i64, i1 } %t300, 1
  br i1 %t302, label %trap106, label %ok107
trap106:
  call void @snake_abort(ptr @.trap.21, i64 77)
  unreachable
ok107:
  store i64 %t301, ptr %l40
  %t303 = load i64, ptr %l39
  %t304 = load i64, ptr %l40
  %t305 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t303, i64 %t304)
  %t306 = extractvalue { i64, i1 } %t305, 0
  %t307 = extractvalue { i64, i1 } %t305, 1
  br i1 %t307, label %trap108, label %ok109
trap108:
  call void @snake_abort(ptr @.trap.22, i64 77)
  unreachable
ok109:
  store i64 %t306, ptr %l41
  %t308 = load i64, ptr %l41
  %t309 = load i64, ptr %l12
  %t310 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t308, i64 %t309)
  %t311 = extractvalue { i64, i1 } %t310, 0
  %t312 = extractvalue { i64, i1 } %t310, 1
  br i1 %t312, label %trap110, label %ok111
trap110:
  call void @snake_abort(ptr @.trap.23, i64 77)
  unreachable
ok111:
  store i64 %t311, ptr %l42
  %t313 = load <4 x i64>, ptr %l8
  %t314 = icmp ult i64 2, 4
  br i1 %t314, label %lane_ok113, label %lane_trap112
lane_trap112:
  call void @snake_abort(ptr @.trap.24, i64 85)
  unreachable
lane_ok113:
  %t315 = trunc i64 2 to i32
  %t316 = extractelement <4 x i64> %t313, i32 %t315
  store i64 %t316, ptr %l43
  %t317 = load i64, ptr %l42
  %t318 = load i64, ptr %l43
  %t319 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t317, i64 %t318)
  %t320 = extractvalue { i64, i1 } %t319, 0
  %t321 = extractvalue { i64, i1 } %t319, 1
  br i1 %t321, label %trap114, label %ok115
trap114:
  call void @snake_abort(ptr @.trap.25, i64 77)
  unreachable
ok115:
  store i64 %t320, ptr %l44
  %t322 = load i64, ptr %l44
  store i64 %t322, ptr %l45
  %t323 = load i64, ptr %l45
  ret i64 %t323
}
define <2 x i1> @snake_fn_same(<2 x i1> %arg0, <2 x i1> %arg1) {
entry:
  %l0 = alloca <2 x i1>
  %l1 = alloca <2 x i1>
  %l2 = alloca <2 x i1>
  %l3 = alloca <2 x i1>
  store <2 x i1> %arg0, ptr %l0
  store <2 x i1> %arg1, ptr %l1
  %t324 = load <2 x i1>, ptr %l0
  %t325 = load <2 x i1>, ptr %l1
  %t326 = icmp eq <2 x i1> %t324, %t325
  store <2 x i1> %t326, ptr %l2
  %t327 = load <2 x i1>, ptr %l2
  store <2 x i1> %t327, ptr %l3
  %t328 = load <2 x i1>, ptr %l3
  ret <2 x i1> %t328
}
define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca <4 x i64>
  %l2 = alloca <4 x i64>
  %l3 = alloca <4 x i64>
  %l4 = alloca i64
  %t329 = insertelement <4 x i64> undef, i64 1, i32 0
  %t330 = insertelement <4 x i64> %t329, i64 2, i32 1
  %t331 = insertelement <4 x i64> %t330, i64 3, i32 2
  %t332 = insertelement <4 x i64> %t331, i64 4, i32 3
  store <4 x i64> %t332, ptr %l2
  %t333 = load <4 x i64>, ptr %l2
  store <4 x i64> %t333, ptr %l0
  %t334 = insertelement <4 x i64> undef, i64 2, i32 0
  %t335 = insertelement <4 x i64> %t334, i64 2, i32 1
  %t336 = insertelement <4 x i64> %t335, i64 2, i32 2
  %t337 = insertelement <4 x i64> %t336, i64 2, i32 3
  store <4 x i64> %t337, ptr %l3
  %t338 = load <4 x i64>, ptr %l3
  store <4 x i64> %t338, ptr %l1
  %t339 = load <4 x i64>, ptr %l0
  %t340 = load <4 x i64>, ptr %l1
  %t341 = call i64 @snake_fn_combine(<4 x i64> %t339, <4 x i64> %t340)
  store i64 %t341, ptr %l4
  %t342 = load i64, ptr %l4
  call void @snake_print_int(i64 %t342)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
