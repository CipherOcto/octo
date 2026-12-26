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

@.trap.0 = private unnamed_addr constant [94 x i8] c"tests/ui/ir_vector_lane_assign/input.snake:4:6: runtime error: vector lane index out of bounds", align 1
@.trap.1 = private unnamed_addr constant [94 x i8] c"tests/ui/ir_vector_lane_assign/input.snake:5:6: runtime error: vector lane index out of bounds", align 1
@.trap.2 = private unnamed_addr constant [87 x i8] c"tests/ui/ir_vector_lane_assign/input.snake:5:10: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [95 x i8] c"tests/ui/ir_vector_lane_assign/input.snake:6:12: runtime error: vector lane index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [95 x i8] c"tests/ui/ir_vector_lane_assign/input.snake:7:12: runtime error: vector lane index out of bounds", align 1


define void @snake_fn_main() {
entry:
  %l0 = alloca <4 x i64>
  %l1 = alloca i64
  %l2 = alloca <4 x i64>
  %l3 = alloca i64
  %l4 = alloca i64
  %t0 = insertelement <4 x i64> undef, i64 1, i32 0
  %t1 = insertelement <4 x i64> %t0, i64 2, i32 1
  %t2 = insertelement <4 x i64> %t1, i64 3, i32 2
  %t3 = insertelement <4 x i64> %t2, i64 4, i32 3
  store <4 x i64> %t3, ptr %l2
  %t4 = load <4 x i64>, ptr %l2
  store <4 x i64> %t4, ptr %l0
  store i64 1, ptr %l1
  %t5 = load <4 x i64>, ptr %l0
  %t6 = load i64, ptr %l1
  %t7 = icmp ult i64 %t6, 4
  br i1 %t7, label %lane_ok1, label %lane_trap0
lane_trap0:
  call void @snake_abort(ptr @.trap.0, i64 94)
  unreachable
lane_ok1:
  %t8 = trunc i64 %t6 to i32
  %t9 = insertelement <4 x i64> %t5, i64 7, i32 %t8
  store <4 x i64> %t9, ptr %l0
  %t10 = load <4 x i64>, ptr %l0
  %t11 = icmp ult i64 2, 4
  br i1 %t11, label %lane_ok3, label %lane_trap2
lane_trap2:
  call void @snake_abort(ptr @.trap.1, i64 94)
  unreachable
lane_ok3:
  %t12 = trunc i64 2 to i32
  %t13 = extractelement <4 x i64> %t10, i32 %t12
  %t14 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t13, i64 5)
  %t15 = extractvalue { i64, i1 } %t14, 0
  %t16 = extractvalue { i64, i1 } %t14, 1
  br i1 %t16, label %trap4, label %ok5
trap4:
  call void @snake_abort(ptr @.trap.2, i64 87)
  unreachable
ok5:
  %t17 = insertelement <4 x i64> %t10, i64 %t15, i32 %t12
  store <4 x i64> %t17, ptr %l0
  %t18 = load <4 x i64>, ptr %l0
  %t19 = icmp ult i64 1, 4
  br i1 %t19, label %lane_ok7, label %lane_trap6
lane_trap6:
  call void @snake_abort(ptr @.trap.3, i64 95)
  unreachable
lane_ok7:
  %t20 = trunc i64 1 to i32
  %t21 = extractelement <4 x i64> %t18, i32 %t20
  store i64 %t21, ptr %l3
  %t22 = load i64, ptr %l3
  call void @snake_print_int(i64 %t22)
  %t23 = load <4 x i64>, ptr %l0
  %t24 = icmp ult i64 2, 4
  br i1 %t24, label %lane_ok9, label %lane_trap8
lane_trap8:
  call void @snake_abort(ptr @.trap.4, i64 95)
  unreachable
lane_ok9:
  %t25 = trunc i64 2 to i32
  %t26 = extractelement <4 x i64> %t23, i32 %t25
  store i64 %t26, ptr %l4
  %t27 = load i64, ptr %l4
  call void @snake_print_int(i64 %t27)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
