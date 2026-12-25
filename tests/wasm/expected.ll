; ModuleID = 'snake'
source_filename = "snake"

target triple = "wasm32-unknown-unknown"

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

@.str.0 = private unnamed_addr constant [6 x i8] c"hello ", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 6, i1 false }, align 8
@.str.1 = private unnamed_addr constant [7 x i8] c"literal", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 7, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:20:14: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:25:23: runtime error: integer overflow in `+`", align 1
@.trap.4 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:15: runtime error: list index out of bounds", align 1
@.trap.5 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:19: runtime error: integer overflow in `*`", align 1
@.trap.6 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:26: runtime error: list index out of bounds", align 1
@.trap.7 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:30: runtime error: integer overflow in `*`", align 1
@.trap.8 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:35:27: runtime error: integer overflow in `+`", align 1
@.trap.9 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:22: runtime error: list index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:36: runtime error: list index out of bounds", align 1

@llvm.used = appending global [10 x ptr] [ptr @wasm_add, ptr @wasm_flag, ptr @wasm_greet, ptr @wasm_lit, ptr @wasm_eq, ptr @wasm_overflow, ptr @wasm_sum, ptr @wasm_twice, ptr @wasm_count_true, ptr @wasm_invert], section "llvm.metadata"

define internal void @snake_drop_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Bool @snake_clone_L_Bool(%T.L_Bool %v) {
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
define internal void @snake_drop_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Int @snake_clone_L_Int(%T.L_Int %v) {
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
define internal void @snake_drop_Str(%T.Str %v) {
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
define internal %T.Str @snake_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @snake_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}

define internal i64 @snake_fn_helper(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t0 = load i64, ptr %l0
  %t1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t0, i64 1)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 69)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t6 = load i64, ptr %l0
  %t7 = call i64 @snake_fn_helper(i64 %t6)
  store i64 %t7, ptr %l2
  %t8 = load i64, ptr %l2
  %t9 = load i64, ptr %l1
  %t10 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 %t9)
  %t11 = extractvalue { i64, i1 } %t10, 0
  %t12 = extractvalue { i64, i1 } %t10, 1
  br i1 %t12, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 69)
  unreachable
ok3:
  store i64 %t11, ptr %l3
  %t13 = load i64, ptr %l3
  store i64 %t13, ptr %l4
  %t14 = load i64, ptr %l4
  ret i64 %t14
}
define internal i1 @snake_fn_wasm_flag(i1 %arg0) {
entry:
  %l0 = alloca i1
  %l1 = alloca i1
  %l2 = alloca i1
  store i1 %arg0, ptr %l0
  %t15 = load i1, ptr %l0
  %t16 = xor i1 %t15, true
  store i1 %t16, ptr %l1
  %t17 = load i1, ptr %l1
  store i1 %t17, ptr %l2
  %t18 = load i1, ptr %l2
  ret i1 %t18
}
define internal %T.Str @snake_fn_wasm_greet(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t19 = load %T.Str, ptr @.str.val.0
  %t20 = load %T.Str, ptr %l0
  %t21 = extractvalue %T.Str %t19, 0
  %t22 = extractvalue %T.Str %t19, 1
  %t23 = extractvalue %T.Str %t20, 0
  %t24 = extractvalue %T.Str %t20, 1
  %t25 = add i64 %t22, %t24
  %t26 = call ptr @snake_str_concat(ptr %t21, i64 %t22, ptr %t23, i64 %t24)
  %t27 = insertvalue %T.Str undef, ptr %t26, 0
  %t28 = insertvalue %T.Str %t27, i64 %t25, 1
  %t29 = insertvalue %T.Str %t28, i1 true, 2
  %t30 = load i1, ptr %d1
  br i1 %t30, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t31 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t31)
  br label %drop_done5
drop_done5:
  store %T.Str %t29, ptr %l1
  store i1 true, ptr %d1
  %t32 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t33 = load i1, ptr %d2
  br i1 %t33, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t34 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t34)
  br label %drop_done7
drop_done7:
  store %T.Str %t32, ptr %l2
  store i1 true, ptr %d2
  %t35 = load i1, ptr %d1
  br i1 %t35, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t36 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t36)
  br label %drop_done9
drop_done9:
  %t37 = load i1, ptr %d0
  br i1 %t37, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t38 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t38)
  br label %drop_done11
drop_done11:
  %t39 = load %T.Str, ptr %l2
  ret %T.Str %t39
}
define internal %T.Str @snake_fn_wasm_lit() {
entry:
  %l0 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %t40 = load %T.Str, ptr @.str.val.1
  %t41 = load i1, ptr %d0
  br i1 %t41, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t42 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t42)
  br label %drop_done13
drop_done13:
  store %T.Str %t40, ptr %l0
  store i1 true, ptr %d0
  %t43 = load %T.Str, ptr %l0
  ret %T.Str %t43
}
define internal i1 @snake_fn_wasm_eq(%T.Str %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca i1
  %l3 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t44 = load %T.Str, ptr %l0
  %t45 = load %T.Str, ptr %l1
  %t46 = extractvalue %T.Str %t44, 0
  %t47 = extractvalue %T.Str %t44, 1
  %t48 = extractvalue %T.Str %t45, 0
  %t49 = extractvalue %T.Str %t45, 1
  %t50 = call i8 @snake_str_eq(ptr %t46, i64 %t47, ptr %t48, i64 %t49)
  %t51 = icmp ne i8 %t50, 0
  store i1 %t51, ptr %l2
  %t52 = load i1, ptr %l2
  store i1 %t52, ptr %l3
  %t53 = load i1, ptr %d1
  br i1 %t53, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d1
  %t54 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t54)
  br label %drop_done15
drop_done15:
  %t55 = load i1, ptr %d0
  br i1 %t55, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t56 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t56)
  br label %drop_done17
drop_done17:
  %t57 = load i1, ptr %l3
  ret i1 %t57
}
define internal i64 @snake_fn_wasm_overflow(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t58 = load i64, ptr %l0
  %t59 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t58, i64 1)
  %t60 = extractvalue { i64, i1 } %t59, 0
  %t61 = extractvalue { i64, i1 } %t59, 1
  br i1 %t61, label %trap18, label %ok19
trap18:
  call void @snake_abort(ptr @.trap.2, i64 70)
  unreachable
ok19:
  store i64 %t60, ptr %l1
  %t62 = load i64, ptr %l1
  store i64 %t62, ptr %l2
  %t63 = load i64, ptr %l2
  ret i64 %t63
}
define internal i64 @snake_fn_wasm_sum(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t64 = load %T.L_Int, ptr %l0
  %t65 = extractvalue %T.L_Int %t64, 0
  %t66 = extractvalue %T.L_Int %t64, 1
  store i64 0, ptr %fl0
  br label %forl_cond20
forl_cond20:
  %t67 = load i64, ptr %fl0
  %t68 = icmp slt i64 %t67, %t66
  br i1 %t68, label %forl_body21, label %forl_end23
forl_body21:
  %t69 = getelementptr i64, ptr %t65, i64 %t67
  %t70 = load i64, ptr %t69
  store i64 %t70, ptr %l2
  %t71 = load i64, ptr %l1
  %t72 = load i64, ptr %l2
  %t73 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t71, i64 %t72)
  %t74 = extractvalue { i64, i1 } %t73, 0
  %t75 = extractvalue { i64, i1 } %t73, 1
  br i1 %t75, label %trap24, label %ok25
trap24:
  call void @snake_abort(ptr @.trap.3, i64 70)
  unreachable
ok25:
  store i64 %t74, ptr %l3
  %t76 = load i64, ptr %l3
  store i64 %t76, ptr %l1
  br label %forl_step22
forl_step22:
  %t77 = load i64, ptr %fl0
  %t78 = add i64 %t77, 1
  store i64 %t78, ptr %fl0
  br label %forl_cond20
forl_end23:
  %t79 = load i64, ptr %l1
  store i64 %t79, ptr %l4
  %t80 = load i1, ptr %d0
  br i1 %t80, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d0
  %t81 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t81)
  br label %drop_done27
drop_done27:
  %t82 = load i64, ptr %l4
  ret i64 %t82
}
define internal %T.L_Int @snake_fn_wasm_twice(%T.L_Int %arg0) {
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
  %t83 = load %T.L_Int, ptr %l0
  %t84 = extractvalue %T.L_Int %t83, 0
  %t85 = extractvalue %T.L_Int %t83, 1
  %t86 = icmp ult i64 0, %t85
  br i1 %t86, label %bounds_ok29, label %bounds_trap28
bounds_trap28:
  call void @snake_abort(ptr @.trap.4, i64 71)
  unreachable
bounds_ok29:
  %t87 = getelementptr i64, ptr %t84, i64 0
  %t88 = load i64, ptr %t87
  store i64 %t88, ptr %l1
  %t89 = load i64, ptr %l1
  %t90 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t89, i64 2)
  %t91 = extractvalue { i64, i1 } %t90, 0
  %t92 = extractvalue { i64, i1 } %t90, 1
  br i1 %t92, label %trap30, label %ok31
trap30:
  call void @snake_abort(ptr @.trap.5, i64 70)
  unreachable
ok31:
  store i64 %t91, ptr %l2
  %t93 = load %T.L_Int, ptr %l0
  %t94 = extractvalue %T.L_Int %t93, 0
  %t95 = extractvalue %T.L_Int %t93, 1
  %t96 = icmp ult i64 1, %t95
  br i1 %t96, label %bounds_ok33, label %bounds_trap32
bounds_trap32:
  call void @snake_abort(ptr @.trap.6, i64 71)
  unreachable
bounds_ok33:
  %t97 = getelementptr i64, ptr %t94, i64 1
  %t98 = load i64, ptr %t97
  store i64 %t98, ptr %l3
  %t99 = load i64, ptr %l3
  %t100 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t99, i64 2)
  %t101 = extractvalue { i64, i1 } %t100, 0
  %t102 = extractvalue { i64, i1 } %t100, 1
  br i1 %t102, label %trap34, label %ok35
trap34:
  call void @snake_abort(ptr @.trap.7, i64 70)
  unreachable
ok35:
  store i64 %t101, ptr %l4
  %t103 = getelementptr i64, ptr null, i64 2
  %t104 = ptrtoint ptr %t103 to i64
  %t105 = call ptr @snake_alloc(i64 %t104)
  %t106 = load i64, ptr %l2
  %t107 = getelementptr i64, ptr %t105, i64 0
  store i64 %t106, ptr %t107
  %t108 = load i64, ptr %l4
  %t109 = getelementptr i64, ptr %t105, i64 1
  store i64 %t108, ptr %t109
  %t110 = insertvalue %T.L_Int undef, ptr %t105, 0
  %t111 = insertvalue %T.L_Int %t110, i64 2, 1
  %t112 = load i1, ptr %d5
  br i1 %t112, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d5
  %t113 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t113)
  br label %drop_done37
drop_done37:
  store %T.L_Int %t111, ptr %l5
  store i1 true, ptr %d5
  %t114 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t115 = load i1, ptr %d6
  br i1 %t115, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d6
  %t116 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t116)
  br label %drop_done39
drop_done39:
  store %T.L_Int %t114, ptr %l6
  store i1 true, ptr %d6
  %t117 = load i1, ptr %d5
  br i1 %t117, label %drop40, label %drop_done41
drop40:
  store i1 false, ptr %d5
  %t118 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t118)
  br label %drop_done41
drop_done41:
  %t119 = load i1, ptr %d0
  br i1 %t119, label %drop42, label %drop_done43
drop42:
  store i1 false, ptr %d0
  %t120 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t120)
  br label %drop_done43
drop_done43:
  %t121 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t121
}
define internal i64 @snake_fn_wasm_count_true(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i64
  %l5 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t122 = load %T.L_Bool, ptr %l0
  %t123 = extractvalue %T.L_Bool %t122, 0
  %t124 = extractvalue %T.L_Bool %t122, 1
  store i64 0, ptr %fl0
  br label %forl_cond44
forl_cond44:
  %t125 = load i64, ptr %fl0
  %t126 = icmp slt i64 %t125, %t124
  br i1 %t126, label %forl_body45, label %forl_end47
forl_body45:
  %t127 = getelementptr i1, ptr %t123, i64 %t125
  %t128 = load i1, ptr %t127
  store i1 %t128, ptr %l2
  %t129 = load i1, ptr %l2
  store i1 %t129, ptr %l3
  %t130 = load i1, ptr %l3
  br i1 %t130, label %if_then48, label %if_else49
if_then48:
  %t131 = load i64, ptr %l1
  %t132 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t131, i64 1)
  %t133 = extractvalue { i64, i1 } %t132, 0
  %t134 = extractvalue { i64, i1 } %t132, 1
  br i1 %t134, label %trap51, label %ok52
trap51:
  call void @snake_abort(ptr @.trap.8, i64 70)
  unreachable
ok52:
  store i64 %t133, ptr %l4
  %t135 = load i64, ptr %l4
  store i64 %t135, ptr %l1
  br label %if_end50
if_else49:
  br label %if_end50
if_end50:
  br label %forl_step46
forl_step46:
  %t136 = load i64, ptr %fl0
  %t137 = add i64 %t136, 1
  store i64 %t137, ptr %fl0
  br label %forl_cond44
forl_end47:
  %t138 = load i64, ptr %l1
  store i64 %t138, ptr %l5
  %t139 = load i1, ptr %d0
  br i1 %t139, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d0
  %t140 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t140)
  br label %drop_done54
drop_done54:
  %t141 = load i64, ptr %l5
  ret i64 %t141
}
define internal %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  %l5 = alloca %T.L_Bool
  %l6 = alloca %T.L_Bool
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  %t142 = load %T.L_Bool, ptr %l0
  %t143 = extractvalue %T.L_Bool %t142, 0
  %t144 = extractvalue %T.L_Bool %t142, 1
  %t145 = icmp ult i64 0, %t144
  br i1 %t145, label %bounds_ok56, label %bounds_trap55
bounds_trap55:
  call void @snake_abort(ptr @.trap.9, i64 71)
  unreachable
bounds_ok56:
  %t146 = getelementptr i1, ptr %t143, i64 0
  %t147 = load i1, ptr %t146
  store i1 %t147, ptr %l1
  %t148 = load i1, ptr %l1
  %t149 = xor i1 %t148, true
  store i1 %t149, ptr %l2
  %t150 = load %T.L_Bool, ptr %l0
  %t151 = extractvalue %T.L_Bool %t150, 0
  %t152 = extractvalue %T.L_Bool %t150, 1
  %t153 = icmp ult i64 1, %t152
  br i1 %t153, label %bounds_ok58, label %bounds_trap57
bounds_trap57:
  call void @snake_abort(ptr @.trap.10, i64 71)
  unreachable
bounds_ok58:
  %t154 = getelementptr i1, ptr %t151, i64 1
  %t155 = load i1, ptr %t154
  store i1 %t155, ptr %l3
  %t156 = load i1, ptr %l3
  %t157 = xor i1 %t156, true
  store i1 %t157, ptr %l4
  %t158 = getelementptr i1, ptr null, i64 2
  %t159 = ptrtoint ptr %t158 to i64
  %t160 = call ptr @snake_alloc(i64 %t159)
  %t161 = load i1, ptr %l2
  %t162 = getelementptr i1, ptr %t160, i64 0
  store i1 %t161, ptr %t162
  %t163 = load i1, ptr %l4
  %t164 = getelementptr i1, ptr %t160, i64 1
  store i1 %t163, ptr %t164
  %t165 = insertvalue %T.L_Bool undef, ptr %t160, 0
  %t166 = insertvalue %T.L_Bool %t165, i64 2, 1
  %t167 = load i1, ptr %d5
  br i1 %t167, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d5
  %t168 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t168)
  br label %drop_done60
drop_done60:
  store %T.L_Bool %t166, ptr %l5
  store i1 true, ptr %d5
  %t169 = load %T.L_Bool, ptr %l5
  store i1 false, ptr %d5
  %t170 = load i1, ptr %d6
  br i1 %t170, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d6
  %t171 = load %T.L_Bool, ptr %l6
  call void @snake_drop_L_Bool(%T.L_Bool %t171)
  br label %drop_done62
drop_done62:
  store %T.L_Bool %t169, ptr %l6
  store i1 true, ptr %d6
  %t172 = load i1, ptr %d5
  br i1 %t172, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d5
  %t173 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t173)
  br label %drop_done64
drop_done64:
  %t174 = load i1, ptr %d0
  br i1 %t174, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d0
  %t175 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t175)
  br label %drop_done66
drop_done66:
  %t176 = load %T.L_Bool, ptr %l6
  ret %T.L_Bool %t176
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @wasm_add(i64 %arg0, i64 %arg1) "wasm-export-name"="wasm_add" {
entry:
  %t177 = call i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1)
  ret i64 %t177
}
define zeroext i1 @wasm_flag(i1 zeroext %arg0) "wasm-export-name"="wasm_flag" {
entry:
  %t178 = call zeroext i1 @snake_fn_wasm_flag(i1 %arg0)
  ret i1 %t178
}
define %T.CStr @wasm_greet(%T.CStr %arg0) "wasm-export-name"="wasm_greet" {
entry:
  %t179 = extractvalue %T.CStr %arg0, 0
  %t180 = extractvalue %T.CStr %arg0, 1
  %t181 = insertvalue %T.Str undef, ptr %t179, 0
  %t182 = insertvalue %T.Str %t181, i64 %t180, 1
  %t183 = insertvalue %T.Str %t182, i1 false, 2
  %t184 = call %T.Str @snake_fn_wasm_greet(%T.Str %t183)
  %t185 = extractvalue %T.Str %t184, 0
  %t186 = extractvalue %T.Str %t184, 1
  %t187 = extractvalue %T.Str %t184, 2
  br i1 %t187, label %export_owned67, label %export_clone68
export_owned67:
  br label %export_done69
export_clone68:
  %t188 = call ptr @snake_str_clone(ptr %t185, i64 %t186)
  br label %export_done69
export_done69:
  %t189 = phi ptr [ %t185, %export_owned67 ], [ %t188, %export_clone68 ]
  %t190 = insertvalue %T.CStr undef, ptr %t189, 0
  %t191 = insertvalue %T.CStr %t190, i64 %t186, 1
  ret %T.CStr %t191
}
define %T.CStr @wasm_lit() "wasm-export-name"="wasm_lit" {
entry:
  %t192 = call %T.Str @snake_fn_wasm_lit()
  %t193 = extractvalue %T.Str %t192, 0
  %t194 = extractvalue %T.Str %t192, 1
  %t195 = extractvalue %T.Str %t192, 2
  br i1 %t195, label %export_owned70, label %export_clone71
export_owned70:
  br label %export_done72
export_clone71:
  %t196 = call ptr @snake_str_clone(ptr %t193, i64 %t194)
  br label %export_done72
export_done72:
  %t197 = phi ptr [ %t193, %export_owned70 ], [ %t196, %export_clone71 ]
  %t198 = insertvalue %T.CStr undef, ptr %t197, 0
  %t199 = insertvalue %T.CStr %t198, i64 %t194, 1
  ret %T.CStr %t199
}
define zeroext i1 @wasm_eq(%T.CStr %arg0, %T.CStr %arg1) "wasm-export-name"="wasm_eq" {
entry:
  %t200 = extractvalue %T.CStr %arg0, 0
  %t201 = extractvalue %T.CStr %arg0, 1
  %t202 = insertvalue %T.Str undef, ptr %t200, 0
  %t203 = insertvalue %T.Str %t202, i64 %t201, 1
  %t204 = insertvalue %T.Str %t203, i1 false, 2
  %t205 = extractvalue %T.CStr %arg1, 0
  %t206 = extractvalue %T.CStr %arg1, 1
  %t207 = insertvalue %T.Str undef, ptr %t205, 0
  %t208 = insertvalue %T.Str %t207, i64 %t206, 1
  %t209 = insertvalue %T.Str %t208, i1 false, 2
  %t210 = call zeroext i1 @snake_fn_wasm_eq(%T.Str %t204, %T.Str %t209)
  ret i1 %t210
}
define i64 @wasm_overflow(i64 %arg0) "wasm-export-name"="wasm_overflow" {
entry:
  %t211 = call i64 @snake_fn_wasm_overflow(i64 %arg0)
  ret i64 %t211
}
define i64 @wasm_sum(%T.CList %arg0) "wasm-export-name"="wasm_sum" {
entry:
  %t212 = extractvalue %T.CList %arg0, 0
  %t213 = extractvalue %T.CList %arg0, 1
  %t214 = insertvalue %T.L_Int undef, ptr %t212, 0
  %t215 = insertvalue %T.L_Int %t214, i64 %t213, 1
  %t216 = call i64 @snake_fn_wasm_sum(%T.L_Int %t215)
  ret i64 %t216
}
define %T.CList @wasm_twice(%T.CList %arg0) "wasm-export-name"="wasm_twice" {
entry:
  %t217 = extractvalue %T.CList %arg0, 0
  %t218 = extractvalue %T.CList %arg0, 1
  %t219 = insertvalue %T.L_Int undef, ptr %t217, 0
  %t220 = insertvalue %T.L_Int %t219, i64 %t218, 1
  %t221 = call %T.L_Int @snake_fn_wasm_twice(%T.L_Int %t220)
  %t222 = extractvalue %T.L_Int %t221, 0
  %t223 = extractvalue %T.L_Int %t221, 1
  %t224 = insertvalue %T.CList undef, ptr %t222, 0
  %t225 = insertvalue %T.CList %t224, i64 %t223, 1
  ret %T.CList %t225
}
define i64 @wasm_count_true(%T.CList %arg0) "wasm-export-name"="wasm_count_true" {
entry:
  %t226 = extractvalue %T.CList %arg0, 0
  %t227 = extractvalue %T.CList %arg0, 1
  %t228 = insertvalue %T.L_Bool undef, ptr %t226, 0
  %t229 = insertvalue %T.L_Bool %t228, i64 %t227, 1
  %t230 = call i64 @snake_fn_wasm_count_true(%T.L_Bool %t229)
  ret i64 %t230
}
define %T.CList @wasm_invert(%T.CList %arg0) "wasm-export-name"="wasm_invert" {
entry:
  %t231 = extractvalue %T.CList %arg0, 0
  %t232 = extractvalue %T.CList %arg0, 1
  %t233 = insertvalue %T.L_Bool undef, ptr %t231, 0
  %t234 = insertvalue %T.L_Bool %t233, i64 %t232, 1
  %t235 = call %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %t234)
  %t236 = extractvalue %T.L_Bool %t235, 0
  %t237 = extractvalue %T.L_Bool %t235, 1
  %t238 = insertvalue %T.CList undef, ptr %t236, 0
  %t239 = insertvalue %T.CList %t238, i64 %t237, 1
  ret %T.CList %t239
}
