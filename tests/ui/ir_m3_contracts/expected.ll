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

@.trap.0 = private unnamed_addr constant [106 x i8] c"tests/ui/ir_m3_contracts/input.snake:2:5: runtime error: requires clause `x >= 0` failed in function `inc`", align 1
@.trap.1 = private unnamed_addr constant [81 x i8] c"tests/ui/ir_m3_contracts/input.snake:4:14: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [81 x i8] c"tests/ui/ir_m3_contracts/input.snake:3:25: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [114 x i8] c"tests/ui/ir_m3_contracts/input.snake:3:5: runtime error: ensures clause `result == x + 1` failed in function `inc`", align 1


define i64 @snake_fn_inc(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i1
  %l7 = alloca i64
  %l8 = alloca i1
  store i64 %arg0, ptr %l0
  %t0 = load i64, ptr %l0
  %t1 = icmp sge i64 %t0, 0
  store i1 %t1, ptr %l2
  %t2 = load i1, ptr %l2
  br i1 %t2, label %check_ok0, label %check_fail1
check_fail1:
  call void @snake_abort(ptr @.trap.0, i64 106)
  unreachable
check_ok0:
  %t3 = load i64, ptr %l0
  %t4 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t3, i64 1)
  %t5 = extractvalue { i64, i1 } %t4, 0
  %t6 = extractvalue { i64, i1 } %t4, 1
  br i1 %t6, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 81)
  unreachable
ok3:
  store i64 %t5, ptr %l3
  %t7 = load i64, ptr %l3
  store i64 %t7, ptr %l4
  %t8 = load i64, ptr %l4
  store i64 %t8, ptr %l1
  %t9 = load i64, ptr %l0
  %t10 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t9, i64 1)
  %t11 = extractvalue { i64, i1 } %t10, 0
  %t12 = extractvalue { i64, i1 } %t10, 1
  br i1 %t12, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 81)
  unreachable
ok5:
  store i64 %t11, ptr %l5
  %t13 = load i64, ptr %l1
  %t14 = load i64, ptr %l5
  %t15 = icmp eq i64 %t13, %t14
  store i1 %t15, ptr %l6
  %t16 = load i1, ptr %l6
  br i1 %t16, label %check_ok6, label %check_fail7
check_fail7:
  call void @snake_abort(ptr @.trap.3, i64 114)
  unreachable
check_ok6:
  %t17 = load i64, ptr %l4
  ret i64 %t17
}
define void @snake_fn_main() {
entry:
  %l0 = alloca i64
  %t18 = call i64 @snake_fn_inc(i64 1)
  store i64 %t18, ptr %l0
  %t19 = load i64, ptr %l0
  call void @snake_print_int(i64 %t19)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
