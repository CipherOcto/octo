; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.S_Gate = type { i1 }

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


define i1 @snake_fn_Gate.op_rand(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  store i1 false, ptr %l2
  %t0 = load i1, ptr %l1
  br i1 %t0, label %if_then0, label %if_else1
if_then0:
  %t1 = load ptr, ptr %l0
  %t2 = load %T.S_Gate, ptr %t1
  %t3 = extractvalue %T.S_Gate %t2, 0
  store i1 %t3, ptr %l3
  %t4 = load i1, ptr %l3
  store i1 %t4, ptr %l2
  br label %if_end2
if_else1:
  br label %if_end2
if_end2:
  %t5 = load i1, ptr %l2
  store i1 %t5, ptr %l4
  %t6 = load i1, ptr %l4
  ret i1 %t6
}
define i1 @snake_fn_Gate.op_ror(ptr %arg0, i1 %arg1) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  store ptr %arg0, ptr %l0
  store i1 %arg1, ptr %l1
  store i1 true, ptr %l2
  %t7 = load i1, ptr %l1
  br i1 %t7, label %if_then3, label %if_else4
if_then3:
  br label %if_end5
if_else4:
  %t8 = load ptr, ptr %l0
  %t9 = load %T.S_Gate, ptr %t8
  %t10 = extractvalue %T.S_Gate %t9, 0
  store i1 %t10, ptr %l3
  %t11 = load i1, ptr %l3
  store i1 %t11, ptr %l2
  br label %if_end5
if_end5:
  %t12 = load i1, ptr %l2
  store i1 %t12, ptr %l4
  %t13 = load i1, ptr %l4
  ret i1 %t13
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Gate
  %l1 = alloca %T.S_Gate
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  %l5 = alloca i1
  %t14 = insertvalue %T.S_Gate undef, i1 true, 0
  store %T.S_Gate %t14, ptr %l1
  %t15 = load %T.S_Gate, ptr %l1
  store %T.S_Gate %t15, ptr %l0
  store i1 false, ptr %l2
  store i1 true, ptr %l3
  %t16 = load i1, ptr %l3
  br i1 %t16, label %if_then6, label %if_else7
if_then6:
  %t17 = load i1, ptr %l3
  %t18 = call i1 @snake_fn_Gate.op_rand(ptr %l0, i1 %t17)
  store i1 %t18, ptr %l2
  br label %if_end8
if_else7:
  br label %if_end8
if_end8:
  %t19 = load i1, ptr %l2
  %t20 = zext i1 %t19 to i8
  call void @snake_print_bool(i8 %t20)
  store i1 true, ptr %l4
  store i1 false, ptr %l5
  %t21 = load i1, ptr %l5
  br i1 %t21, label %if_then9, label %if_else10
if_then9:
  br label %if_end11
if_else10:
  %t22 = load i1, ptr %l5
  %t23 = call i1 @snake_fn_Gate.op_ror(ptr %l0, i1 %t22)
  store i1 %t23, ptr %l4
  br label %if_end11
if_end11:
  %t24 = load i1, ptr %l4
  %t25 = zext i1 %t24 to i8
  call void @snake_print_bool(i8 %t25)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
