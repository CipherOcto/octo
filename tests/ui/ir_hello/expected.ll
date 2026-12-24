; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

declare void @snake_print(ptr, i64)
declare void @snake_abort(ptr, i64) noreturn

@.str.0 = private unnamed_addr constant [5 x i8] c"hello", align 1

define i32 @main() {
entry:
  call void @snake_print(ptr @.str.0, i64 5)
  ret i32 0
}
