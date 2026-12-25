; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }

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

declare i64 @rs_add(i64, i64)
declare zeroext i1 @rs_not(i1 zeroext)
declare %T.CStr @rs_greet(%T.CStr)

@.str.0 = private unnamed_addr constant [5 x i8] c"snake", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 5, i1 false }, align 8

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
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca %T.Str
  %d4 = alloca i1
  store i1 false, ptr %d4
  %t0 = call i64 @rs_add(i64 2, i64 3)
  store i64 %t0, ptr %l1
  %t1 = load i64, ptr %l1
  store i64 %t1, ptr %l0
  %t2 = load i64, ptr %l0
  %t3 = icmp eq i64 %t2, 5
  store i1 %t3, ptr %l2
  %t4 = load i1, ptr %l2
  %t5 = call zeroext i1 @rs_not(i1 zeroext %t4)
  store i1 %t5, ptr %l3
  %t6 = load i1, ptr %l3
  %t7 = zext i1 %t6 to i8
  call void @snake_print_bool(i8 %t7)
  %t8 = load %T.Str, ptr @.str.val.0
  %t9 = extractvalue %T.Str %t8, 0
  %t10 = extractvalue %T.Str %t8, 1
  %t11 = insertvalue %T.CStr undef, ptr %t9, 0
  %t12 = insertvalue %T.CStr %t11, i64 %t10, 1
  %t13 = call %T.CStr @rs_greet(%T.CStr %t12)
  %t14 = extractvalue %T.CStr %t13, 0
  %t15 = extractvalue %T.CStr %t13, 1
  %t16 = insertvalue %T.Str undef, ptr %t14, 0
  %t17 = insertvalue %T.Str %t16, i64 %t15, 1
  %t18 = insertvalue %T.Str %t17, i1 true, 2
  %t19 = load i1, ptr %d4
  br i1 %t19, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d4
  %t20 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t20)
  br label %drop_done1
drop_done1:
  store %T.Str %t18, ptr %l4
  store i1 true, ptr %d4
  %t21 = load %T.Str, ptr %l4
  %t22 = extractvalue %T.Str %t21, 0
  %t23 = extractvalue %T.Str %t21, 1
  call void @snake_print(ptr %t22, i64 %t23)
  %t24 = load i1, ptr %d4
  br i1 %t24, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d4
  %t25 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t25)
  br label %drop_done3
drop_done3:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
