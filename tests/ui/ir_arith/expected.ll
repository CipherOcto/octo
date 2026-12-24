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

@.trap.0 = private unnamed_addr constant [74 x i8] c"tests/ui/ir_arith/input.snake:2:11: runtime error: integer overflow in `+`", align 1
define i32 @main() {
entry:
  %l0 = alloca i64
  %t0 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 1, i64 2)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 74)
  unreachable
ok1:
  store i64 %t1, ptr %l0
  %t3 = load i64, ptr %l0
  %t4 = icmp slt i64 %t3, 5
  br i1 %t4, label %if_then2, label %if_else3
if_then2:
  %t5 = load i64, ptr %l0
  call void @snake_print_int(i64 %t5)
  br label %if_end4
if_else3:
  br label %if_end4
if_end4:
  ret i32 0
}
