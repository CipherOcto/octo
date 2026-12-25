; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.P_E_Shape_0 = type { i64 }
%T.P_E_Shape_1 = type {  }
%T.E_Shape = type { i64, %T.P_E_Shape_0, %T.P_E_Shape_1 }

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

@.trap.0 = private unnamed_addr constant [81 x i8] c"tests/ui/ir_enum_methods/input.snake:8:22: runtime error: integer overflow in `*`", align 1


define i64 @snake_fn_Shape.area(ptr %arg0) {
entry:
  %l0 = alloca ptr
  %l1 = alloca i64
  %l2 = alloca %T.E_Shape
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  store ptr %arg0, ptr %l0
  %t0 = load ptr, ptr %l0
  %t1 = load %T.E_Shape, ptr %t0
  store %T.E_Shape %t1, ptr %l2
  %t2 = load %T.E_Shape, ptr %l2
  %t3 = extractvalue %T.E_Shape %t2, 0
  %t4 = icmp eq i64 %t3, 0
  br i1 %t4, label %match_arm1, label %match_next2
match_arm1:
  %t5 = extractvalue %T.E_Shape %t2, 1
  %t6 = extractvalue %T.P_E_Shape_0 %t5, 0
  store i64 %t6, ptr %l1
  %t7 = load i64, ptr %l1
  %t8 = load i64, ptr %l1
  %t9 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t7, i64 %t8)
  %t10 = extractvalue { i64, i1 } %t9, 0
  %t11 = extractvalue { i64, i1 } %t9, 1
  br i1 %t11, label %trap3, label %ok4
trap3:
  call void @snake_abort(ptr @.trap.0, i64 81)
  unreachable
ok4:
  store i64 %t10, ptr %l3
  %t12 = load i64, ptr %l3
  store i64 %t12, ptr %l4
  %t13 = load i64, ptr %l4
  ret i64 %t13
match_next2:
  br label %match_arm5
match_arm5:
  store i64 0, ptr %l5
  %t14 = load i64, ptr %l5
  ret i64 %t14
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.E_Shape
  %l1 = alloca %T.E_Shape
  %l2 = alloca i64
  %t15 = insertvalue %T.P_E_Shape_0 undef, i64 3, 0
  %t16 = insertvalue %T.E_Shape undef, i64 0, 0
  %t17 = insertvalue %T.E_Shape %t16, %T.P_E_Shape_0 %t15, 1
  store %T.E_Shape %t17, ptr %l1
  %t18 = load %T.E_Shape, ptr %l1
  store %T.E_Shape %t18, ptr %l0
  %t19 = call i64 @snake_fn_Shape.area(ptr %l0)
  store i64 %t19, ptr %l2
  %t20 = load i64, ptr %l2
  call void @snake_print_int(i64 %t20)
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
