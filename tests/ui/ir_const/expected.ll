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

@.str.0 = private unnamed_addr constant [2 x i8] c"hi", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 2, i1 false }, align 8
@.str.1 = private unnamed_addr constant [1 x i8] c"!", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 1, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_const/input.snake:7:16: runtime error: integer overflow in `*`", align 1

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

define void @snake_fn_main() {
entry:
  %l0 = alloca i64
  %l1 = alloca %T.Str
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t0 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 6, i64 2)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 74)
  unreachable
ok1:
  store i64 %t1, ptr %l0
  %t3 = load i64, ptr %l0
  call void @snake_print_int(i64 %t3)
  call void @snake_print_int(i64 2)
  %t4 = zext i1 false to i8
  call void @snake_print_bool(i8 %t4)
  %t5 = load %T.Str, ptr @.str.val.0
  %t6 = load %T.Str, ptr @.str.val.1
  %t7 = extractvalue %T.Str %t5, 0
  %t8 = extractvalue %T.Str %t5, 1
  %t9 = extractvalue %T.Str %t6, 0
  %t10 = extractvalue %T.Str %t6, 1
  %t11 = add i64 %t8, %t10
  %t12 = call ptr @snake_str_concat(ptr %t7, i64 %t8, ptr %t9, i64 %t10)
  %t13 = insertvalue %T.Str undef, ptr %t12, 0
  %t14 = insertvalue %T.Str %t13, i64 %t11, 1
  %t15 = insertvalue %T.Str %t14, i1 true, 2
  %t16 = load i1, ptr %d1
  br i1 %t16, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d1
  %t17 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t17)
  br label %drop_done3
drop_done3:
  store %T.Str %t15, ptr %l1
  store i1 true, ptr %d1
  %t18 = load %T.Str, ptr %l1
  %t19 = extractvalue %T.Str %t18, 0
  %t20 = extractvalue %T.Str %t18, 1
  call void @snake_print(ptr %t19, i64 %t20)
  %t21 = load i1, ptr %d1
  br i1 %t21, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t22 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t22)
  br label %drop_done5
drop_done5:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
