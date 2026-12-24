; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%Str = type { ptr, i64 }

declare void @snake_print(ptr, i64)
declare void @snake_print_int(i64)
declare void @snake_print_bool(i8)
declare ptr @snake_str_concat(ptr, i64, ptr, i64)
declare i8 @snake_str_eq(ptr, i64, ptr, i64)
declare void @snake_abort(ptr, i64) noreturn
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)

@.str.0 = private unnamed_addr constant [5 x i8] c"hello", align 1
@.str.val.0 = private unnamed_addr constant %Str { ptr @.str.0, i64 5 }, align 8
define i32 @main() {
entry:
  call void @snake_print(ptr @.str.0, i64 5)
  ret i32 0
}
