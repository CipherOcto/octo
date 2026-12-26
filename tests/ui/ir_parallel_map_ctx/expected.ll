; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.L_Int = type { ptr, i64 }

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
declare ptr @snake_parallel_map_ctx(ptr, i64, i64)

@.trap.0 = private unnamed_addr constant [85 x i8] c"tests/ui/ir_parallel_map_ctx/input.snake:2:14: runtime error: integer overflow in `*`", align 1
@.trap.1 = private unnamed_addr constant [93 x i8] c"tests/ui/ir_parallel_map_ctx/input.snake:5:21: runtime error: parallel_map count out of range", align 1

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

define i64 @snake_fn_scale(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t0 = load i64, ptr %l0
  %t1 = load i64, ptr %l1
  %t2 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t0, i64 %t1)
  %t3 = extractvalue { i64, i1 } %t2, 0
  %t4 = extractvalue { i64, i1 } %t2, 1
  br i1 %t4, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 85)
  unreachable
ok1:
  store i64 %t3, ptr %l2
  %t5 = load i64, ptr %l2
  store i64 %t5, ptr %l3
  %t6 = load i64, ptr %l3
  ret i64 %t6
}
define void @snake_fn_main() {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t7 = icmp ult i64 4, 1152921504606846976
  br i1 %t7, label %parallel_ok3, label %parallel_trap2
parallel_trap2:
  call void @snake_abort(ptr @.trap.1, i64 93)
  unreachable
parallel_ok3:
  %t8 = call ptr @snake_parallel_map_ctx(ptr @snake_fn_scale, i64 4, i64 10)
  %t9 = insertvalue %T.L_Int undef, ptr %t8, 0
  %t10 = insertvalue %T.L_Int %t9, i64 4, 1
  %t11 = load i1, ptr %d1
  br i1 %t11, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t12 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t12)
  br label %drop_done5
drop_done5:
  store %T.L_Int %t10, ptr %l1
  store i1 true, ptr %d1
  %t13 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t14 = load i1, ptr %d0
  br i1 %t14, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d0
  %t15 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t15)
  br label %drop_done7
drop_done7:
  store %T.L_Int %t13, ptr %l0
  store i1 true, ptr %d0
  %t16 = load %T.L_Int, ptr %l0
  %t17 = extractvalue %T.L_Int %t16, 1
  store i64 %t17, ptr %l2
  %t18 = load i64, ptr %l2
  call void @snake_print_int(i64 %t18)
  %t19 = load i1, ptr %d1
  br i1 %t19, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t20 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t20)
  br label %drop_done9
drop_done9:
  %t21 = load i1, ptr %d0
  br i1 %t21, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t22 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t22)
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
