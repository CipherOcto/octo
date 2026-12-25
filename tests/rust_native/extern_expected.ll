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

declare i64 @native_add(i64, i64)
declare zeroext i1 @native_not(i1 zeroext)
declare i64 @native_len(ptr, i64)

@.str.0 = private unnamed_addr constant [11 x i8] c"native rust", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 11, i1 false }, align 8


define void @snake_fn_main() {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i64
  %t0 = call i64 @native_add(i64 20, i64 22)
  store i64 %t0, ptr %l1
  %t1 = load i64, ptr %l1
  store i64 %t1, ptr %l0
  %t2 = load i64, ptr %l0
  call void @snake_print_int(i64 %t2)
  %t3 = call zeroext i1 @native_not(i1 zeroext false)
  store i1 %t3, ptr %l2
  %t4 = load i1, ptr %l2
  %t5 = zext i1 %t4 to i8
  call void @snake_print_bool(i8 %t5)
  %t6 = load %T.Str, ptr @.str.val.0
  %t7 = extractvalue %T.Str %t6, 0
  %t8 = extractvalue %T.Str %t6, 1
  %t9 = call i64 @native_len(ptr %t7, i64 %t8)
  store i64 %t9, ptr %l3
  %t10 = load i64, ptr %l3
  call void @snake_print_int(i64 %t10)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
