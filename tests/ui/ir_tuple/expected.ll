; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.T_2_Int__Bool = type { i64, i1 }
%T.T_2_Int__Str = type { i64, %T.Str }
%T.T_2_T_2_Int__Bool__Str = type { %T.T_2_Int__Bool, %T.Str }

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
@.str.2 = private unnamed_addr constant [1 x i8] c"z", align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 1, i1 false }, align 8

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
define void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_Int__Str %v, 1
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.T_2_Int__Str @snake_clone_T_2_Int__Str(%T.T_2_Int__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_Int__Str %v, 0
  %h1 = insertvalue %T.T_2_Int__Str undef, i64 %h0, 0
  %h2 = extractvalue %T.T_2_Int__Str %v, 1
  %h3 = call %T.Str @snake_clone_Str(%T.Str %h2)
  %h4 = insertvalue %T.T_2_Int__Str %h1, %T.Str %h3, 1
  ret %T.T_2_Int__Str %h4
}
define void @snake_drop_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_T_2_Int__Bool__Str %v, 1
  call void @snake_drop_Str(%T.Str %h0)
  ret void
}
define %T.T_2_T_2_Int__Bool__Str @snake_clone_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %v) {
entry:
  %h0 = extractvalue %T.T_2_T_2_Int__Bool__Str %v, 0
  %h1 = insertvalue %T.T_2_T_2_Int__Bool__Str undef, %T.T_2_Int__Bool %h0, 0
  %h2 = extractvalue %T.T_2_T_2_Int__Bool__Str %v, 1
  %h3 = call %T.Str @snake_clone_Str(%T.Str %h2)
  %h4 = insertvalue %T.T_2_T_2_Int__Bool__Str %h1, %T.Str %h3, 1
  ret %T.T_2_T_2_Int__Bool__Str %h4
}

define %T.T_2_Int__Str @snake_fn_pair(i64 %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca %T.Str
  %l2 = alloca %T.T_2_Int__Str
  %l3 = alloca %T.T_2_Int__Str
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  store i64 %arg0, ptr %l0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t0 = load i64, ptr %l0
  %t1 = insertvalue %T.T_2_Int__Str undef, i64 %t0, 0
  %t2 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t3 = insertvalue %T.T_2_Int__Str %t1, %T.Str %t2, 1
  %t4 = load i1, ptr %d2
  br i1 %t4, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d2
  %t5 = load %T.T_2_Int__Str, ptr %l2
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t5)
  br label %drop_done1
drop_done1:
  store %T.T_2_Int__Str %t3, ptr %l2
  store i1 true, ptr %d2
  %t6 = load %T.T_2_Int__Str, ptr %l2
  store i1 false, ptr %d2
  %t7 = load i1, ptr %d3
  br i1 %t7, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d3
  %t8 = load %T.T_2_Int__Str, ptr %l3
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t8)
  br label %drop_done3
drop_done3:
  store %T.T_2_Int__Str %t6, ptr %l3
  store i1 true, ptr %d3
  %t9 = load i1, ptr %d2
  br i1 %t9, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d2
  %t10 = load %T.T_2_Int__Str, ptr %l2
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t10)
  br label %drop_done5
drop_done5:
  %t11 = load i1, ptr %d1
  br i1 %t11, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d1
  %t12 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t12)
  br label %drop_done7
drop_done7:
  %t13 = load %T.T_2_Int__Str, ptr %l3
  ret %T.T_2_Int__Str %t13
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.T_2_Int__Str
  %l1 = alloca %T.T_2_Int__Bool
  %l2 = alloca %T.T_2_Int__Bool
  %l3 = alloca %T.T_2_T_2_Int__Bool__Str
  %l4 = alloca %T.Str
  %l5 = alloca %T.T_2_Int__Str
  %l6 = alloca i64
  %l7 = alloca %T.Str
  %l8 = alloca %T.T_2_Int__Bool
  %l9 = alloca i1
  %l10 = alloca %T.T_2_Int__Bool
  %l11 = alloca %T.Str
  %l12 = alloca %T.T_2_T_2_Int__Bool__Str
  %l13 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d7 = alloca i1
  store i1 false, ptr %d7
  %d11 = alloca i1
  store i1 false, ptr %d11
  %d12 = alloca i1
  store i1 false, ptr %d12
  %t14 = load %T.Str, ptr @.str.val.0
  %t15 = load %T.Str, ptr @.str.val.1
  %t16 = extractvalue %T.Str %t14, 0
  %t17 = extractvalue %T.Str %t14, 1
  %t18 = extractvalue %T.Str %t15, 0
  %t19 = extractvalue %T.Str %t15, 1
  %t20 = add i64 %t17, %t19
  %t21 = call ptr @snake_str_concat(ptr %t16, i64 %t17, ptr %t18, i64 %t19)
  %t22 = insertvalue %T.Str undef, ptr %t21, 0
  %t23 = insertvalue %T.Str %t22, i64 %t20, 1
  %t24 = insertvalue %T.Str %t23, i1 true, 2
  %t25 = load i1, ptr %d4
  br i1 %t25, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d4
  %t26 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t26)
  br label %drop_done9
drop_done9:
  store %T.Str %t24, ptr %l4
  store i1 true, ptr %d4
  %t27 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t28 = call %T.T_2_Int__Str @snake_fn_pair(i64 1, %T.Str %t27)
  %t29 = load i1, ptr %d5
  br i1 %t29, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d5
  %t30 = load %T.T_2_Int__Str, ptr %l5
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t30)
  br label %drop_done11
drop_done11:
  store %T.T_2_Int__Str %t28, ptr %l5
  store i1 true, ptr %d5
  %t31 = load %T.T_2_Int__Str, ptr %l5
  store i1 false, ptr %d5
  %t32 = load i1, ptr %d0
  br i1 %t32, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t33 = load %T.T_2_Int__Str, ptr %l0
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t33)
  br label %drop_done13
drop_done13:
  store %T.T_2_Int__Str %t31, ptr %l0
  store i1 true, ptr %d0
  %t34 = load %T.T_2_Int__Str, ptr %l0
  %t35 = extractvalue %T.T_2_Int__Str %t34, 0
  store i64 %t35, ptr %l6
  %t36 = load i64, ptr %l6
  call void @snake_print_int(i64 %t36)
  %t37 = load %T.T_2_Int__Str, ptr %l0
  %t38 = extractvalue %T.T_2_Int__Str %t37, 1
  %t39 = load i1, ptr %d7
  br i1 %t39, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d7
  %t40 = load %T.Str, ptr %l7
  call void @snake_drop_Str(%T.Str %t40)
  br label %drop_done15
drop_done15:
  store %T.Str %t38, ptr %l7
  store i1 true, ptr %d7
  %t41 = load %T.Str, ptr %l7
  %t42 = extractvalue %T.Str %t41, 0
  %t43 = extractvalue %T.Str %t41, 1
  call void @snake_print(ptr %t42, i64 %t43)
  %t44 = getelementptr %T.T_2_Int__Str, ptr %l0, i32 0, i32 0
  store i64 2, ptr %t44
  %t45 = insertvalue %T.T_2_Int__Bool undef, i64 1, 0
  %t46 = insertvalue %T.T_2_Int__Bool %t45, i1 true, 1
  store %T.T_2_Int__Bool %t46, ptr %l8
  %t47 = load %T.T_2_Int__Bool, ptr %l8
  store %T.T_2_Int__Bool %t47, ptr %l1
  %t48 = load %T.T_2_Int__Bool, ptr %l1
  store %T.T_2_Int__Bool %t48, ptr %l2
  %t49 = load %T.T_2_Int__Bool, ptr %l2
  %t50 = extractvalue %T.T_2_Int__Bool %t49, 1
  store i1 %t50, ptr %l9
  %t51 = load i1, ptr %l9
  %t52 = zext i1 %t51 to i8
  call void @snake_print_bool(i8 %t52)
  %t53 = insertvalue %T.T_2_Int__Bool undef, i64 3, 0
  %t54 = insertvalue %T.T_2_Int__Bool %t53, i1 false, 1
  store %T.T_2_Int__Bool %t54, ptr %l10
  %t55 = load %T.Str, ptr @.str.val.2
  %t56 = load %T.Str, ptr @.str.val.1
  %t57 = extractvalue %T.Str %t55, 0
  %t58 = extractvalue %T.Str %t55, 1
  %t59 = extractvalue %T.Str %t56, 0
  %t60 = extractvalue %T.Str %t56, 1
  %t61 = add i64 %t58, %t60
  %t62 = call ptr @snake_str_concat(ptr %t57, i64 %t58, ptr %t59, i64 %t60)
  %t63 = insertvalue %T.Str undef, ptr %t62, 0
  %t64 = insertvalue %T.Str %t63, i64 %t61, 1
  %t65 = insertvalue %T.Str %t64, i1 true, 2
  %t66 = load i1, ptr %d11
  br i1 %t66, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d11
  %t67 = load %T.Str, ptr %l11
  call void @snake_drop_Str(%T.Str %t67)
  br label %drop_done17
drop_done17:
  store %T.Str %t65, ptr %l11
  store i1 true, ptr %d11
  %t68 = load %T.T_2_Int__Bool, ptr %l10
  %t69 = insertvalue %T.T_2_T_2_Int__Bool__Str undef, %T.T_2_Int__Bool %t68, 0
  %t70 = load %T.Str, ptr %l11
  store i1 false, ptr %d11
  %t71 = insertvalue %T.T_2_T_2_Int__Bool__Str %t69, %T.Str %t70, 1
  %t72 = load i1, ptr %d12
  br i1 %t72, label %drop18, label %drop_done19
drop18:
  store i1 false, ptr %d12
  %t73 = load %T.T_2_T_2_Int__Bool__Str, ptr %l12
  call void @snake_drop_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %t73)
  br label %drop_done19
drop_done19:
  store %T.T_2_T_2_Int__Bool__Str %t71, ptr %l12
  store i1 true, ptr %d12
  %t74 = load %T.T_2_T_2_Int__Bool__Str, ptr %l12
  store i1 false, ptr %d12
  %t75 = load i1, ptr %d3
  br i1 %t75, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d3
  %t76 = load %T.T_2_T_2_Int__Bool__Str, ptr %l3
  call void @snake_drop_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %t76)
  br label %drop_done21
drop_done21:
  store %T.T_2_T_2_Int__Bool__Str %t74, ptr %l3
  store i1 true, ptr %d3
  %t77 = load %T.T_2_T_2_Int__Bool__Str, ptr %l3
  %t78 = extractvalue %T.T_2_T_2_Int__Bool__Str %t77, 0
  %t79 = extractvalue %T.T_2_Int__Bool %t78, 0
  store i64 %t79, ptr %l13
  %t80 = load i64, ptr %l13
  call void @snake_print_int(i64 %t80)
  %t81 = load i1, ptr %d12
  br i1 %t81, label %drop22, label %drop_done23
drop22:
  store i1 false, ptr %d12
  %t82 = load %T.T_2_T_2_Int__Bool__Str, ptr %l12
  call void @snake_drop_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %t82)
  br label %drop_done23
drop_done23:
  %t83 = load i1, ptr %d11
  br i1 %t83, label %drop24, label %drop_done25
drop24:
  store i1 false, ptr %d11
  %t84 = load %T.Str, ptr %l11
  call void @snake_drop_Str(%T.Str %t84)
  br label %drop_done25
drop_done25:
  %t85 = load i1, ptr %d5
  br i1 %t85, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d5
  %t86 = load %T.T_2_Int__Str, ptr %l5
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t86)
  br label %drop_done27
drop_done27:
  %t87 = load i1, ptr %d4
  br i1 %t87, label %drop28, label %drop_done29
drop28:
  store i1 false, ptr %d4
  %t88 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t88)
  br label %drop_done29
drop_done29:
  %t89 = load i1, ptr %d3
  br i1 %t89, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d3
  %t90 = load %T.T_2_T_2_Int__Bool__Str, ptr %l3
  call void @snake_drop_T_2_T_2_Int__Bool__Str(%T.T_2_T_2_Int__Bool__Str %t90)
  br label %drop_done31
drop_done31:
  %t91 = load i1, ptr %d0
  br i1 %t91, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d0
  %t92 = load %T.T_2_Int__Str, ptr %l0
  call void @snake_drop_T_2_Int__Str(%T.T_2_Int__Str %t92)
  br label %drop_done33
drop_done33:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
