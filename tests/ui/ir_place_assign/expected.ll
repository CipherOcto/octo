; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.L_Int = type { ptr, i64 }
%T.S_Point = type { i64, i64 }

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

@.trap.0 = private unnamed_addr constant [81 x i8] c"tests/ui/ir_place_assign/input.snake:9:7: runtime error: list index out of bounds", align 1
@.trap.1 = private unnamed_addr constant [83 x i8] c"tests/ui/ir_place_assign/input.snake:10:13: runtime error: list index out of bounds", align 1

define void @snake_drop_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define %T.L_Int @snake_clone_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  %h1 = extractvalue %T.L_Int %v, 1
  %h2 = getelementptr i64, ptr null, i64 %h1
  %h3 = ptrtoint ptr %h2 to i64
  %h4 = call ptr @snake_alloc(i64 %h3)
  %h5 = alloca i64
  store i64 0, ptr %h5
  br label %loop0
loop0:
  %h6 = load i64, ptr %h5
  %h7 = icmp slt i64 %h6, %h1
  br i1 %h7, label %body1, label %done2
body1:
  %h8 = getelementptr i64, ptr %h0, i64 %h6
  %h9 = load i64, ptr %h8
  %h10 = getelementptr i64, ptr %h4, i64 %h6
  store i64 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Int undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Int %h12, i64 %h1, 1
  ret %T.L_Int %h13
}

define void @snake_fn_main() {
entry:
  %l0 = alloca %T.S_Point
  %l1 = alloca %T.L_Int
  %l2 = alloca %T.S_Point
  %l3 = alloca %T.L_Int
  %l4 = alloca i64
  %l5 = alloca i64
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t0 = insertvalue %T.S_Point undef, i64 1, 0
  %t1 = insertvalue %T.S_Point %t0, i64 2, 1
  store %T.S_Point %t1, ptr %l2
  %t2 = load %T.S_Point, ptr %l2
  store %T.S_Point %t2, ptr %l0
  %t3 = getelementptr %T.S_Point, ptr %l0, i32 0, i32 0
  store i64 5, ptr %t3
  %t4 = getelementptr i64, ptr null, i64 2
  %t5 = ptrtoint ptr %t4 to i64
  %t6 = call ptr @snake_alloc(i64 %t5)
  %t7 = getelementptr i64, ptr %t6, i64 0
  store i64 1, ptr %t7
  %t8 = getelementptr i64, ptr %t6, i64 1
  store i64 2, ptr %t8
  %t9 = insertvalue %T.L_Int undef, ptr %t6, 0
  %t10 = insertvalue %T.L_Int %t9, i64 2, 1
  %t11 = load i1, ptr %d3
  br i1 %t11, label %drop0, label %drop_done1
drop0:
  store i1 false, ptr %d3
  %t12 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t12)
  br label %drop_done1
drop_done1:
  store %T.L_Int %t10, ptr %l3
  store i1 true, ptr %d3
  %t13 = load %T.L_Int, ptr %l3
  store i1 false, ptr %d3
  %t14 = load i1, ptr %d1
  br i1 %t14, label %drop2, label %drop_done3
drop2:
  store i1 false, ptr %d1
  %t15 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t15)
  br label %drop_done3
drop_done3:
  store %T.L_Int %t13, ptr %l1
  store i1 true, ptr %d1
  %t16 = load %T.S_Point, ptr %l0
  %t17 = extractvalue %T.S_Point %t16, 0
  store i64 %t17, ptr %l4
  %t18 = load i64, ptr %l4
  %t19 = load %T.L_Int, ptr %l1
  %t20 = extractvalue %T.L_Int %t19, 0
  %t21 = extractvalue %T.L_Int %t19, 1
  %t22 = icmp ult i64 1, %t21
  br i1 %t22, label %bounds_ok5, label %bounds_trap4
bounds_trap4:
  call void @snake_abort(ptr @.trap.0, i64 81)
  unreachable
bounds_ok5:
  %t23 = getelementptr i64, ptr %t20, i64 1
  store i64 %t18, ptr %t23
  %t24 = load %T.L_Int, ptr %l1
  %t25 = extractvalue %T.L_Int %t24, 0
  %t26 = extractvalue %T.L_Int %t24, 1
  %t27 = icmp ult i64 1, %t26
  br i1 %t27, label %bounds_ok7, label %bounds_trap6
bounds_trap6:
  call void @snake_abort(ptr @.trap.1, i64 83)
  unreachable
bounds_ok7:
  %t28 = getelementptr i64, ptr %t25, i64 1
  %t29 = load i64, ptr %t28
  store i64 %t29, ptr %l5
  %t30 = load i64, ptr %l5
  call void @snake_print_int(i64 %t30)
  %t31 = load i1, ptr %d3
  br i1 %t31, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d3
  %t32 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t32)
  br label %drop_done9
drop_done9:
  %t33 = load i1, ptr %d1
  br i1 %t33, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d1
  %t34 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t34)
  br label %drop_done11
drop_done11:
  ret void
}

define i32 @main() {
entry:
  call void @snake_fn_main()
  call void @snake_runtime_finish()
  ret i32 0
}
