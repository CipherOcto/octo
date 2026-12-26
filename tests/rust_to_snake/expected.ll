; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
%T.COptionList = type { i64, %T.CList }
%T.L_Int = type { ptr, i64 }
%T.L_L_Int = type { ptr, i64 }
%T.L_L_Str = type { ptr, i64 }
%T.L_Str = type { ptr, i64 }
%T.P_O_Bool_0 = type { i1 }
%T.P_O_Bool_1 = type {}
%T.O_Bool = type { i64, %T.P_O_Bool_0, %T.P_O_Bool_1 }
%T.P_O_Int_0 = type { i64 }
%T.P_O_Int_1 = type {}
%T.O_Int = type { i64, %T.P_O_Int_0, %T.P_O_Int_1 }
%T.P_O_L_Int_0 = type { %T.L_Int }
%T.P_O_L_Int_1 = type {}
%T.O_L_Int = type { i64, %T.P_O_L_Int_0, %T.P_O_L_Int_1 }
%T.P_O_L_Str_0 = type { %T.L_Str }
%T.P_O_L_Str_1 = type {}
%T.O_L_Str = type { i64, %T.P_O_L_Str_0, %T.P_O_L_Str_1 }
%T.P_O_Str_0 = type { %T.Str }
%T.P_O_Str_1 = type {}
%T.O_Str = type { i64, %T.P_O_Str_0, %T.P_O_Str_1 }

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

@.str.0 = private unnamed_addr constant [6 x i8] c"hello ", align 1
@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 6, i1 false }, align 8
@.str.1 = private unnamed_addr constant [7 x i8] c"literal", align 1
@.str.val.1 = private unnamed_addr constant %T.Str { ptr @.str.1, i64 7, i1 false }, align 8
@.str.2 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1
@.str.val.2 = private unnamed_addr constant %T.Str { ptr @.str.2, i64 0, i1 false }, align 8
@.str.3 = private unnamed_addr constant [1 x i8] c"|", align 1
@.str.val.3 = private unnamed_addr constant %T.Str { ptr @.str.3, i64 1, i1 false }, align 8
@.str.4 = private unnamed_addr constant [1 x i8] c"!", align 1
@.str.val.4 = private unnamed_addr constant %T.Str { ptr @.str.4, i64 1, i1 false }, align 8
@.str.5 = private unnamed_addr constant [3 x i8] c"lit", align 1
@.str.val.5 = private unnamed_addr constant %T.Str { ptr @.str.5, i64 3, i1 false }, align 8
@.str.6 = private unnamed_addr constant [1 x i8] c"a", align 1
@.str.val.6 = private unnamed_addr constant %T.Str { ptr @.str.6, i64 1, i1 false }, align 8
@.str.7 = private unnamed_addr constant [1 x i8] c"b", align 1
@.str.val.7 = private unnamed_addr constant %T.Str { ptr @.str.7, i64 1, i1 false }, align 8
@.str.8 = private unnamed_addr constant [1 x i8] c"c", align 1
@.str.val.8 = private unnamed_addr constant %T.Str { ptr @.str.8, i64 1, i1 false }, align 8
@.str.9 = private unnamed_addr constant [1 x i8] c"[", align 1
@.str.val.9 = private unnamed_addr constant %T.Str { ptr @.str.9, i64 1, i1 false }, align 8
@.str.10 = private unnamed_addr constant [1 x i8] c"]", align 1
@.str.val.10 = private unnamed_addr constant %T.Str { ptr @.str.10, i64 1, i1 false }, align 8
@.str.11 = private unnamed_addr constant [4 x i8] c"none", align 1
@.str.val.11 = private unnamed_addr constant %T.Str { ptr @.str.11, i64 4, i1 false }, align 8

@.trap.0 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [72 x i8] c"tests/rust_to_snake/a.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:16:23: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:15: runtime error: list index out of bounds", align 1
@.trap.4 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:19: runtime error: integer overflow in `*`", align 1
@.trap.5 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:20:26: runtime error: list index out of bounds", align 1
@.trap.6 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:20:30: runtime error: integer overflow in `*`", align 1
@.trap.7 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:27:18: runtime error: list index out of bounds", align 1
@.trap.8 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:51:17: runtime error: list index out of bounds", align 1
@.trap.9 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:53:23: runtime error: list index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [73 x i8] c"tests/rust_to_snake/a.snake:59:27: runtime error: integer overflow in `+`", align 1
@.trap.11 = private unnamed_addr constant [79 x i8] c"tests/rust_to_snake/a.snake:75:20: runtime error: integer overflow in unary `-`", align 1
@.trap.12 = private unnamed_addr constant [79 x i8] c"tests/rust_to_snake/a.snake:92:20: runtime error: integer overflow in unary `-`", align 1
@.trap.13 = private unnamed_addr constant [75 x i8] c"tests/rust_to_snake/a.snake:108:26: runtime error: list index out of bounds", align 1

define internal void @snake_drop_L_Int(%T.L_Int %v) {
entry:
  %h0 = extractvalue %T.L_Int %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Int @snake_clone_L_Int(%T.L_Int %v) {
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
define internal void @snake_drop_L_L_Int(%T.L_L_Int %v) {
entry:
  %h0 = extractvalue %T.L_L_Int %v, 0
  %h1 = extractvalue %T.L_L_Int %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.L_Int, ptr %h0, i64 %h3
  %h6 = load %T.L_Int, ptr %h5
  call void @snake_drop_L_Int(%T.L_Int %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_L_Int @snake_clone_L_L_Int(%T.L_L_Int %v) {
entry:
  %h0 = extractvalue %T.L_L_Int %v, 0
  %h1 = extractvalue %T.L_L_Int %v, 1
  %h2 = getelementptr %T.L_Int, ptr null, i64 %h1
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
  %h8 = getelementptr %T.L_Int, ptr %h0, i64 %h6
  %h9 = load %T.L_Int, ptr %h8
  %h10 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %h9)
  %h11 = getelementptr %T.L_Int, ptr %h4, i64 %h6
  store %T.L_Int %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_L_Int undef, ptr %h4, 0
  %h14 = insertvalue %T.L_L_Int %h13, i64 %h1, 1
  ret %T.L_L_Int %h14
}
define internal void @snake_drop_L_L_Str(%T.L_L_Str %v) {
entry:
  %h0 = extractvalue %T.L_L_Str %v, 0
  %h1 = extractvalue %T.L_L_Str %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.L_Str, ptr %h0, i64 %h3
  %h6 = load %T.L_Str, ptr %h5
  call void @snake_drop_L_Str(%T.L_Str %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_L_Str @snake_clone_L_L_Str(%T.L_L_Str %v) {
entry:
  %h0 = extractvalue %T.L_L_Str %v, 0
  %h1 = extractvalue %T.L_L_Str %v, 1
  %h2 = getelementptr %T.L_Str, ptr null, i64 %h1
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
  %h8 = getelementptr %T.L_Str, ptr %h0, i64 %h6
  %h9 = load %T.L_Str, ptr %h8
  %h10 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %h9)
  %h11 = getelementptr %T.L_Str, ptr %h4, i64 %h6
  store %T.L_Str %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_L_Str undef, ptr %h4, 0
  %h14 = insertvalue %T.L_L_Str %h13, i64 %h1, 1
  ret %T.L_L_Str %h14
}
define internal void @snake_drop_L_Str(%T.L_Str %v) {
entry:
  %h0 = extractvalue %T.L_Str %v, 0
  %h1 = extractvalue %T.L_Str %v, 1
  %h2 = alloca i64
  store i64 0, ptr %h2
  br label %loop0
loop0:
  %h3 = load i64, ptr %h2
  %h4 = icmp slt i64 %h3, %h1
  br i1 %h4, label %body1, label %done2
body1:
  %h5 = getelementptr %T.Str, ptr %h0, i64 %h3
  %h6 = load %T.Str, ptr %h5
  call void @snake_drop_Str(%T.Str %h6)
  %h7 = add i64 %h3, 1
  store i64 %h7, ptr %h2
  br label %loop0
done2:
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Str @snake_clone_L_Str(%T.L_Str %v) {
entry:
  %h0 = extractvalue %T.L_Str %v, 0
  %h1 = extractvalue %T.L_Str %v, 1
  %h2 = getelementptr %T.Str, ptr null, i64 %h1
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
  %h8 = getelementptr %T.Str, ptr %h0, i64 %h6
  %h9 = load %T.Str, ptr %h8
  %h10 = call %T.Str @snake_clone_Str(%T.Str %h9)
  %h11 = getelementptr %T.Str, ptr %h4, i64 %h6
  store %T.Str %h10, ptr %h11
  %h12 = add i64 %h6, 1
  store i64 %h12, ptr %h5
  br label %loop0
done2:
  %h13 = insertvalue %T.L_Str undef, ptr %h4, 0
  %h14 = insertvalue %T.L_Str %h13, i64 %h1, 1
  ret %T.L_Str %h14
}
define internal void @snake_drop_O_L_Int(%T.O_L_Int %v) {
entry:
  %h0 = extractvalue %T.O_L_Int %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.O_L_Int %v, 1
  %h3 = extractvalue %T.P_O_L_Int_0 %h2, 0
  call void @snake_drop_L_Int(%T.L_Int %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.O_L_Int %v, 2
  br label %done0
done0:
  ret void
}
define internal %T.O_L_Int @snake_clone_O_L_Int(%T.O_L_Int %v) {
entry:
  %h0 = alloca %T.O_L_Int
  %h1 = extractvalue %T.O_L_Int %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.O_L_Int %v, 1
  %h4 = extractvalue %T.P_O_L_Int_0 %h3, 0
  %h5 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %h4)
  %h6 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %h5, 0
  %h7 = insertvalue %T.O_L_Int undef, i64 0, 0
  %h8 = insertvalue %T.O_L_Int %h7, %T.P_O_L_Int_0 %h6, 1
  store %T.O_L_Int %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = insertvalue %T.O_L_Int undef, i64 1, 0
  store %T.O_L_Int %h9, ptr %h0
  br label %done0
done0:
  %h10 = load %T.O_L_Int, ptr %h0
  ret %T.O_L_Int %h10
}
define internal void @snake_drop_O_L_Str(%T.O_L_Str %v) {
entry:
  %h0 = extractvalue %T.O_L_Str %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.O_L_Str %v, 1
  %h3 = extractvalue %T.P_O_L_Str_0 %h2, 0
  call void @snake_drop_L_Str(%T.L_Str %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.O_L_Str %v, 2
  br label %done0
done0:
  ret void
}
define internal %T.O_L_Str @snake_clone_O_L_Str(%T.O_L_Str %v) {
entry:
  %h0 = alloca %T.O_L_Str
  %h1 = extractvalue %T.O_L_Str %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.O_L_Str %v, 1
  %h4 = extractvalue %T.P_O_L_Str_0 %h3, 0
  %h5 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %h4)
  %h6 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %h5, 0
  %h7 = insertvalue %T.O_L_Str undef, i64 0, 0
  %h8 = insertvalue %T.O_L_Str %h7, %T.P_O_L_Str_0 %h6, 1
  store %T.O_L_Str %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = insertvalue %T.O_L_Str undef, i64 1, 0
  store %T.O_L_Str %h9, ptr %h0
  br label %done0
done0:
  %h10 = load %T.O_L_Str, ptr %h0
  ret %T.O_L_Str %h10
}
define internal void @snake_drop_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 2
  br i1 %h0, label %owned0, label %done1
owned0:
  %h1 = extractvalue %T.Str %v, 0
  call void @snake_free(ptr %h1)
  br label %done1
done1:
  ret void
}
define internal %T.Str @snake_clone_Str(%T.Str %v) {
entry:
  %h0 = extractvalue %T.Str %v, 0
  %h1 = extractvalue %T.Str %v, 1
  %h2 = call ptr @snake_str_clone(ptr %h0, i64 %h1)
  %h3 = insertvalue %T.Str undef, ptr %h2, 0
  %h4 = insertvalue %T.Str %h3, i64 %h1, 1
  %h5 = insertvalue %T.Str %h4, i1 true, 2
  ret %T.Str %h5
}
define internal void @snake_drop_O_Str(%T.O_Str %v) {
entry:
  %h0 = extractvalue %T.O_Str %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.O_Str %v, 1
  %h3 = extractvalue %T.P_O_Str_0 %h2, 0
  call void @snake_drop_Str(%T.Str %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.O_Str %v, 2
  br label %done0
done0:
  ret void
}
define internal %T.O_Str @snake_clone_O_Str(%T.O_Str %v) {
entry:
  %h0 = alloca %T.O_Str
  %h1 = extractvalue %T.O_Str %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.O_Str %v, 1
  %h4 = extractvalue %T.P_O_Str_0 %h3, 0
  %h5 = call %T.Str @snake_clone_Str(%T.Str %h4)
  %h6 = insertvalue %T.P_O_Str_0 undef, %T.Str %h5, 0
  %h7 = insertvalue %T.O_Str undef, i64 0, 0
  %h8 = insertvalue %T.O_Str %h7, %T.P_O_Str_0 %h6, 1
  store %T.O_Str %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = insertvalue %T.O_Str undef, i64 1, 0
  store %T.O_Str %h9, ptr %h0
  br label %done0
done0:
  %h10 = load %T.O_Str, ptr %h0
  ret %T.O_Str %h10
}

define internal i64 @snake_fn_helper(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t0 = load i64, ptr %l0
  %t1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t0, i64 1)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %trap0, label %ok1
trap0:
  call void @snake_abort(ptr @.trap.0, i64 72)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_lib_a_add(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  store i64 %arg0, ptr %l0
  %t6 = load i64, ptr %l0
  %t7 = call i64 @snake_fn_helper(i64 %t6)
  store i64 %t7, ptr %l1
  %t8 = load i64, ptr %l1
  %t9 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 10)
  %t10 = extractvalue { i64, i1 } %t9, 0
  %t11 = extractvalue { i64, i1 } %t9, 1
  br i1 %t11, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 72)
  unreachable
ok3:
  store i64 %t10, ptr %l2
  %t12 = load i64, ptr %l2
  store i64 %t12, ptr %l3
  %t13 = load i64, ptr %l3
  ret i64 %t13
}
define internal %T.Str @snake_fn_lib_a_greet(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t14 = load %T.Str, ptr @.str.val.0
  %t15 = load %T.Str, ptr %l0
  %t16 = extractvalue %T.Str %t14, 0
  %t17 = extractvalue %T.Str %t14, 1
  %t18 = extractvalue %T.Str %t15, 0
  %t19 = extractvalue %T.Str %t15, 1
  %t20 = add i64 %t17, %t19
  %t21 = call ptr @snake_str_concat(ptr %t16, i64 %t17, ptr %t18, i64 %t19)
  %t22 = insertvalue %T.Str undef, ptr %t21, 0
  %t23 = insertvalue %T.Str %t22, i64 %t20, 1
  %t24 = insertvalue %T.Str %t23, i1 true, 2
  %t25 = load i1, ptr %d1
  br i1 %t25, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t26 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t26)
  br label %drop_done5
drop_done5:
  store %T.Str %t24, ptr %l1
  store i1 true, ptr %d1
  %t27 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t28 = load i1, ptr %d2
  br i1 %t28, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t29 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t29)
  br label %drop_done7
drop_done7:
  store %T.Str %t27, ptr %l2
  store i1 true, ptr %d2
  %t30 = load i1, ptr %d1
  br i1 %t30, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t31 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t31)
  br label %drop_done9
drop_done9:
  %t32 = load i1, ptr %d0
  br i1 %t32, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t33 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t33)
  br label %drop_done11
drop_done11:
  %t34 = load %T.Str, ptr %l2
  ret %T.Str %t34
}
define internal %T.Str @snake_fn_lib_a_lit() {
entry:
  %l0 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %t35 = load %T.Str, ptr @.str.val.1
  %t36 = load i1, ptr %d0
  br i1 %t36, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t37 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t37)
  br label %drop_done13
drop_done13:
  store %T.Str %t35, ptr %l0
  store i1 true, ptr %d0
  %t38 = load %T.Str, ptr %l0
  ret %T.Str %t38
}
define internal i64 @snake_fn_lib_a_sum(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t39 = load %T.L_Int, ptr %l0
  %t40 = extractvalue %T.L_Int %t39, 0
  %t41 = extractvalue %T.L_Int %t39, 1
  store i64 0, ptr %fl0
  br label %forl_cond14
forl_cond14:
  %t42 = load i64, ptr %fl0
  %t43 = icmp slt i64 %t42, %t41
  br i1 %t43, label %forl_body15, label %forl_end17
forl_body15:
  %t44 = getelementptr i64, ptr %t40, i64 %t42
  %t45 = load i64, ptr %t44
  store i64 %t45, ptr %l2
  %t46 = load i64, ptr %l1
  %t47 = load i64, ptr %l2
  %t48 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t46, i64 %t47)
  %t49 = extractvalue { i64, i1 } %t48, 0
  %t50 = extractvalue { i64, i1 } %t48, 1
  br i1 %t50, label %trap18, label %ok19
trap18:
  call void @snake_abort(ptr @.trap.2, i64 73)
  unreachable
ok19:
  store i64 %t49, ptr %l3
  %t51 = load i64, ptr %l3
  store i64 %t51, ptr %l1
  br label %forl_step16
forl_step16:
  %t52 = load i64, ptr %fl0
  %t53 = add i64 %t52, 1
  store i64 %t53, ptr %fl0
  br label %forl_cond14
forl_end17:
  %t54 = load i64, ptr %l1
  store i64 %t54, ptr %l4
  %t55 = load i1, ptr %d0
  br i1 %t55, label %drop20, label %drop_done21
drop20:
  store i1 false, ptr %d0
  %t56 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t56)
  br label %drop_done21
drop_done21:
  %t57 = load i64, ptr %l4
  ret i64 %t57
}
define internal %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %arg0) {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca %T.L_Int
  %l6 = alloca %T.L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t58 = load %T.L_Int, ptr %l0
  %t59 = extractvalue %T.L_Int %t58, 0
  %t60 = extractvalue %T.L_Int %t58, 1
  %t61 = icmp ult i64 0, %t60
  br i1 %t61, label %bounds_ok23, label %bounds_trap22
bounds_trap22:
  call void @snake_abort(ptr @.trap.3, i64 74)
  unreachable
bounds_ok23:
  %t62 = getelementptr i64, ptr %t59, i64 0
  %t63 = load i64, ptr %t62
  store i64 %t63, ptr %l1
  %t64 = load i64, ptr %l1
  %t65 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t64, i64 2)
  %t66 = extractvalue { i64, i1 } %t65, 0
  %t67 = extractvalue { i64, i1 } %t65, 1
  br i1 %t67, label %trap24, label %ok25
trap24:
  call void @snake_abort(ptr @.trap.4, i64 73)
  unreachable
ok25:
  store i64 %t66, ptr %l2
  %t68 = load %T.L_Int, ptr %l0
  %t69 = extractvalue %T.L_Int %t68, 0
  %t70 = extractvalue %T.L_Int %t68, 1
  %t71 = icmp ult i64 1, %t70
  br i1 %t71, label %bounds_ok27, label %bounds_trap26
bounds_trap26:
  call void @snake_abort(ptr @.trap.5, i64 74)
  unreachable
bounds_ok27:
  %t72 = getelementptr i64, ptr %t69, i64 1
  %t73 = load i64, ptr %t72
  store i64 %t73, ptr %l3
  %t74 = load i64, ptr %l3
  %t75 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t74, i64 2)
  %t76 = extractvalue { i64, i1 } %t75, 0
  %t77 = extractvalue { i64, i1 } %t75, 1
  br i1 %t77, label %trap28, label %ok29
trap28:
  call void @snake_abort(ptr @.trap.6, i64 73)
  unreachable
ok29:
  store i64 %t76, ptr %l4
  %t78 = getelementptr i64, ptr null, i64 2
  %t79 = ptrtoint ptr %t78 to i64
  %t80 = call ptr @snake_alloc(i64 %t79)
  %t81 = load i64, ptr %l2
  %t82 = getelementptr i64, ptr %t80, i64 0
  store i64 %t81, ptr %t82
  %t83 = load i64, ptr %l4
  %t84 = getelementptr i64, ptr %t80, i64 1
  store i64 %t83, ptr %t84
  %t85 = insertvalue %T.L_Int undef, ptr %t80, 0
  %t86 = insertvalue %T.L_Int %t85, i64 2, 1
  %t87 = load i1, ptr %d5
  br i1 %t87, label %drop30, label %drop_done31
drop30:
  store i1 false, ptr %d5
  %t88 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t88)
  br label %drop_done31
drop_done31:
  store %T.L_Int %t86, ptr %l5
  store i1 true, ptr %d5
  %t89 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t90 = load i1, ptr %d6
  br i1 %t90, label %drop32, label %drop_done33
drop32:
  store i1 false, ptr %d6
  %t91 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t91)
  br label %drop_done33
drop_done33:
  store %T.L_Int %t89, ptr %l6
  store i1 true, ptr %d6
  %t92 = load i1, ptr %d5
  br i1 %t92, label %drop34, label %drop_done35
drop34:
  store i1 false, ptr %d5
  %t93 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t93)
  br label %drop_done35
drop_done35:
  %t94 = load i1, ptr %d0
  br i1 %t94, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d0
  %t95 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t95)
  br label %drop_done37
drop_done37:
  %t96 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t96
}
define internal %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i1
  %l7 = alloca i1
  %l8 = alloca %T.Str
  %l9 = alloca %T.Str
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d8 = alloca i1
  store i1 false, ptr %d8
  %d9 = alloca i1
  store i1 false, ptr %d9
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t97 = load %T.Str, ptr @.str.val.2
  %t98 = load i1, ptr %d1
  br i1 %t98, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d1
  %t99 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t99)
  br label %drop_done39
drop_done39:
  store %T.Str %t97, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l3
  %t100 = load %T.L_Str, ptr %l0
  %t101 = extractvalue %T.L_Str %t100, 1
  store i64 %t101, ptr %l4
  %t102 = load i64, ptr %l4
  store i64 %t102, ptr %l5
  %t103 = load i64, ptr %l3
  %t104 = load i64, ptr %l5
  store i64 %t103, ptr %l2
  store i64 %t103, ptr %fl0
  br label %for_cond40
for_cond40:
  %t105 = load i64, ptr %fl0
  %t106 = icmp slt i64 %t105, %t104
  br i1 %t106, label %for_body41, label %for_end43
for_body41:
  store i64 %t105, ptr %l2
  %t107 = load i64, ptr %l2
  %t108 = icmp sgt i64 %t107, 0
  store i1 %t108, ptr %l6
  %t109 = load i1, ptr %l6
  store i1 %t109, ptr %l7
  %t110 = load i1, ptr %l7
  br i1 %t110, label %if_then44, label %if_else45
if_then44:
  %t111 = load %T.Str, ptr @.str.val.3
  %t112 = load %T.Str, ptr %l1
  %t113 = extractvalue %T.Str %t112, 0
  %t114 = extractvalue %T.Str %t112, 1
  %t115 = extractvalue %T.Str %t111, 0
  %t116 = extractvalue %T.Str %t111, 1
  %t117 = add i64 %t114, %t116
  %t118 = call ptr @snake_str_concat(ptr %t113, i64 %t114, ptr %t115, i64 %t116)
  %t119 = insertvalue %T.Str undef, ptr %t118, 0
  %t120 = insertvalue %T.Str %t119, i64 %t117, 1
  %t121 = insertvalue %T.Str %t120, i1 true, 2
  call void @snake_drop_Str(%T.Str %t112)
  store %T.Str %t121, ptr %l1
  br label %if_end46
if_else45:
  br label %if_end46
if_end46:
  %t122 = load %T.L_Str, ptr %l0
  %t123 = extractvalue %T.L_Str %t122, 0
  %t124 = extractvalue %T.L_Str %t122, 1
  %t125 = load i64, ptr %l2
  %t126 = icmp ult i64 %t125, %t124
  br i1 %t126, label %bounds_ok48, label %bounds_trap47
bounds_trap47:
  call void @snake_abort(ptr @.trap.7, i64 74)
  unreachable
bounds_ok48:
  %t127 = getelementptr %T.Str, ptr %t123, i64 %t125
  %t128 = load %T.Str, ptr %t127
  %t129 = call %T.Str @snake_clone_Str(%T.Str %t128)
  %t130 = load i1, ptr %d8
  br i1 %t130, label %drop49, label %drop_done50
drop49:
  store i1 false, ptr %d8
  %t131 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t131)
  br label %drop_done50
drop_done50:
  store %T.Str %t129, ptr %l8
  store i1 true, ptr %d8
  %t132 = load %T.Str, ptr %l8
  %t133 = load %T.Str, ptr %l1
  %t134 = extractvalue %T.Str %t133, 0
  %t135 = extractvalue %T.Str %t133, 1
  %t136 = extractvalue %T.Str %t132, 0
  %t137 = extractvalue %T.Str %t132, 1
  %t138 = add i64 %t135, %t137
  %t139 = call ptr @snake_str_concat(ptr %t134, i64 %t135, ptr %t136, i64 %t137)
  %t140 = insertvalue %T.Str undef, ptr %t139, 0
  %t141 = insertvalue %T.Str %t140, i64 %t138, 1
  %t142 = insertvalue %T.Str %t141, i1 true, 2
  call void @snake_drop_Str(%T.Str %t133)
  store %T.Str %t142, ptr %l1
  %t143 = load i1, ptr %d8
  br i1 %t143, label %drop51, label %drop_done52
drop51:
  store i1 false, ptr %d8
  %t144 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t144)
  br label %drop_done52
drop_done52:
  br label %for_step42
for_step42:
  %t145 = load i64, ptr %fl0
  %t146 = add i64 %t145, 1
  store i64 %t146, ptr %fl0
  br label %for_cond40
for_end43:
  %t147 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t148 = load i1, ptr %d9
  br i1 %t148, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d9
  %t149 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t149)
  br label %drop_done54
drop_done54:
  store %T.Str %t147, ptr %l9
  store i1 true, ptr %d9
  %t150 = load i1, ptr %d1
  br i1 %t150, label %drop55, label %drop_done56
drop55:
  store i1 false, ptr %d1
  %t151 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t151)
  br label %drop_done56
drop_done56:
  %t152 = load i1, ptr %d0
  br i1 %t152, label %drop57, label %drop_done58
drop57:
  store i1 false, ptr %d0
  %t153 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t153)
  br label %drop_done58
drop_done58:
  %t154 = load %T.Str, ptr %l9
  ret %T.Str %t154
}
define internal %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t155 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t156 = load i1, ptr %d1
  br i1 %t156, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d1
  %t157 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t157)
  br label %drop_done60
drop_done60:
  store %T.L_Str %t155, ptr %l1
  store i1 true, ptr %d1
  %t158 = load i1, ptr %d0
  br i1 %t158, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d0
  %t159 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t159)
  br label %drop_done62
drop_done62:
  %t160 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t160
}
define internal %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %l3 = alloca %T.L_Str
  %l4 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t161 = load %T.Str, ptr %l0
  %t162 = load %T.Str, ptr @.str.val.4
  %t163 = extractvalue %T.Str %t161, 0
  %t164 = extractvalue %T.Str %t161, 1
  %t165 = extractvalue %T.Str %t162, 0
  %t166 = extractvalue %T.Str %t162, 1
  %t167 = add i64 %t164, %t166
  %t168 = call ptr @snake_str_concat(ptr %t163, i64 %t164, ptr %t165, i64 %t166)
  %t169 = insertvalue %T.Str undef, ptr %t168, 0
  %t170 = insertvalue %T.Str %t169, i64 %t167, 1
  %t171 = insertvalue %T.Str %t170, i1 true, 2
  %t172 = load i1, ptr %d2
  br i1 %t172, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d2
  %t173 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t173)
  br label %drop_done64
drop_done64:
  store %T.Str %t171, ptr %l2
  store i1 true, ptr %d2
  %t174 = getelementptr %T.Str, ptr null, i64 3
  %t175 = ptrtoint ptr %t174 to i64
  %t176 = call ptr @snake_alloc(i64 %t175)
  %t177 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t178 = getelementptr %T.Str, ptr %t176, i64 0
  store %T.Str %t177, ptr %t178
  %t179 = load %T.Str, ptr @.str.val.5
  %t180 = getelementptr %T.Str, ptr %t176, i64 1
  store %T.Str %t179, ptr %t180
  %t181 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t182 = getelementptr %T.Str, ptr %t176, i64 2
  store %T.Str %t181, ptr %t182
  %t183 = insertvalue %T.L_Str undef, ptr %t176, 0
  %t184 = insertvalue %T.L_Str %t183, i64 3, 1
  %t185 = load i1, ptr %d3
  br i1 %t185, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d3
  %t186 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t186)
  br label %drop_done66
drop_done66:
  store %T.L_Str %t184, ptr %l3
  store i1 true, ptr %d3
  %t187 = load %T.L_Str, ptr %l3
  store i1 false, ptr %d3
  %t188 = load i1, ptr %d4
  br i1 %t188, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d4
  %t189 = load %T.L_Str, ptr %l4
  call void @snake_drop_L_Str(%T.L_Str %t189)
  br label %drop_done68
drop_done68:
  store %T.L_Str %t187, ptr %l4
  store i1 true, ptr %d4
  %t190 = load i1, ptr %d3
  br i1 %t190, label %drop69, label %drop_done70
drop69:
  store i1 false, ptr %d3
  %t191 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t191)
  br label %drop_done70
drop_done70:
  %t192 = load i1, ptr %d2
  br i1 %t192, label %drop71, label %drop_done72
drop71:
  store i1 false, ptr %d2
  %t193 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t193)
  br label %drop_done72
drop_done72:
  %t194 = load i1, ptr %d1
  br i1 %t194, label %drop73, label %drop_done74
drop73:
  store i1 false, ptr %d1
  %t195 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t195)
  br label %drop_done74
drop_done74:
  %t196 = load i1, ptr %d0
  br i1 %t196, label %drop75, label %drop_done76
drop75:
  store i1 false, ptr %d0
  %t197 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t197)
  br label %drop_done76
drop_done76:
  %t198 = load %T.L_Str, ptr %l4
  ret %T.L_Str %t198
}
define internal %T.L_Str @snake_fn_lib_a_empty_strs() {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t199 = getelementptr %T.Str, ptr null, i64 0
  %t200 = ptrtoint ptr %t199 to i64
  %t201 = call ptr @snake_alloc(i64 %t200)
  %t202 = insertvalue %T.L_Str undef, ptr %t201, 0
  %t203 = insertvalue %T.L_Str %t202, i64 0, 1
  %t204 = load i1, ptr %d0
  br i1 %t204, label %drop77, label %drop_done78
drop77:
  store i1 false, ptr %d0
  %t205 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t205)
  br label %drop_done78
drop_done78:
  store %T.L_Str %t203, ptr %l0
  store i1 true, ptr %d0
  %t206 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t207 = load i1, ptr %d1
  br i1 %t207, label %drop79, label %drop_done80
drop79:
  store i1 false, ptr %d1
  %t208 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t208)
  br label %drop_done80
drop_done80:
  store %T.L_Str %t206, ptr %l1
  store i1 true, ptr %d1
  %t209 = load i1, ptr %d0
  br i1 %t209, label %drop81, label %drop_done82
drop81:
  store i1 false, ptr %d0
  %t210 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t210)
  br label %drop_done82
drop_done82:
  %t211 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t211
}
define internal %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %arg0) {
entry:
  %l0 = alloca %T.L_L_Int
  %l1 = alloca %T.L_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t212 = load %T.L_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t213 = load i1, ptr %d1
  br i1 %t213, label %drop83, label %drop_done84
drop83:
  store i1 false, ptr %d1
  %t214 = load %T.L_L_Int, ptr %l1
  call void @snake_drop_L_L_Int(%T.L_L_Int %t214)
  br label %drop_done84
drop_done84:
  store %T.L_L_Int %t212, ptr %l1
  store i1 true, ptr %d1
  %t215 = load i1, ptr %d0
  br i1 %t215, label %drop85, label %drop_done86
drop85:
  store i1 false, ptr %d0
  %t216 = load %T.L_L_Int, ptr %l0
  call void @snake_drop_L_L_Int(%T.L_L_Int %t216)
  br label %drop_done86
drop_done86:
  %t217 = load %T.L_L_Int, ptr %l1
  ret %T.L_L_Int %t217
}
define internal %T.L_L_Int @snake_fn_lib_a_nested_make() {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca %T.L_L_Int
  %l3 = alloca %T.L_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t218 = getelementptr i64, ptr null, i64 2
  %t219 = ptrtoint ptr %t218 to i64
  %t220 = call ptr @snake_alloc(i64 %t219)
  %t221 = getelementptr i64, ptr %t220, i64 0
  store i64 1, ptr %t221
  %t222 = getelementptr i64, ptr %t220, i64 1
  store i64 2, ptr %t222
  %t223 = insertvalue %T.L_Int undef, ptr %t220, 0
  %t224 = insertvalue %T.L_Int %t223, i64 2, 1
  %t225 = load i1, ptr %d0
  br i1 %t225, label %drop87, label %drop_done88
drop87:
  store i1 false, ptr %d0
  %t226 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t226)
  br label %drop_done88
drop_done88:
  store %T.L_Int %t224, ptr %l0
  store i1 true, ptr %d0
  %t227 = getelementptr i64, ptr null, i64 1
  %t228 = ptrtoint ptr %t227 to i64
  %t229 = call ptr @snake_alloc(i64 %t228)
  %t230 = getelementptr i64, ptr %t229, i64 0
  store i64 3, ptr %t230
  %t231 = insertvalue %T.L_Int undef, ptr %t229, 0
  %t232 = insertvalue %T.L_Int %t231, i64 1, 1
  %t233 = load i1, ptr %d1
  br i1 %t233, label %drop89, label %drop_done90
drop89:
  store i1 false, ptr %d1
  %t234 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t234)
  br label %drop_done90
drop_done90:
  store %T.L_Int %t232, ptr %l1
  store i1 true, ptr %d1
  %t235 = getelementptr %T.L_Int, ptr null, i64 2
  %t236 = ptrtoint ptr %t235 to i64
  %t237 = call ptr @snake_alloc(i64 %t236)
  %t238 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t239 = getelementptr %T.L_Int, ptr %t237, i64 0
  store %T.L_Int %t238, ptr %t239
  %t240 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t241 = getelementptr %T.L_Int, ptr %t237, i64 1
  store %T.L_Int %t240, ptr %t241
  %t242 = insertvalue %T.L_L_Int undef, ptr %t237, 0
  %t243 = insertvalue %T.L_L_Int %t242, i64 2, 1
  %t244 = load i1, ptr %d2
  br i1 %t244, label %drop91, label %drop_done92
drop91:
  store i1 false, ptr %d2
  %t245 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t245)
  br label %drop_done92
drop_done92:
  store %T.L_L_Int %t243, ptr %l2
  store i1 true, ptr %d2
  %t246 = load %T.L_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t247 = load i1, ptr %d3
  br i1 %t247, label %drop93, label %drop_done94
drop93:
  store i1 false, ptr %d3
  %t248 = load %T.L_L_Int, ptr %l3
  call void @snake_drop_L_L_Int(%T.L_L_Int %t248)
  br label %drop_done94
drop_done94:
  store %T.L_L_Int %t246, ptr %l3
  store i1 true, ptr %d3
  %t249 = load i1, ptr %d2
  br i1 %t249, label %drop95, label %drop_done96
drop95:
  store i1 false, ptr %d2
  %t250 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t250)
  br label %drop_done96
drop_done96:
  %t251 = load i1, ptr %d1
  br i1 %t251, label %drop97, label %drop_done98
drop97:
  store i1 false, ptr %d1
  %t252 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t252)
  br label %drop_done98
drop_done98:
  %t253 = load i1, ptr %d0
  br i1 %t253, label %drop99, label %drop_done100
drop99:
  store i1 false, ptr %d0
  %t254 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t254)
  br label %drop_done100
drop_done100:
  %t255 = load %T.L_L_Int, ptr %l3
  ret %T.L_L_Int %t255
}
define internal %T.L_L_Str @snake_fn_lib_a_nested_str_make() {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %l2 = alloca %T.L_L_Str
  %l3 = alloca %T.L_L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t256 = getelementptr %T.Str, ptr null, i64 2
  %t257 = ptrtoint ptr %t256 to i64
  %t258 = call ptr @snake_alloc(i64 %t257)
  %t259 = load %T.Str, ptr @.str.val.6
  %t260 = getelementptr %T.Str, ptr %t258, i64 0
  store %T.Str %t259, ptr %t260
  %t261 = load %T.Str, ptr @.str.val.7
  %t262 = getelementptr %T.Str, ptr %t258, i64 1
  store %T.Str %t261, ptr %t262
  %t263 = insertvalue %T.L_Str undef, ptr %t258, 0
  %t264 = insertvalue %T.L_Str %t263, i64 2, 1
  %t265 = load i1, ptr %d0
  br i1 %t265, label %drop101, label %drop_done102
drop101:
  store i1 false, ptr %d0
  %t266 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t266)
  br label %drop_done102
drop_done102:
  store %T.L_Str %t264, ptr %l0
  store i1 true, ptr %d0
  %t267 = getelementptr %T.Str, ptr null, i64 1
  %t268 = ptrtoint ptr %t267 to i64
  %t269 = call ptr @snake_alloc(i64 %t268)
  %t270 = load %T.Str, ptr @.str.val.8
  %t271 = getelementptr %T.Str, ptr %t269, i64 0
  store %T.Str %t270, ptr %t271
  %t272 = insertvalue %T.L_Str undef, ptr %t269, 0
  %t273 = insertvalue %T.L_Str %t272, i64 1, 1
  %t274 = load i1, ptr %d1
  br i1 %t274, label %drop103, label %drop_done104
drop103:
  store i1 false, ptr %d1
  %t275 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t275)
  br label %drop_done104
drop_done104:
  store %T.L_Str %t273, ptr %l1
  store i1 true, ptr %d1
  %t276 = getelementptr %T.L_Str, ptr null, i64 2
  %t277 = ptrtoint ptr %t276 to i64
  %t278 = call ptr @snake_alloc(i64 %t277)
  %t279 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t280 = getelementptr %T.L_Str, ptr %t278, i64 0
  store %T.L_Str %t279, ptr %t280
  %t281 = load %T.L_Str, ptr %l1
  store i1 false, ptr %d1
  %t282 = getelementptr %T.L_Str, ptr %t278, i64 1
  store %T.L_Str %t281, ptr %t282
  %t283 = insertvalue %T.L_L_Str undef, ptr %t278, 0
  %t284 = insertvalue %T.L_L_Str %t283, i64 2, 1
  %t285 = load i1, ptr %d2
  br i1 %t285, label %drop105, label %drop_done106
drop105:
  store i1 false, ptr %d2
  %t286 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t286)
  br label %drop_done106
drop_done106:
  store %T.L_L_Str %t284, ptr %l2
  store i1 true, ptr %d2
  %t287 = load %T.L_L_Str, ptr %l2
  store i1 false, ptr %d2
  %t288 = load i1, ptr %d3
  br i1 %t288, label %drop107, label %drop_done108
drop107:
  store i1 false, ptr %d3
  %t289 = load %T.L_L_Str, ptr %l3
  call void @snake_drop_L_L_Str(%T.L_L_Str %t289)
  br label %drop_done108
drop_done108:
  store %T.L_L_Str %t287, ptr %l3
  store i1 true, ptr %d3
  %t290 = load i1, ptr %d2
  br i1 %t290, label %drop109, label %drop_done110
drop109:
  store i1 false, ptr %d2
  %t291 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t291)
  br label %drop_done110
drop_done110:
  %t292 = load i1, ptr %d1
  br i1 %t292, label %drop111, label %drop_done112
drop111:
  store i1 false, ptr %d1
  %t293 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t293)
  br label %drop_done112
drop_done112:
  %t294 = load i1, ptr %d0
  br i1 %t294, label %drop113, label %drop_done114
drop113:
  store i1 false, ptr %d0
  %t295 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t295)
  br label %drop_done114
drop_done114:
  %t296 = load %T.L_L_Str, ptr %l3
  ret %T.L_L_Str %t296
}
define internal %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %arg0) {
entry:
  %l0 = alloca %T.L_L_Str
  %l1 = alloca %T.Str
  %l2 = alloca i64
  %l3 = alloca %T.L_Str
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca %T.L_Str
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca %T.Str
  %l13 = alloca %T.Str
  %fl1 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d8 = alloca i1
  store i1 false, ptr %d8
  %d12 = alloca i1
  store i1 false, ptr %d12
  %d13 = alloca i1
  store i1 false, ptr %d13
  store %T.L_L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t297 = load %T.Str, ptr @.str.val.2
  %t298 = load i1, ptr %d1
  br i1 %t298, label %drop115, label %drop_done116
drop115:
  store i1 false, ptr %d1
  %t299 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t299)
  br label %drop_done116
drop_done116:
  store %T.Str %t297, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l5
  %t300 = load %T.L_L_Str, ptr %l0
  %t301 = extractvalue %T.L_L_Str %t300, 1
  store i64 %t301, ptr %l6
  %t302 = load i64, ptr %l6
  store i64 %t302, ptr %l7
  %t303 = load i64, ptr %l5
  %t304 = load i64, ptr %l7
  store i64 %t303, ptr %l2
  store i64 %t303, ptr %fl1
  br label %for_cond117
for_cond117:
  %t305 = load i64, ptr %fl1
  %t306 = icmp slt i64 %t305, %t304
  br i1 %t306, label %for_body118, label %for_end120
for_body118:
  store i64 %t305, ptr %l2
  %t307 = load %T.L_L_Str, ptr %l0
  %t308 = extractvalue %T.L_L_Str %t307, 0
  %t309 = extractvalue %T.L_L_Str %t307, 1
  %t310 = load i64, ptr %l2
  %t311 = icmp ult i64 %t310, %t309
  br i1 %t311, label %bounds_ok122, label %bounds_trap121
bounds_trap121:
  call void @snake_abort(ptr @.trap.8, i64 74)
  unreachable
bounds_ok122:
  %t312 = getelementptr %T.L_Str, ptr %t308, i64 %t310
  %t313 = load %T.L_Str, ptr %t312
  %t314 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %t313)
  %t315 = load i1, ptr %d8
  br i1 %t315, label %drop123, label %drop_done124
drop123:
  store i1 false, ptr %d8
  %t316 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t316)
  br label %drop_done124
drop_done124:
  store %T.L_Str %t314, ptr %l8
  store i1 true, ptr %d8
  %t317 = load %T.L_Str, ptr %l8
  store i1 false, ptr %d8
  %t318 = load i1, ptr %d3
  br i1 %t318, label %drop125, label %drop_done126
drop125:
  store i1 false, ptr %d3
  %t319 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t319)
  br label %drop_done126
drop_done126:
  store %T.L_Str %t317, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t320 = load %T.L_Str, ptr %l3
  %t321 = extractvalue %T.L_Str %t320, 1
  store i64 %t321, ptr %l10
  %t322 = load i64, ptr %l10
  store i64 %t322, ptr %l11
  %t323 = load i64, ptr %l9
  %t324 = load i64, ptr %l11
  store i64 %t323, ptr %l4
  store i64 %t323, ptr %fl0
  br label %for_cond127
for_cond127:
  %t325 = load i64, ptr %fl0
  %t326 = icmp slt i64 %t325, %t324
  br i1 %t326, label %for_body128, label %for_end130
for_body128:
  store i64 %t325, ptr %l4
  %t327 = load %T.L_Str, ptr %l3
  %t328 = extractvalue %T.L_Str %t327, 0
  %t329 = extractvalue %T.L_Str %t327, 1
  %t330 = load i64, ptr %l4
  %t331 = icmp ult i64 %t330, %t329
  br i1 %t331, label %bounds_ok132, label %bounds_trap131
bounds_trap131:
  call void @snake_abort(ptr @.trap.9, i64 74)
  unreachable
bounds_ok132:
  %t332 = getelementptr %T.Str, ptr %t328, i64 %t330
  %t333 = load %T.Str, ptr %t332
  %t334 = call %T.Str @snake_clone_Str(%T.Str %t333)
  %t335 = load i1, ptr %d12
  br i1 %t335, label %drop133, label %drop_done134
drop133:
  store i1 false, ptr %d12
  %t336 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t336)
  br label %drop_done134
drop_done134:
  store %T.Str %t334, ptr %l12
  store i1 true, ptr %d12
  %t337 = load %T.Str, ptr %l12
  %t338 = load %T.Str, ptr %l1
  %t339 = extractvalue %T.Str %t338, 0
  %t340 = extractvalue %T.Str %t338, 1
  %t341 = extractvalue %T.Str %t337, 0
  %t342 = extractvalue %T.Str %t337, 1
  %t343 = add i64 %t340, %t342
  %t344 = call ptr @snake_str_concat(ptr %t339, i64 %t340, ptr %t341, i64 %t342)
  %t345 = insertvalue %T.Str undef, ptr %t344, 0
  %t346 = insertvalue %T.Str %t345, i64 %t343, 1
  %t347 = insertvalue %T.Str %t346, i1 true, 2
  call void @snake_drop_Str(%T.Str %t338)
  store %T.Str %t347, ptr %l1
  %t348 = load i1, ptr %d12
  br i1 %t348, label %drop135, label %drop_done136
drop135:
  store i1 false, ptr %d12
  %t349 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t349)
  br label %drop_done136
drop_done136:
  br label %for_step129
for_step129:
  %t350 = load i64, ptr %fl0
  %t351 = add i64 %t350, 1
  store i64 %t351, ptr %fl0
  br label %for_cond127
for_end130:
  %t352 = load i1, ptr %d8
  br i1 %t352, label %drop137, label %drop_done138
drop137:
  store i1 false, ptr %d8
  %t353 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t353)
  br label %drop_done138
drop_done138:
  %t354 = load i1, ptr %d3
  br i1 %t354, label %drop139, label %drop_done140
drop139:
  store i1 false, ptr %d3
  %t355 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t355)
  br label %drop_done140
drop_done140:
  br label %for_step119
for_step119:
  %t356 = load i64, ptr %fl1
  %t357 = add i64 %t356, 1
  store i64 %t357, ptr %fl1
  br label %for_cond117
for_end120:
  %t358 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t359 = load i1, ptr %d13
  br i1 %t359, label %drop141, label %drop_done142
drop141:
  store i1 false, ptr %d13
  %t360 = load %T.Str, ptr %l13
  call void @snake_drop_Str(%T.Str %t360)
  br label %drop_done142
drop_done142:
  store %T.Str %t358, ptr %l13
  store i1 true, ptr %d13
  %t361 = load i1, ptr %d1
  br i1 %t361, label %drop143, label %drop_done144
drop143:
  store i1 false, ptr %d1
  %t362 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t362)
  br label %drop_done144
drop_done144:
  %t363 = load i1, ptr %d0
  br i1 %t363, label %drop145, label %drop_done146
drop145:
  store i1 false, ptr %d0
  %t364 = load %T.L_L_Str, ptr %l0
  call void @snake_drop_L_L_Str(%T.L_L_Str %t364)
  br label %drop_done146
drop_done146:
  %t365 = load %T.Str, ptr %l13
  ret %T.Str %t365
}
define internal %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %arg0) {
entry:
  %l0 = alloca %T.O_Int
  %l1 = alloca i64
  %l2 = alloca %T.O_Int
  %l3 = alloca i64
  %l4 = alloca %T.O_Int
  %l5 = alloca %T.O_Int
  %l6 = alloca %T.O_Int
  %l7 = alloca %T.O_Int
  store %T.O_Int %arg0, ptr %l0
  %t366 = load %T.O_Int, ptr %l0
  store %T.O_Int %t366, ptr %l2
  %t367 = load %T.O_Int, ptr %l2
  %t368 = extractvalue %T.O_Int %t367, 0
  %t369 = icmp eq i64 %t368, 0
  br i1 %t369, label %match_arm148, label %match_next149
match_arm148:
  %t370 = extractvalue %T.O_Int %t367, 1
  %t371 = extractvalue %T.P_O_Int_0 %t370, 0
  store i64 %t371, ptr %l1
  %t372 = load i64, ptr %l1
  %t373 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t372, i64 1)
  %t374 = extractvalue { i64, i1 } %t373, 0
  %t375 = extractvalue { i64, i1 } %t373, 1
  br i1 %t375, label %trap150, label %ok151
trap150:
  call void @snake_abort(ptr @.trap.10, i64 73)
  unreachable
ok151:
  store i64 %t374, ptr %l3
  %t376 = load i64, ptr %l3
  %t377 = insertvalue %T.P_O_Int_0 undef, i64 %t376, 0
  %t378 = insertvalue %T.O_Int undef, i64 0, 0
  %t379 = insertvalue %T.O_Int %t378, %T.P_O_Int_0 %t377, 1
  store %T.O_Int %t379, ptr %l4
  %t380 = load %T.O_Int, ptr %l4
  store %T.O_Int %t380, ptr %l5
  %t381 = load %T.O_Int, ptr %l5
  ret %T.O_Int %t381
match_next149:
  br label %match_arm152
match_arm152:
  %t382 = insertvalue %T.O_Int undef, i64 1, 0
  store %T.O_Int %t382, ptr %l6
  %t383 = load %T.O_Int, ptr %l6
  store %T.O_Int %t383, ptr %l7
  %t384 = load %T.O_Int, ptr %l7
  ret %T.O_Int %t384
}
define internal %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %arg0) {
entry:
  %l0 = alloca %T.O_Bool
  %l1 = alloca i1
  %l2 = alloca %T.O_Bool
  %l3 = alloca i1
  %l4 = alloca %T.O_Bool
  %l5 = alloca %T.O_Bool
  %l6 = alloca %T.O_Bool
  %l7 = alloca %T.O_Bool
  store %T.O_Bool %arg0, ptr %l0
  %t385 = load %T.O_Bool, ptr %l0
  store %T.O_Bool %t385, ptr %l2
  %t386 = load %T.O_Bool, ptr %l2
  %t387 = extractvalue %T.O_Bool %t386, 0
  %t388 = icmp eq i64 %t387, 0
  br i1 %t388, label %match_arm154, label %match_next155
match_arm154:
  %t389 = extractvalue %T.O_Bool %t386, 1
  %t390 = extractvalue %T.P_O_Bool_0 %t389, 0
  store i1 %t390, ptr %l1
  %t391 = load i1, ptr %l1
  %t392 = xor i1 %t391, true
  store i1 %t392, ptr %l3
  %t393 = load i1, ptr %l3
  %t394 = insertvalue %T.P_O_Bool_0 undef, i1 %t393, 0
  %t395 = insertvalue %T.O_Bool undef, i64 0, 0
  %t396 = insertvalue %T.O_Bool %t395, %T.P_O_Bool_0 %t394, 1
  store %T.O_Bool %t396, ptr %l4
  %t397 = load %T.O_Bool, ptr %l4
  store %T.O_Bool %t397, ptr %l5
  %t398 = load %T.O_Bool, ptr %l5
  ret %T.O_Bool %t398
match_next155:
  br label %match_arm156
match_arm156:
  %t399 = insertvalue %T.O_Bool undef, i64 1, 0
  store %T.O_Bool %t399, ptr %l6
  %t400 = load %T.O_Bool, ptr %l6
  store %T.O_Bool %t400, ptr %l7
  %t401 = load %T.O_Bool, ptr %l7
  ret %T.O_Bool %t401
}
define internal i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %arg0) {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.O_Str
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.O_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t402 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t403 = load i1, ptr %d2
  br i1 %t403, label %drop157, label %drop_done158
drop157:
  store i1 false, ptr %d2
  %t404 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t404)
  br label %drop_done158
drop_done158:
  store %T.O_Str %t402, ptr %l2
  store i1 true, ptr %d2
  %t405 = load %T.O_Str, ptr %l2
  %t406 = extractvalue %T.O_Str %t405, 0
  %t407 = icmp eq i64 %t406, 0
  br i1 %t407, label %match_arm160, label %match_next161
match_arm160:
  %t408 = extractvalue %T.O_Str %t405, 1
  %t409 = extractvalue %T.P_O_Str_0 %t408, 0
  store %T.Str %t409, ptr %l1
  store i1 true, ptr %d1
  %t410 = load %T.Str, ptr %l1
  %t411 = extractvalue %T.Str %t410, 1
  store i64 %t411, ptr %l3
  %t412 = load i64, ptr %l3
  store i64 %t412, ptr %l4
  %t413 = load i1, ptr %d1
  br i1 %t413, label %drop162, label %drop_done163
drop162:
  store i1 false, ptr %d1
  %t414 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t414)
  br label %drop_done163
drop_done163:
  %t415 = load i1, ptr %d0
  br i1 %t415, label %drop164, label %drop_done165
drop164:
  store i1 false, ptr %d0
  %t416 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t416)
  br label %drop_done165
drop_done165:
  %t417 = load i64, ptr %l4
  ret i64 %t417
match_next161:
  br label %match_arm166
match_arm166:
  %t418 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t419 = extractvalue { i64, i1 } %t418, 0
  %t420 = extractvalue { i64, i1 } %t418, 1
  br i1 %t420, label %trap167, label %ok168
trap167:
  call void @snake_abort(ptr @.trap.11, i64 79)
  unreachable
ok168:
  store i64 %t419, ptr %l5
  %t421 = load i64, ptr %l5
  store i64 %t421, ptr %l6
  %t422 = load i1, ptr %d0
  br i1 %t422, label %drop169, label %drop_done170
drop169:
  store i1 false, ptr %d0
  %t423 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t423)
  br label %drop_done170
drop_done170:
  %t424 = load i64, ptr %l6
  ret i64 %t424
}
define internal %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %arg0) {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.O_Str
  %l3 = alloca %T.Str
  %l4 = alloca %T.Str
  %l5 = alloca %T.O_Str
  %l6 = alloca %T.O_Str
  %l7 = alloca %T.O_Str
  %l8 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  %d7 = alloca i1
  store i1 false, ptr %d7
  %d8 = alloca i1
  store i1 false, ptr %d8
  store %T.O_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t425 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t426 = load i1, ptr %d2
  br i1 %t426, label %drop171, label %drop_done172
drop171:
  store i1 false, ptr %d2
  %t427 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t427)
  br label %drop_done172
drop_done172:
  store %T.O_Str %t425, ptr %l2
  store i1 true, ptr %d2
  %t428 = load %T.O_Str, ptr %l2
  %t429 = extractvalue %T.O_Str %t428, 0
  %t430 = icmp eq i64 %t429, 0
  br i1 %t430, label %match_arm174, label %match_next175
match_arm174:
  %t431 = extractvalue %T.O_Str %t428, 1
  %t432 = extractvalue %T.P_O_Str_0 %t431, 0
  store %T.Str %t432, ptr %l1
  store i1 true, ptr %d1
  %t433 = load %T.Str, ptr @.str.val.9
  %t434 = load %T.Str, ptr %l1
  %t435 = extractvalue %T.Str %t433, 0
  %t436 = extractvalue %T.Str %t433, 1
  %t437 = extractvalue %T.Str %t434, 0
  %t438 = extractvalue %T.Str %t434, 1
  %t439 = add i64 %t436, %t438
  %t440 = call ptr @snake_str_concat(ptr %t435, i64 %t436, ptr %t437, i64 %t438)
  %t441 = insertvalue %T.Str undef, ptr %t440, 0
  %t442 = insertvalue %T.Str %t441, i64 %t439, 1
  %t443 = insertvalue %T.Str %t442, i1 true, 2
  %t444 = load i1, ptr %d3
  br i1 %t444, label %drop176, label %drop_done177
drop176:
  store i1 false, ptr %d3
  %t445 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t445)
  br label %drop_done177
drop_done177:
  store %T.Str %t443, ptr %l3
  store i1 true, ptr %d3
  %t446 = load %T.Str, ptr %l3
  %t447 = load %T.Str, ptr @.str.val.10
  %t448 = extractvalue %T.Str %t446, 0
  %t449 = extractvalue %T.Str %t446, 1
  %t450 = extractvalue %T.Str %t447, 0
  %t451 = extractvalue %T.Str %t447, 1
  %t452 = add i64 %t449, %t451
  %t453 = call ptr @snake_str_concat(ptr %t448, i64 %t449, ptr %t450, i64 %t451)
  %t454 = insertvalue %T.Str undef, ptr %t453, 0
  %t455 = insertvalue %T.Str %t454, i64 %t452, 1
  %t456 = insertvalue %T.Str %t455, i1 true, 2
  %t457 = load i1, ptr %d4
  br i1 %t457, label %drop178, label %drop_done179
drop178:
  store i1 false, ptr %d4
  %t458 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t458)
  br label %drop_done179
drop_done179:
  store %T.Str %t456, ptr %l4
  store i1 true, ptr %d4
  %t459 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t460 = insertvalue %T.P_O_Str_0 undef, %T.Str %t459, 0
  %t461 = insertvalue %T.O_Str undef, i64 0, 0
  %t462 = insertvalue %T.O_Str %t461, %T.P_O_Str_0 %t460, 1
  %t463 = load i1, ptr %d5
  br i1 %t463, label %drop180, label %drop_done181
drop180:
  store i1 false, ptr %d5
  %t464 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t464)
  br label %drop_done181
drop_done181:
  store %T.O_Str %t462, ptr %l5
  store i1 true, ptr %d5
  %t465 = load %T.O_Str, ptr %l5
  store i1 false, ptr %d5
  %t466 = load i1, ptr %d6
  br i1 %t466, label %drop182, label %drop_done183
drop182:
  store i1 false, ptr %d6
  %t467 = load %T.O_Str, ptr %l6
  call void @snake_drop_O_Str(%T.O_Str %t467)
  br label %drop_done183
drop_done183:
  store %T.O_Str %t465, ptr %l6
  store i1 true, ptr %d6
  %t468 = load i1, ptr %d5
  br i1 %t468, label %drop184, label %drop_done185
drop184:
  store i1 false, ptr %d5
  %t469 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t469)
  br label %drop_done185
drop_done185:
  %t470 = load i1, ptr %d4
  br i1 %t470, label %drop186, label %drop_done187
drop186:
  store i1 false, ptr %d4
  %t471 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t471)
  br label %drop_done187
drop_done187:
  %t472 = load i1, ptr %d3
  br i1 %t472, label %drop188, label %drop_done189
drop188:
  store i1 false, ptr %d3
  %t473 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t473)
  br label %drop_done189
drop_done189:
  %t474 = load i1, ptr %d1
  br i1 %t474, label %drop190, label %drop_done191
drop190:
  store i1 false, ptr %d1
  %t475 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t475)
  br label %drop_done191
drop_done191:
  %t476 = load i1, ptr %d0
  br i1 %t476, label %drop192, label %drop_done193
drop192:
  store i1 false, ptr %d0
  %t477 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t477)
  br label %drop_done193
drop_done193:
  %t478 = load %T.O_Str, ptr %l6
  ret %T.O_Str %t478
match_next175:
  br label %match_arm194
match_arm194:
  %t479 = insertvalue %T.O_Str undef, i64 1, 0
  %t480 = load i1, ptr %d7
  br i1 %t480, label %drop195, label %drop_done196
drop195:
  store i1 false, ptr %d7
  %t481 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t481)
  br label %drop_done196
drop_done196:
  store %T.O_Str %t479, ptr %l7
  store i1 true, ptr %d7
  %t482 = load %T.O_Str, ptr %l7
  store i1 false, ptr %d7
  %t483 = load i1, ptr %d8
  br i1 %t483, label %drop197, label %drop_done198
drop197:
  store i1 false, ptr %d8
  %t484 = load %T.O_Str, ptr %l8
  call void @snake_drop_O_Str(%T.O_Str %t484)
  br label %drop_done198
drop_done198:
  store %T.O_Str %t482, ptr %l8
  store i1 true, ptr %d8
  %t485 = load i1, ptr %d7
  br i1 %t485, label %drop199, label %drop_done200
drop199:
  store i1 false, ptr %d7
  %t486 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t486)
  br label %drop_done200
drop_done200:
  %t487 = load i1, ptr %d0
  br i1 %t487, label %drop201, label %drop_done202
drop201:
  store i1 false, ptr %d0
  %t488 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t488)
  br label %drop_done202
drop_done202:
  %t489 = load %T.O_Str, ptr %l8
  ret %T.O_Str %t489
}
define internal %T.O_Str @snake_fn_lib_a_opt_str_lit() {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t490 = load %T.Str, ptr @.str.val.1
  %t491 = insertvalue %T.P_O_Str_0 undef, %T.Str %t490, 0
  %t492 = insertvalue %T.O_Str undef, i64 0, 0
  %t493 = insertvalue %T.O_Str %t492, %T.P_O_Str_0 %t491, 1
  %t494 = load i1, ptr %d0
  br i1 %t494, label %drop203, label %drop_done204
drop203:
  store i1 false, ptr %d0
  %t495 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t495)
  br label %drop_done204
drop_done204:
  store %T.O_Str %t493, ptr %l0
  store i1 true, ptr %d0
  %t496 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t497 = load i1, ptr %d1
  br i1 %t497, label %drop205, label %drop_done206
drop205:
  store i1 false, ptr %d1
  %t498 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t498)
  br label %drop_done206
drop_done206:
  store %T.O_Str %t496, ptr %l1
  store i1 true, ptr %d1
  %t499 = load i1, ptr %d0
  br i1 %t499, label %drop207, label %drop_done208
drop207:
  store i1 false, ptr %d0
  %t500 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t500)
  br label %drop_done208
drop_done208:
  %t501 = load %T.O_Str, ptr %l1
  ret %T.O_Str %t501
}
define internal i64 @snake_fn_lib_a_opt_list_len(%T.O_L_Int %arg0) {
entry:
  %l0 = alloca %T.O_L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca %T.O_L_Int
  %l3 = alloca i64
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  store %T.O_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t502 = load %T.O_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t503 = load i1, ptr %d2
  br i1 %t503, label %drop209, label %drop_done210
drop209:
  store i1 false, ptr %d2
  %t504 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t504)
  br label %drop_done210
drop_done210:
  store %T.O_L_Int %t502, ptr %l2
  store i1 true, ptr %d2
  %t505 = load %T.O_L_Int, ptr %l2
  %t506 = extractvalue %T.O_L_Int %t505, 0
  %t507 = icmp eq i64 %t506, 0
  br i1 %t507, label %match_arm212, label %match_next213
match_arm212:
  %t508 = extractvalue %T.O_L_Int %t505, 1
  %t509 = extractvalue %T.P_O_L_Int_0 %t508, 0
  store %T.L_Int %t509, ptr %l1
  store i1 true, ptr %d1
  %t510 = load %T.L_Int, ptr %l1
  %t511 = extractvalue %T.L_Int %t510, 1
  store i64 %t511, ptr %l3
  %t512 = load i64, ptr %l3
  store i64 %t512, ptr %l4
  %t513 = load i1, ptr %d1
  br i1 %t513, label %drop214, label %drop_done215
drop214:
  store i1 false, ptr %d1
  %t514 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t514)
  br label %drop_done215
drop_done215:
  %t515 = load i1, ptr %d0
  br i1 %t515, label %drop216, label %drop_done217
drop216:
  store i1 false, ptr %d0
  %t516 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t516)
  br label %drop_done217
drop_done217:
  %t517 = load i64, ptr %l4
  ret i64 %t517
match_next213:
  br label %match_arm218
match_arm218:
  %t518 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t519 = extractvalue { i64, i1 } %t518, 0
  %t520 = extractvalue { i64, i1 } %t518, 1
  br i1 %t520, label %trap219, label %ok220
trap219:
  call void @snake_abort(ptr @.trap.12, i64 79)
  unreachable
ok220:
  store i64 %t519, ptr %l5
  %t521 = load i64, ptr %l5
  store i64 %t521, ptr %l6
  %t522 = load i1, ptr %d0
  br i1 %t522, label %drop221, label %drop_done222
drop221:
  store i1 false, ptr %d0
  %t523 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t523)
  br label %drop_done222
drop_done222:
  %t524 = load i64, ptr %l6
  ret i64 %t524
}
define internal %T.O_L_Int @snake_fn_lib_a_opt_list_echo(%T.O_L_Int %arg0) {
entry:
  %l0 = alloca %T.O_L_Int
  %l1 = alloca %T.O_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.O_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t525 = load %T.O_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t526 = load i1, ptr %d1
  br i1 %t526, label %drop223, label %drop_done224
drop223:
  store i1 false, ptr %d1
  %t527 = load %T.O_L_Int, ptr %l1
  call void @snake_drop_O_L_Int(%T.O_L_Int %t527)
  br label %drop_done224
drop_done224:
  store %T.O_L_Int %t525, ptr %l1
  store i1 true, ptr %d1
  %t528 = load i1, ptr %d0
  br i1 %t528, label %drop225, label %drop_done226
drop225:
  store i1 false, ptr %d0
  %t529 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t529)
  br label %drop_done226
drop_done226:
  %t530 = load %T.O_L_Int, ptr %l1
  ret %T.O_L_Int %t530
}
define internal %T.O_L_Int @snake_fn_lib_a_opt_list_make() {
entry:
  %l0 = alloca %T.L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca %T.O_L_Int
  %l3 = alloca %T.O_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  %t531 = getelementptr i64, ptr null, i64 2
  %t532 = ptrtoint ptr %t531 to i64
  %t533 = call ptr @snake_alloc(i64 %t532)
  %t534 = getelementptr i64, ptr %t533, i64 0
  store i64 1, ptr %t534
  %t535 = getelementptr i64, ptr %t533, i64 1
  store i64 2, ptr %t535
  %t536 = insertvalue %T.L_Int undef, ptr %t533, 0
  %t537 = insertvalue %T.L_Int %t536, i64 2, 1
  %t538 = load i1, ptr %d1
  br i1 %t538, label %drop227, label %drop_done228
drop227:
  store i1 false, ptr %d1
  %t539 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t539)
  br label %drop_done228
drop_done228:
  store %T.L_Int %t537, ptr %l1
  store i1 true, ptr %d1
  %t540 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t541 = load i1, ptr %d0
  br i1 %t541, label %drop229, label %drop_done230
drop229:
  store i1 false, ptr %d0
  %t542 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t542)
  br label %drop_done230
drop_done230:
  store %T.L_Int %t540, ptr %l0
  store i1 true, ptr %d0
  %t543 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t544 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t543, 0
  %t545 = insertvalue %T.O_L_Int undef, i64 0, 0
  %t546 = insertvalue %T.O_L_Int %t545, %T.P_O_L_Int_0 %t544, 1
  %t547 = load i1, ptr %d2
  br i1 %t547, label %drop231, label %drop_done232
drop231:
  store i1 false, ptr %d2
  %t548 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t548)
  br label %drop_done232
drop_done232:
  store %T.O_L_Int %t546, ptr %l2
  store i1 true, ptr %d2
  %t549 = load %T.O_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t550 = load i1, ptr %d3
  br i1 %t550, label %drop233, label %drop_done234
drop233:
  store i1 false, ptr %d3
  %t551 = load %T.O_L_Int, ptr %l3
  call void @snake_drop_O_L_Int(%T.O_L_Int %t551)
  br label %drop_done234
drop_done234:
  store %T.O_L_Int %t549, ptr %l3
  store i1 true, ptr %d3
  %t552 = load i1, ptr %d2
  br i1 %t552, label %drop235, label %drop_done236
drop235:
  store i1 false, ptr %d2
  %t553 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t553)
  br label %drop_done236
drop_done236:
  %t554 = load i1, ptr %d1
  br i1 %t554, label %drop237, label %drop_done238
drop237:
  store i1 false, ptr %d1
  %t555 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t555)
  br label %drop_done238
drop_done238:
  %t556 = load i1, ptr %d0
  br i1 %t556, label %drop239, label %drop_done240
drop239:
  store i1 false, ptr %d0
  %t557 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t557)
  br label %drop_done240
drop_done240:
  %t558 = load %T.O_L_Int, ptr %l3
  ret %T.O_L_Int %t558
}
define internal %T.Str @snake_fn_lib_a_opt_str_list_join(%T.O_L_Str %arg0) {
entry:
  %l0 = alloca %T.O_L_Str
  %l1 = alloca %T.L_Str
  %l2 = alloca %T.Str
  %l3 = alloca i64
  %l4 = alloca %T.O_L_Str
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i1
  %l9 = alloca i1
  %l10 = alloca %T.Str
  %l11 = alloca %T.Str
  %l12 = alloca %T.Str
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d4 = alloca i1
  store i1 false, ptr %d4
  %d10 = alloca i1
  store i1 false, ptr %d10
  %d11 = alloca i1
  store i1 false, ptr %d11
  %d12 = alloca i1
  store i1 false, ptr %d12
  store %T.O_L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t559 = load %T.O_L_Str, ptr %l0
  store i1 false, ptr %d0
  %t560 = load i1, ptr %d4
  br i1 %t560, label %drop241, label %drop_done242
drop241:
  store i1 false, ptr %d4
  %t561 = load %T.O_L_Str, ptr %l4
  call void @snake_drop_O_L_Str(%T.O_L_Str %t561)
  br label %drop_done242
drop_done242:
  store %T.O_L_Str %t559, ptr %l4
  store i1 true, ptr %d4
  %t562 = load %T.O_L_Str, ptr %l4
  %t563 = extractvalue %T.O_L_Str %t562, 0
  %t564 = icmp eq i64 %t563, 0
  br i1 %t564, label %match_arm244, label %match_next245
match_arm244:
  %t565 = extractvalue %T.O_L_Str %t562, 1
  %t566 = extractvalue %T.P_O_L_Str_0 %t565, 0
  store %T.L_Str %t566, ptr %l1
  store i1 true, ptr %d1
  %t567 = load %T.Str, ptr @.str.val.2
  %t568 = load i1, ptr %d2
  br i1 %t568, label %drop246, label %drop_done247
drop246:
  store i1 false, ptr %d2
  %t569 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t569)
  br label %drop_done247
drop_done247:
  store %T.Str %t567, ptr %l2
  store i1 true, ptr %d2
  store i64 0, ptr %l5
  %t570 = load %T.L_Str, ptr %l1
  %t571 = extractvalue %T.L_Str %t570, 1
  store i64 %t571, ptr %l6
  %t572 = load i64, ptr %l6
  store i64 %t572, ptr %l7
  %t573 = load i64, ptr %l5
  %t574 = load i64, ptr %l7
  store i64 %t573, ptr %l3
  store i64 %t573, ptr %fl0
  br label %for_cond248
for_cond248:
  %t575 = load i64, ptr %fl0
  %t576 = icmp slt i64 %t575, %t574
  br i1 %t576, label %for_body249, label %for_end251
for_body249:
  store i64 %t575, ptr %l3
  %t577 = load i64, ptr %l3
  %t578 = icmp sgt i64 %t577, 0
  store i1 %t578, ptr %l8
  %t579 = load i1, ptr %l8
  store i1 %t579, ptr %l9
  %t580 = load i1, ptr %l9
  br i1 %t580, label %if_then252, label %if_else253
if_then252:
  %t581 = load %T.Str, ptr @.str.val.3
  %t582 = load %T.Str, ptr %l2
  %t583 = extractvalue %T.Str %t582, 0
  %t584 = extractvalue %T.Str %t582, 1
  %t585 = extractvalue %T.Str %t581, 0
  %t586 = extractvalue %T.Str %t581, 1
  %t587 = add i64 %t584, %t586
  %t588 = call ptr @snake_str_concat(ptr %t583, i64 %t584, ptr %t585, i64 %t586)
  %t589 = insertvalue %T.Str undef, ptr %t588, 0
  %t590 = insertvalue %T.Str %t589, i64 %t587, 1
  %t591 = insertvalue %T.Str %t590, i1 true, 2
  call void @snake_drop_Str(%T.Str %t582)
  store %T.Str %t591, ptr %l2
  br label %if_end254
if_else253:
  br label %if_end254
if_end254:
  %t592 = load %T.L_Str, ptr %l1
  %t593 = extractvalue %T.L_Str %t592, 0
  %t594 = extractvalue %T.L_Str %t592, 1
  %t595 = load i64, ptr %l3
  %t596 = icmp ult i64 %t595, %t594
  br i1 %t596, label %bounds_ok256, label %bounds_trap255
bounds_trap255:
  call void @snake_abort(ptr @.trap.13, i64 75)
  unreachable
bounds_ok256:
  %t597 = getelementptr %T.Str, ptr %t593, i64 %t595
  %t598 = load %T.Str, ptr %t597
  %t599 = call %T.Str @snake_clone_Str(%T.Str %t598)
  %t600 = load i1, ptr %d10
  br i1 %t600, label %drop257, label %drop_done258
drop257:
  store i1 false, ptr %d10
  %t601 = load %T.Str, ptr %l10
  call void @snake_drop_Str(%T.Str %t601)
  br label %drop_done258
drop_done258:
  store %T.Str %t599, ptr %l10
  store i1 true, ptr %d10
  %t602 = load %T.Str, ptr %l10
  %t603 = load %T.Str, ptr %l2
  %t604 = extractvalue %T.Str %t603, 0
  %t605 = extractvalue %T.Str %t603, 1
  %t606 = extractvalue %T.Str %t602, 0
  %t607 = extractvalue %T.Str %t602, 1
  %t608 = add i64 %t605, %t607
  %t609 = call ptr @snake_str_concat(ptr %t604, i64 %t605, ptr %t606, i64 %t607)
  %t610 = insertvalue %T.Str undef, ptr %t609, 0
  %t611 = insertvalue %T.Str %t610, i64 %t608, 1
  %t612 = insertvalue %T.Str %t611, i1 true, 2
  call void @snake_drop_Str(%T.Str %t603)
  store %T.Str %t612, ptr %l2
  %t613 = load i1, ptr %d10
  br i1 %t613, label %drop259, label %drop_done260
drop259:
  store i1 false, ptr %d10
  %t614 = load %T.Str, ptr %l10
  call void @snake_drop_Str(%T.Str %t614)
  br label %drop_done260
drop_done260:
  br label %for_step250
for_step250:
  %t615 = load i64, ptr %fl0
  %t616 = add i64 %t615, 1
  store i64 %t616, ptr %fl0
  br label %for_cond248
for_end251:
  %t617 = load %T.Str, ptr %l2
  store i1 false, ptr %d2
  %t618 = load i1, ptr %d11
  br i1 %t618, label %drop261, label %drop_done262
drop261:
  store i1 false, ptr %d11
  %t619 = load %T.Str, ptr %l11
  call void @snake_drop_Str(%T.Str %t619)
  br label %drop_done262
drop_done262:
  store %T.Str %t617, ptr %l11
  store i1 true, ptr %d11
  %t620 = load i1, ptr %d2
  br i1 %t620, label %drop263, label %drop_done264
drop263:
  store i1 false, ptr %d2
  %t621 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t621)
  br label %drop_done264
drop_done264:
  %t622 = load i1, ptr %d1
  br i1 %t622, label %drop265, label %drop_done266
drop265:
  store i1 false, ptr %d1
  %t623 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t623)
  br label %drop_done266
drop_done266:
  %t624 = load i1, ptr %d0
  br i1 %t624, label %drop267, label %drop_done268
drop267:
  store i1 false, ptr %d0
  %t625 = load %T.O_L_Str, ptr %l0
  call void @snake_drop_O_L_Str(%T.O_L_Str %t625)
  br label %drop_done268
drop_done268:
  %t626 = load %T.Str, ptr %l11
  ret %T.Str %t626
match_next245:
  br label %match_arm269
match_arm269:
  %t627 = load %T.Str, ptr @.str.val.11
  %t628 = load i1, ptr %d12
  br i1 %t628, label %drop270, label %drop_done271
drop270:
  store i1 false, ptr %d12
  %t629 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t629)
  br label %drop_done271
drop_done271:
  store %T.Str %t627, ptr %l12
  store i1 true, ptr %d12
  %t630 = load i1, ptr %d0
  br i1 %t630, label %drop272, label %drop_done273
drop272:
  store i1 false, ptr %d0
  %t631 = load %T.O_L_Str, ptr %l0
  call void @snake_drop_O_L_Str(%T.O_L_Str %t631)
  br label %drop_done273
drop_done273:
  %t632 = load %T.Str, ptr %l12
  ret %T.Str %t632
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t633 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t633
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t634 = extractvalue %T.CStr %arg0, 0
  %t635 = extractvalue %T.CStr %arg0, 1
  %t636 = insertvalue %T.Str undef, ptr %t634, 0
  %t637 = insertvalue %T.Str %t636, i64 %t635, 1
  %t638 = insertvalue %T.Str %t637, i1 false, 2
  %t639 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t638)
  %t640 = extractvalue %T.Str %t639, 0
  %t641 = extractvalue %T.Str %t639, 1
  %t642 = extractvalue %T.Str %t639, 2
  br i1 %t642, label %export_owned274, label %export_clone275
export_owned274:
  br label %export_done276
export_clone275:
  %t643 = call ptr @snake_str_clone(ptr %t640, i64 %t641)
  br label %export_done276
export_done276:
  %t644 = phi ptr [ %t640, %export_owned274 ], [ %t643, %export_clone275 ]
  %t645 = insertvalue %T.CStr undef, ptr %t644, 0
  %t646 = insertvalue %T.CStr %t645, i64 %t641, 1
  ret %T.CStr %t646
}
define %T.CStr @lib_a_lit() {
entry:
  %t647 = call %T.Str @snake_fn_lib_a_lit()
  %t648 = extractvalue %T.Str %t647, 0
  %t649 = extractvalue %T.Str %t647, 1
  %t650 = extractvalue %T.Str %t647, 2
  br i1 %t650, label %export_owned277, label %export_clone278
export_owned277:
  br label %export_done279
export_clone278:
  %t651 = call ptr @snake_str_clone(ptr %t648, i64 %t649)
  br label %export_done279
export_done279:
  %t652 = phi ptr [ %t648, %export_owned277 ], [ %t651, %export_clone278 ]
  %t653 = insertvalue %T.CStr undef, ptr %t652, 0
  %t654 = insertvalue %T.CStr %t653, i64 %t649, 1
  ret %T.CStr %t654
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t655 = extractvalue %T.CList %arg0, 0
  %t656 = extractvalue %T.CList %arg0, 1
  %t657 = insertvalue %T.L_Int undef, ptr %t655, 0
  %t658 = insertvalue %T.L_Int %t657, i64 %t656, 1
  %t659 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t658)
  ret i64 %t659
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t660 = extractvalue %T.CList %arg0, 0
  %t661 = extractvalue %T.CList %arg0, 1
  %t662 = insertvalue %T.L_Int undef, ptr %t660, 0
  %t663 = insertvalue %T.L_Int %t662, i64 %t661, 1
  %t664 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t663)
  %t665 = extractvalue %T.L_Int %t664, 0
  %t666 = extractvalue %T.L_Int %t664, 1
  %t667 = insertvalue %T.CList undef, ptr %t665, 0
  %t668 = insertvalue %T.CList %t667, i64 %t666, 1
  ret %T.CList %t668
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t669 = extractvalue %T.CList %arg0, 0
  %t670 = extractvalue %T.CList %arg0, 1
  %t671 = getelementptr %T.Str, ptr null, i64 %t670
  %t672 = ptrtoint ptr %t671 to i64
  %t673 = call ptr @snake_alloc(i64 %t672)
  br label %snake_list_pre280
snake_list_pre280:
  br label %snake_list_loop281
snake_list_loop281:
  %t674 = phi i64 [ 0, %snake_list_pre280 ], [ %t675, %snake_list_merge284 ]
  %t676 = icmp slt i64 %t674, %t670
  br i1 %t676, label %snake_list_body282, label %snake_list_done283
snake_list_body282:
  %t677 = getelementptr %T.CStr, ptr %t669, i64 %t674
  %t678 = load %T.CStr, ptr %t677
  %t679 = extractvalue %T.CStr %t678, 0
  %t680 = extractvalue %T.CStr %t678, 1
  %t681 = insertvalue %T.Str undef, ptr %t679, 0
  %t682 = insertvalue %T.Str %t681, i64 %t680, 1
  %t683 = insertvalue %T.Str %t682, i1 true, 2
  br label %snake_list_merge284
snake_list_merge284:
  %t684 = getelementptr %T.Str, ptr %t673, i64 %t674
  store %T.Str %t683, ptr %t684
  %t675 = add i64 %t674, 1
  br label %snake_list_loop281
snake_list_done283:
  call void @snake_free(ptr %t669)
  %t685 = insertvalue %T.L_Str undef, ptr %t673, 0
  %t686 = insertvalue %T.L_Str %t685, i64 %t670, 1
  %t687 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t686)
  %t688 = extractvalue %T.Str %t687, 0
  %t689 = extractvalue %T.Str %t687, 1
  %t690 = extractvalue %T.Str %t687, 2
  br i1 %t690, label %export_owned285, label %export_clone286
export_owned285:
  br label %export_done287
export_clone286:
  %t691 = call ptr @snake_str_clone(ptr %t688, i64 %t689)
  br label %export_done287
export_done287:
  %t692 = phi ptr [ %t688, %export_owned285 ], [ %t691, %export_clone286 ]
  %t693 = insertvalue %T.CStr undef, ptr %t692, 0
  %t694 = insertvalue %T.CStr %t693, i64 %t689, 1
  ret %T.CStr %t694
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t695 = extractvalue %T.CList %arg0, 0
  %t696 = extractvalue %T.CList %arg0, 1
  %t697 = getelementptr %T.Str, ptr null, i64 %t696
  %t698 = ptrtoint ptr %t697 to i64
  %t699 = call ptr @snake_alloc(i64 %t698)
  br label %snake_list_pre288
snake_list_pre288:
  br label %snake_list_loop289
snake_list_loop289:
  %t700 = phi i64 [ 0, %snake_list_pre288 ], [ %t701, %snake_list_merge292 ]
  %t702 = icmp slt i64 %t700, %t696
  br i1 %t702, label %snake_list_body290, label %snake_list_done291
snake_list_body290:
  %t703 = getelementptr %T.CStr, ptr %t695, i64 %t700
  %t704 = load %T.CStr, ptr %t703
  %t705 = extractvalue %T.CStr %t704, 0
  %t706 = extractvalue %T.CStr %t704, 1
  %t707 = insertvalue %T.Str undef, ptr %t705, 0
  %t708 = insertvalue %T.Str %t707, i64 %t706, 1
  %t709 = insertvalue %T.Str %t708, i1 true, 2
  br label %snake_list_merge292
snake_list_merge292:
  %t710 = getelementptr %T.Str, ptr %t699, i64 %t700
  store %T.Str %t709, ptr %t710
  %t701 = add i64 %t700, 1
  br label %snake_list_loop289
snake_list_done291:
  call void @snake_free(ptr %t695)
  %t711 = insertvalue %T.L_Str undef, ptr %t699, 0
  %t712 = insertvalue %T.L_Str %t711, i64 %t696, 1
  %t713 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t712)
  %t714 = extractvalue %T.L_Str %t713, 0
  %t715 = extractvalue %T.L_Str %t713, 1
  %t716 = getelementptr %T.CStr, ptr null, i64 %t715
  %t717 = ptrtoint ptr %t716 to i64
  %t718 = call ptr @snake_alloc(i64 %t717)
  br label %cabi_list_pre293
cabi_list_pre293:
  br label %cabi_list_loop294
cabi_list_loop294:
  %t719 = phi i64 [ 0, %cabi_list_pre293 ], [ %t720, %cabi_list_merge297 ]
  %t721 = icmp slt i64 %t719, %t715
  br i1 %t721, label %cabi_list_body295, label %cabi_list_done296
cabi_list_body295:
  %t722 = getelementptr %T.Str, ptr %t714, i64 %t719
  %t723 = load %T.Str, ptr %t722
  %t724 = extractvalue %T.Str %t723, 0
  %t725 = extractvalue %T.Str %t723, 1
  %t726 = extractvalue %T.Str %t723, 2
  br i1 %t726, label %cabi_str_owned298, label %cabi_str_clone299
cabi_str_owned298:
  br label %cabi_list_merge297
cabi_str_clone299:
  %t727 = call ptr @snake_str_clone(ptr %t724, i64 %t725)
  br label %cabi_list_merge297
cabi_list_merge297:
  %t728 = phi ptr [ %t724, %cabi_str_owned298 ], [ %t727, %cabi_str_clone299 ]
  %t729 = insertvalue %T.CStr undef, ptr %t728, 0
  %t730 = insertvalue %T.CStr %t729, i64 %t725, 1
  %t731 = getelementptr %T.CStr, ptr %t718, i64 %t719
  store %T.CStr %t730, ptr %t731
  %t720 = add i64 %t719, 1
  br label %cabi_list_loop294
cabi_list_done296:
  call void @snake_free(ptr %t714)
  %t732 = insertvalue %T.CList undef, ptr %t718, 0
  %t733 = insertvalue %T.CList %t732, i64 %t715, 1
  ret %T.CList %t733
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t734 = extractvalue %T.CStr %arg0, 0
  %t735 = extractvalue %T.CStr %arg0, 1
  %t736 = insertvalue %T.Str undef, ptr %t734, 0
  %t737 = insertvalue %T.Str %t736, i64 %t735, 1
  %t738 = insertvalue %T.Str %t737, i1 false, 2
  %t739 = extractvalue %T.CStr %arg1, 0
  %t740 = extractvalue %T.CStr %arg1, 1
  %t741 = insertvalue %T.Str undef, ptr %t739, 0
  %t742 = insertvalue %T.Str %t741, i64 %t740, 1
  %t743 = insertvalue %T.Str %t742, i1 false, 2
  %t744 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t738, %T.Str %t743)
  %t745 = extractvalue %T.L_Str %t744, 0
  %t746 = extractvalue %T.L_Str %t744, 1
  %t747 = getelementptr %T.CStr, ptr null, i64 %t746
  %t748 = ptrtoint ptr %t747 to i64
  %t749 = call ptr @snake_alloc(i64 %t748)
  br label %cabi_list_pre300
cabi_list_pre300:
  br label %cabi_list_loop301
cabi_list_loop301:
  %t750 = phi i64 [ 0, %cabi_list_pre300 ], [ %t751, %cabi_list_merge304 ]
  %t752 = icmp slt i64 %t750, %t746
  br i1 %t752, label %cabi_list_body302, label %cabi_list_done303
cabi_list_body302:
  %t753 = getelementptr %T.Str, ptr %t745, i64 %t750
  %t754 = load %T.Str, ptr %t753
  %t755 = extractvalue %T.Str %t754, 0
  %t756 = extractvalue %T.Str %t754, 1
  %t757 = extractvalue %T.Str %t754, 2
  br i1 %t757, label %cabi_str_owned305, label %cabi_str_clone306
cabi_str_owned305:
  br label %cabi_list_merge304
cabi_str_clone306:
  %t758 = call ptr @snake_str_clone(ptr %t755, i64 %t756)
  br label %cabi_list_merge304
cabi_list_merge304:
  %t759 = phi ptr [ %t755, %cabi_str_owned305 ], [ %t758, %cabi_str_clone306 ]
  %t760 = insertvalue %T.CStr undef, ptr %t759, 0
  %t761 = insertvalue %T.CStr %t760, i64 %t756, 1
  %t762 = getelementptr %T.CStr, ptr %t749, i64 %t750
  store %T.CStr %t761, ptr %t762
  %t751 = add i64 %t750, 1
  br label %cabi_list_loop301
cabi_list_done303:
  call void @snake_free(ptr %t745)
  %t763 = insertvalue %T.CList undef, ptr %t749, 0
  %t764 = insertvalue %T.CList %t763, i64 %t746, 1
  ret %T.CList %t764
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t765 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t766 = extractvalue %T.L_Str %t765, 0
  %t767 = extractvalue %T.L_Str %t765, 1
  %t768 = getelementptr %T.CStr, ptr null, i64 %t767
  %t769 = ptrtoint ptr %t768 to i64
  %t770 = call ptr @snake_alloc(i64 %t769)
  br label %cabi_list_pre307
cabi_list_pre307:
  br label %cabi_list_loop308
cabi_list_loop308:
  %t771 = phi i64 [ 0, %cabi_list_pre307 ], [ %t772, %cabi_list_merge311 ]
  %t773 = icmp slt i64 %t771, %t767
  br i1 %t773, label %cabi_list_body309, label %cabi_list_done310
cabi_list_body309:
  %t774 = getelementptr %T.Str, ptr %t766, i64 %t771
  %t775 = load %T.Str, ptr %t774
  %t776 = extractvalue %T.Str %t775, 0
  %t777 = extractvalue %T.Str %t775, 1
  %t778 = extractvalue %T.Str %t775, 2
  br i1 %t778, label %cabi_str_owned312, label %cabi_str_clone313
cabi_str_owned312:
  br label %cabi_list_merge311
cabi_str_clone313:
  %t779 = call ptr @snake_str_clone(ptr %t776, i64 %t777)
  br label %cabi_list_merge311
cabi_list_merge311:
  %t780 = phi ptr [ %t776, %cabi_str_owned312 ], [ %t779, %cabi_str_clone313 ]
  %t781 = insertvalue %T.CStr undef, ptr %t780, 0
  %t782 = insertvalue %T.CStr %t781, i64 %t777, 1
  %t783 = getelementptr %T.CStr, ptr %t770, i64 %t771
  store %T.CStr %t782, ptr %t783
  %t772 = add i64 %t771, 1
  br label %cabi_list_loop308
cabi_list_done310:
  call void @snake_free(ptr %t766)
  %t784 = insertvalue %T.CList undef, ptr %t770, 0
  %t785 = insertvalue %T.CList %t784, i64 %t767, 1
  ret %T.CList %t785
}
define %T.CList @lib_a_nested_echo(%T.CList %arg0) {
entry:
  %t786 = extractvalue %T.CList %arg0, 0
  %t787 = extractvalue %T.CList %arg0, 1
  %t788 = getelementptr %T.L_Int, ptr null, i64 %t787
  %t789 = ptrtoint ptr %t788 to i64
  %t790 = call ptr @snake_alloc(i64 %t789)
  br label %snake_list_pre314
snake_list_pre314:
  br label %snake_list_loop315
snake_list_loop315:
  %t791 = phi i64 [ 0, %snake_list_pre314 ], [ %t792, %snake_list_merge318 ]
  %t793 = icmp slt i64 %t791, %t787
  br i1 %t793, label %snake_list_body316, label %snake_list_done317
snake_list_body316:
  %t794 = getelementptr %T.CList, ptr %t786, i64 %t791
  %t795 = load %T.CList, ptr %t794
  %t796 = extractvalue %T.CList %t795, 0
  %t797 = extractvalue %T.CList %t795, 1
  %t798 = insertvalue %T.L_Int undef, ptr %t796, 0
  %t799 = insertvalue %T.L_Int %t798, i64 %t797, 1
  br label %snake_list_merge318
snake_list_merge318:
  %t800 = getelementptr %T.L_Int, ptr %t790, i64 %t791
  store %T.L_Int %t799, ptr %t800
  %t792 = add i64 %t791, 1
  br label %snake_list_loop315
snake_list_done317:
  call void @snake_free(ptr %t786)
  %t801 = insertvalue %T.L_L_Int undef, ptr %t790, 0
  %t802 = insertvalue %T.L_L_Int %t801, i64 %t787, 1
  %t803 = call %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %t802)
  %t804 = extractvalue %T.L_L_Int %t803, 0
  %t805 = extractvalue %T.L_L_Int %t803, 1
  %t806 = getelementptr %T.CList, ptr null, i64 %t805
  %t807 = ptrtoint ptr %t806 to i64
  %t808 = call ptr @snake_alloc(i64 %t807)
  br label %cabi_list_pre319
cabi_list_pre319:
  br label %cabi_list_loop320
cabi_list_loop320:
  %t809 = phi i64 [ 0, %cabi_list_pre319 ], [ %t810, %cabi_list_merge323 ]
  %t811 = icmp slt i64 %t809, %t805
  br i1 %t811, label %cabi_list_body321, label %cabi_list_done322
cabi_list_body321:
  %t812 = getelementptr %T.L_Int, ptr %t804, i64 %t809
  %t813 = load %T.L_Int, ptr %t812
  %t814 = extractvalue %T.L_Int %t813, 0
  %t815 = extractvalue %T.L_Int %t813, 1
  %t816 = insertvalue %T.CList undef, ptr %t814, 0
  %t817 = insertvalue %T.CList %t816, i64 %t815, 1
  br label %cabi_list_merge323
cabi_list_merge323:
  %t818 = getelementptr %T.CList, ptr %t808, i64 %t809
  store %T.CList %t817, ptr %t818
  %t810 = add i64 %t809, 1
  br label %cabi_list_loop320
cabi_list_done322:
  call void @snake_free(ptr %t804)
  %t819 = insertvalue %T.CList undef, ptr %t808, 0
  %t820 = insertvalue %T.CList %t819, i64 %t805, 1
  ret %T.CList %t820
}
define %T.CList @lib_a_nested_make() {
entry:
  %t821 = call %T.L_L_Int @snake_fn_lib_a_nested_make()
  %t822 = extractvalue %T.L_L_Int %t821, 0
  %t823 = extractvalue %T.L_L_Int %t821, 1
  %t824 = getelementptr %T.CList, ptr null, i64 %t823
  %t825 = ptrtoint ptr %t824 to i64
  %t826 = call ptr @snake_alloc(i64 %t825)
  br label %cabi_list_pre324
cabi_list_pre324:
  br label %cabi_list_loop325
cabi_list_loop325:
  %t827 = phi i64 [ 0, %cabi_list_pre324 ], [ %t828, %cabi_list_merge328 ]
  %t829 = icmp slt i64 %t827, %t823
  br i1 %t829, label %cabi_list_body326, label %cabi_list_done327
cabi_list_body326:
  %t830 = getelementptr %T.L_Int, ptr %t822, i64 %t827
  %t831 = load %T.L_Int, ptr %t830
  %t832 = extractvalue %T.L_Int %t831, 0
  %t833 = extractvalue %T.L_Int %t831, 1
  %t834 = insertvalue %T.CList undef, ptr %t832, 0
  %t835 = insertvalue %T.CList %t834, i64 %t833, 1
  br label %cabi_list_merge328
cabi_list_merge328:
  %t836 = getelementptr %T.CList, ptr %t826, i64 %t827
  store %T.CList %t835, ptr %t836
  %t828 = add i64 %t827, 1
  br label %cabi_list_loop325
cabi_list_done327:
  call void @snake_free(ptr %t822)
  %t837 = insertvalue %T.CList undef, ptr %t826, 0
  %t838 = insertvalue %T.CList %t837, i64 %t823, 1
  ret %T.CList %t838
}
define %T.CList @lib_a_nested_str_make() {
entry:
  %t839 = call %T.L_L_Str @snake_fn_lib_a_nested_str_make()
  %t840 = extractvalue %T.L_L_Str %t839, 0
  %t841 = extractvalue %T.L_L_Str %t839, 1
  %t842 = getelementptr %T.CList, ptr null, i64 %t841
  %t843 = ptrtoint ptr %t842 to i64
  %t844 = call ptr @snake_alloc(i64 %t843)
  br label %cabi_list_pre329
cabi_list_pre329:
  br label %cabi_list_loop330
cabi_list_loop330:
  %t845 = phi i64 [ 0, %cabi_list_pre329 ], [ %t846, %cabi_list_merge333 ]
  %t847 = icmp slt i64 %t845, %t841
  br i1 %t847, label %cabi_list_body331, label %cabi_list_done332
cabi_list_body331:
  %t848 = getelementptr %T.L_Str, ptr %t840, i64 %t845
  %t849 = load %T.L_Str, ptr %t848
  %t850 = extractvalue %T.L_Str %t849, 0
  %t851 = extractvalue %T.L_Str %t849, 1
  %t852 = getelementptr %T.CStr, ptr null, i64 %t851
  %t853 = ptrtoint ptr %t852 to i64
  %t854 = call ptr @snake_alloc(i64 %t853)
  br label %cabi_list_pre334
cabi_list_pre334:
  br label %cabi_list_loop335
cabi_list_loop335:
  %t855 = phi i64 [ 0, %cabi_list_pre334 ], [ %t856, %cabi_list_merge338 ]
  %t857 = icmp slt i64 %t855, %t851
  br i1 %t857, label %cabi_list_body336, label %cabi_list_done337
cabi_list_body336:
  %t858 = getelementptr %T.Str, ptr %t850, i64 %t855
  %t859 = load %T.Str, ptr %t858
  %t860 = extractvalue %T.Str %t859, 0
  %t861 = extractvalue %T.Str %t859, 1
  %t862 = extractvalue %T.Str %t859, 2
  br i1 %t862, label %cabi_str_owned339, label %cabi_str_clone340
cabi_str_owned339:
  br label %cabi_list_merge338
cabi_str_clone340:
  %t863 = call ptr @snake_str_clone(ptr %t860, i64 %t861)
  br label %cabi_list_merge338
cabi_list_merge338:
  %t864 = phi ptr [ %t860, %cabi_str_owned339 ], [ %t863, %cabi_str_clone340 ]
  %t865 = insertvalue %T.CStr undef, ptr %t864, 0
  %t866 = insertvalue %T.CStr %t865, i64 %t861, 1
  %t867 = getelementptr %T.CStr, ptr %t854, i64 %t855
  store %T.CStr %t866, ptr %t867
  %t856 = add i64 %t855, 1
  br label %cabi_list_loop335
cabi_list_done337:
  call void @snake_free(ptr %t850)
  %t868 = insertvalue %T.CList undef, ptr %t854, 0
  %t869 = insertvalue %T.CList %t868, i64 %t851, 1
  br label %cabi_list_merge333
cabi_list_merge333:
  %t870 = getelementptr %T.CList, ptr %t844, i64 %t845
  store %T.CList %t869, ptr %t870
  %t846 = add i64 %t845, 1
  br label %cabi_list_loop330
cabi_list_done332:
  call void @snake_free(ptr %t840)
  %t871 = insertvalue %T.CList undef, ptr %t844, 0
  %t872 = insertvalue %T.CList %t871, i64 %t841, 1
  ret %T.CList %t872
}
define %T.CStr @lib_a_nested_str_join(%T.CList %arg0) {
entry:
  %t873 = extractvalue %T.CList %arg0, 0
  %t874 = extractvalue %T.CList %arg0, 1
  %t875 = getelementptr %T.L_Str, ptr null, i64 %t874
  %t876 = ptrtoint ptr %t875 to i64
  %t877 = call ptr @snake_alloc(i64 %t876)
  br label %snake_list_pre341
snake_list_pre341:
  br label %snake_list_loop342
snake_list_loop342:
  %t878 = phi i64 [ 0, %snake_list_pre341 ], [ %t879, %snake_list_merge345 ]
  %t880 = icmp slt i64 %t878, %t874
  br i1 %t880, label %snake_list_body343, label %snake_list_done344
snake_list_body343:
  %t881 = getelementptr %T.CList, ptr %t873, i64 %t878
  %t882 = load %T.CList, ptr %t881
  %t883 = extractvalue %T.CList %t882, 0
  %t884 = extractvalue %T.CList %t882, 1
  %t885 = getelementptr %T.Str, ptr null, i64 %t884
  %t886 = ptrtoint ptr %t885 to i64
  %t887 = call ptr @snake_alloc(i64 %t886)
  br label %snake_list_pre346
snake_list_pre346:
  br label %snake_list_loop347
snake_list_loop347:
  %t888 = phi i64 [ 0, %snake_list_pre346 ], [ %t889, %snake_list_merge350 ]
  %t890 = icmp slt i64 %t888, %t884
  br i1 %t890, label %snake_list_body348, label %snake_list_done349
snake_list_body348:
  %t891 = getelementptr %T.CStr, ptr %t883, i64 %t888
  %t892 = load %T.CStr, ptr %t891
  %t893 = extractvalue %T.CStr %t892, 0
  %t894 = extractvalue %T.CStr %t892, 1
  %t895 = insertvalue %T.Str undef, ptr %t893, 0
  %t896 = insertvalue %T.Str %t895, i64 %t894, 1
  %t897 = insertvalue %T.Str %t896, i1 true, 2
  br label %snake_list_merge350
snake_list_merge350:
  %t898 = getelementptr %T.Str, ptr %t887, i64 %t888
  store %T.Str %t897, ptr %t898
  %t889 = add i64 %t888, 1
  br label %snake_list_loop347
snake_list_done349:
  call void @snake_free(ptr %t883)
  %t899 = insertvalue %T.L_Str undef, ptr %t887, 0
  %t900 = insertvalue %T.L_Str %t899, i64 %t884, 1
  br label %snake_list_merge345
snake_list_merge345:
  %t901 = getelementptr %T.L_Str, ptr %t877, i64 %t878
  store %T.L_Str %t900, ptr %t901
  %t879 = add i64 %t878, 1
  br label %snake_list_loop342
snake_list_done344:
  call void @snake_free(ptr %t873)
  %t902 = insertvalue %T.L_L_Str undef, ptr %t877, 0
  %t903 = insertvalue %T.L_L_Str %t902, i64 %t874, 1
  %t904 = call %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %t903)
  %t905 = extractvalue %T.Str %t904, 0
  %t906 = extractvalue %T.Str %t904, 1
  %t907 = extractvalue %T.Str %t904, 2
  br i1 %t907, label %export_owned351, label %export_clone352
export_owned351:
  br label %export_done353
export_clone352:
  %t908 = call ptr @snake_str_clone(ptr %t905, i64 %t906)
  br label %export_done353
export_done353:
  %t909 = phi ptr [ %t905, %export_owned351 ], [ %t908, %export_clone352 ]
  %t910 = insertvalue %T.CStr undef, ptr %t909, 0
  %t911 = insertvalue %T.CStr %t910, i64 %t906, 1
  ret %T.CStr %t911
}
define %T.COption @lib_a_opt_inc(%T.COption %arg0) {
entry:
  %t912 = extractvalue %T.COption %arg0, 0
  %t913 = extractvalue %T.COption %arg0, 1
  %t914 = icmp eq i64 %t912, 0
  %t915 = select i1 %t914, i64 0, i64 1
  %t916 = select i1 %t914, i64 %t913, i64 0
  %t917 = insertvalue %T.P_O_Int_0 undef, i64 %t916, 0
  %t918 = insertvalue %T.O_Int undef, i64 %t915, 0
  %t919 = insertvalue %T.O_Int %t918, %T.P_O_Int_0 %t917, 1
  %t920 = call %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %t919)
  %t921 = extractvalue %T.O_Int %t920, 0
  %t922 = extractvalue %T.O_Int %t920, 1
  %t923 = extractvalue %T.P_O_Int_0 %t922, 0
  %t924 = icmp eq i64 %t921, 0
  %t925 = select i1 %t924, i64 0, i64 1
  %t926 = select i1 %t924, i64 %t923, i64 0
  %t927 = insertvalue %T.COption undef, i64 %t925, 0
  %t928 = insertvalue %T.COption %t927, i64 %t926, 1
  ret %T.COption %t928
}
define %T.COption @lib_a_opt_not(%T.COption %arg0) {
entry:
  %t929 = extractvalue %T.COption %arg0, 0
  %t930 = extractvalue %T.COption %arg0, 1
  %t931 = icmp eq i64 %t929, 0
  %t932 = select i1 %t931, i64 0, i64 1
  %t933 = select i1 %t931, i64 %t930, i64 0
  %t934 = icmp ne i64 %t933, 0
  %t935 = insertvalue %T.P_O_Bool_0 undef, i1 %t934, 0
  %t936 = insertvalue %T.O_Bool undef, i64 %t932, 0
  %t937 = insertvalue %T.O_Bool %t936, %T.P_O_Bool_0 %t935, 1
  %t938 = call %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %t937)
  %t939 = extractvalue %T.O_Bool %t938, 0
  %t940 = extractvalue %T.O_Bool %t938, 1
  %t941 = extractvalue %T.P_O_Bool_0 %t940, 0
  %t942 = zext i1 %t941 to i64
  %t943 = icmp eq i64 %t939, 0
  %t944 = select i1 %t943, i64 0, i64 1
  %t945 = select i1 %t943, i64 %t942, i64 0
  %t946 = insertvalue %T.COption undef, i64 %t944, 0
  %t947 = insertvalue %T.COption %t946, i64 %t945, 1
  ret %T.COption %t947
}
define i64 @lib_a_opt_str_len(ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t948 = load %T.COptionStr, ptr %arg0
  %t949 = extractvalue %T.COptionStr %t948, 0
  %t950 = extractvalue %T.COptionStr %t948, 1
  %t951 = extractvalue %T.CStr %t950, 0
  %t952 = extractvalue %T.CStr %t950, 1
  %t953 = icmp eq i64 %t949, 0
  %t954 = select i1 %t953, i64 0, i64 1
  %t955 = select i1 %t953, ptr %t951, ptr null
  %t956 = select i1 %t953, i64 %t952, i64 0
  %t957 = insertvalue %T.Str undef, ptr %t955, 0
  %t958 = insertvalue %T.Str %t957, i64 %t956, 1
  %t959 = insertvalue %T.Str %t958, i1 %t953, 2
  %t960 = insertvalue %T.P_O_Str_0 undef, %T.Str %t959, 0
  %t961 = insertvalue %T.O_Str undef, i64 %t954, 0
  %t962 = insertvalue %T.O_Str %t961, %T.P_O_Str_0 %t960, 1
  %t963 = call i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %t962)
  ret i64 %t963
}
define void @lib_a_opt_str_wrap(ptr sret(%T.COptionStr) align 8 %sret, ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t964 = load %T.COptionStr, ptr %arg0
  %t965 = extractvalue %T.COptionStr %t964, 0
  %t966 = extractvalue %T.COptionStr %t964, 1
  %t967 = extractvalue %T.CStr %t966, 0
  %t968 = extractvalue %T.CStr %t966, 1
  %t969 = icmp eq i64 %t965, 0
  %t970 = select i1 %t969, i64 0, i64 1
  %t971 = select i1 %t969, ptr %t967, ptr null
  %t972 = select i1 %t969, i64 %t968, i64 0
  %t973 = insertvalue %T.Str undef, ptr %t971, 0
  %t974 = insertvalue %T.Str %t973, i64 %t972, 1
  %t975 = insertvalue %T.Str %t974, i1 %t969, 2
  %t976 = insertvalue %T.P_O_Str_0 undef, %T.Str %t975, 0
  %t977 = insertvalue %T.O_Str undef, i64 %t970, 0
  %t978 = insertvalue %T.O_Str %t977, %T.P_O_Str_0 %t976, 1
  %t979 = call %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %t978)
  %t980 = extractvalue %T.O_Str %t979, 0
  %t981 = extractvalue %T.O_Str %t979, 1
  %t982 = extractvalue %T.P_O_Str_0 %t981, 0
  %t983 = extractvalue %T.Str %t982, 0
  %t984 = extractvalue %T.Str %t982, 1
  %t985 = extractvalue %T.Str %t982, 2
  %t986 = icmp eq i64 %t980, 0
  br i1 %t986, label %cabi_optstr_some354, label %cabi_optstr_none355
cabi_optstr_some354:
  br i1 %t985, label %cabi_optstr_owned356, label %cabi_optstr_clone357
cabi_optstr_owned356:
  br label %cabi_optstr_merge358
cabi_optstr_clone357:
  %t987 = call ptr @snake_str_clone(ptr %t983, i64 %t984)
  br label %cabi_optstr_merge358
cabi_optstr_none355:
  br label %cabi_optstr_merge358
cabi_optstr_merge358:
  %t988 = phi ptr [ %t983, %cabi_optstr_owned356 ], [ %t987, %cabi_optstr_clone357 ], [ null, %cabi_optstr_none355 ]
  %t989 = select i1 %t986, i64 %t984, i64 0
  %t990 = insertvalue %T.CStr undef, ptr %t988, 0
  %t991 = insertvalue %T.CStr %t990, i64 %t989, 1
  %t992 = select i1 %t986, i64 0, i64 1
  %t993 = insertvalue %T.COptionStr undef, i64 %t992, 0
  %t994 = insertvalue %T.COptionStr %t993, %T.CStr %t991, 1
  store %T.COptionStr %t994, ptr %sret
  ret void
}
define void @lib_a_opt_str_lit(ptr sret(%T.COptionStr) align 8 %sret) {
entry:
  %t995 = call %T.O_Str @snake_fn_lib_a_opt_str_lit()
  %t996 = extractvalue %T.O_Str %t995, 0
  %t997 = extractvalue %T.O_Str %t995, 1
  %t998 = extractvalue %T.P_O_Str_0 %t997, 0
  %t999 = extractvalue %T.Str %t998, 0
  %t1000 = extractvalue %T.Str %t998, 1
  %t1001 = extractvalue %T.Str %t998, 2
  %t1002 = icmp eq i64 %t996, 0
  br i1 %t1002, label %cabi_optstr_some359, label %cabi_optstr_none360
cabi_optstr_some359:
  br i1 %t1001, label %cabi_optstr_owned361, label %cabi_optstr_clone362
cabi_optstr_owned361:
  br label %cabi_optstr_merge363
cabi_optstr_clone362:
  %t1003 = call ptr @snake_str_clone(ptr %t999, i64 %t1000)
  br label %cabi_optstr_merge363
cabi_optstr_none360:
  br label %cabi_optstr_merge363
cabi_optstr_merge363:
  %t1004 = phi ptr [ %t999, %cabi_optstr_owned361 ], [ %t1003, %cabi_optstr_clone362 ], [ null, %cabi_optstr_none360 ]
  %t1005 = select i1 %t1002, i64 %t1000, i64 0
  %t1006 = insertvalue %T.CStr undef, ptr %t1004, 0
  %t1007 = insertvalue %T.CStr %t1006, i64 %t1005, 1
  %t1008 = select i1 %t1002, i64 0, i64 1
  %t1009 = insertvalue %T.COptionStr undef, i64 %t1008, 0
  %t1010 = insertvalue %T.COptionStr %t1009, %T.CStr %t1007, 1
  store %T.COptionStr %t1010, ptr %sret
  ret void
}
define i64 @lib_a_opt_list_len(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1011 = load %T.COptionList, ptr %arg0
  %t1012 = extractvalue %T.COptionList %t1011, 0
  %t1013 = extractvalue %T.COptionList %t1011, 1
  %t1014 = icmp eq i64 %t1012, 0
  br i1 %t1014, label %snake_optlist_some364, label %snake_optlist_none365
snake_optlist_some364:
  %t1015 = extractvalue %T.CList %t1013, 0
  %t1016 = extractvalue %T.CList %t1013, 1
  %t1017 = insertvalue %T.L_Int undef, ptr %t1015, 0
  %t1018 = insertvalue %T.L_Int %t1017, i64 %t1016, 1
  br label %snake_optlist_merge366
snake_optlist_none365:
  br label %snake_optlist_merge366
snake_optlist_merge366:
  %t1019 = phi %T.L_Int [ %t1018, %snake_optlist_some364 ], [ zeroinitializer, %snake_optlist_none365 ]
  %t1020 = select i1 %t1014, i64 0, i64 1
  %t1021 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1019, 0
  %t1022 = insertvalue %T.O_L_Int undef, i64 %t1020, 0
  %t1023 = insertvalue %T.O_L_Int %t1022, %T.P_O_L_Int_0 %t1021, 1
  %t1024 = call i64 @snake_fn_lib_a_opt_list_len(%T.O_L_Int %t1023)
  ret i64 %t1024
}
define void @lib_a_opt_list_echo(ptr sret(%T.COptionList) align 8 %sret, ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1025 = load %T.COptionList, ptr %arg0
  %t1026 = extractvalue %T.COptionList %t1025, 0
  %t1027 = extractvalue %T.COptionList %t1025, 1
  %t1028 = icmp eq i64 %t1026, 0
  br i1 %t1028, label %snake_optlist_some367, label %snake_optlist_none368
snake_optlist_some367:
  %t1029 = extractvalue %T.CList %t1027, 0
  %t1030 = extractvalue %T.CList %t1027, 1
  %t1031 = insertvalue %T.L_Int undef, ptr %t1029, 0
  %t1032 = insertvalue %T.L_Int %t1031, i64 %t1030, 1
  br label %snake_optlist_merge369
snake_optlist_none368:
  br label %snake_optlist_merge369
snake_optlist_merge369:
  %t1033 = phi %T.L_Int [ %t1032, %snake_optlist_some367 ], [ zeroinitializer, %snake_optlist_none368 ]
  %t1034 = select i1 %t1028, i64 0, i64 1
  %t1035 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1033, 0
  %t1036 = insertvalue %T.O_L_Int undef, i64 %t1034, 0
  %t1037 = insertvalue %T.O_L_Int %t1036, %T.P_O_L_Int_0 %t1035, 1
  %t1038 = call %T.O_L_Int @snake_fn_lib_a_opt_list_echo(%T.O_L_Int %t1037)
  %t1039 = extractvalue %T.O_L_Int %t1038, 0
  %t1040 = extractvalue %T.O_L_Int %t1038, 1
  %t1041 = extractvalue %T.P_O_L_Int_0 %t1040, 0
  %t1042 = icmp eq i64 %t1039, 0
  br i1 %t1042, label %cabi_optlist_some370, label %cabi_optlist_none371
cabi_optlist_some370:
  %t1043 = extractvalue %T.L_Int %t1041, 0
  %t1044 = extractvalue %T.L_Int %t1041, 1
  %t1045 = insertvalue %T.CList undef, ptr %t1043, 0
  %t1046 = insertvalue %T.CList %t1045, i64 %t1044, 1
  br label %cabi_optlist_merge372
cabi_optlist_none371:
  %t1047 = insertvalue %T.CList undef, ptr null, 0
  %t1048 = insertvalue %T.CList %t1047, i64 0, 1
  br label %cabi_optlist_merge372
cabi_optlist_merge372:
  %t1049 = phi %T.CList [ %t1046, %cabi_optlist_some370 ], [ %t1048, %cabi_optlist_none371 ]
  %t1050 = select i1 %t1042, i64 0, i64 1
  %t1051 = insertvalue %T.COptionList undef, i64 %t1050, 0
  %t1052 = insertvalue %T.COptionList %t1051, %T.CList %t1049, 1
  store %T.COptionList %t1052, ptr %sret
  ret void
}
define void @lib_a_opt_list_make(ptr sret(%T.COptionList) align 8 %sret) {
entry:
  %t1053 = call %T.O_L_Int @snake_fn_lib_a_opt_list_make()
  %t1054 = extractvalue %T.O_L_Int %t1053, 0
  %t1055 = extractvalue %T.O_L_Int %t1053, 1
  %t1056 = extractvalue %T.P_O_L_Int_0 %t1055, 0
  %t1057 = icmp eq i64 %t1054, 0
  br i1 %t1057, label %cabi_optlist_some373, label %cabi_optlist_none374
cabi_optlist_some373:
  %t1058 = extractvalue %T.L_Int %t1056, 0
  %t1059 = extractvalue %T.L_Int %t1056, 1
  %t1060 = insertvalue %T.CList undef, ptr %t1058, 0
  %t1061 = insertvalue %T.CList %t1060, i64 %t1059, 1
  br label %cabi_optlist_merge375
cabi_optlist_none374:
  %t1062 = insertvalue %T.CList undef, ptr null, 0
  %t1063 = insertvalue %T.CList %t1062, i64 0, 1
  br label %cabi_optlist_merge375
cabi_optlist_merge375:
  %t1064 = phi %T.CList [ %t1061, %cabi_optlist_some373 ], [ %t1063, %cabi_optlist_none374 ]
  %t1065 = select i1 %t1057, i64 0, i64 1
  %t1066 = insertvalue %T.COptionList undef, i64 %t1065, 0
  %t1067 = insertvalue %T.COptionList %t1066, %T.CList %t1064, 1
  store %T.COptionList %t1067, ptr %sret
  ret void
}
define %T.CStr @lib_a_opt_str_list_join(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1068 = load %T.COptionList, ptr %arg0
  %t1069 = extractvalue %T.COptionList %t1068, 0
  %t1070 = extractvalue %T.COptionList %t1068, 1
  %t1071 = icmp eq i64 %t1069, 0
  br i1 %t1071, label %snake_optlist_some376, label %snake_optlist_none377
snake_optlist_some376:
  %t1072 = extractvalue %T.CList %t1070, 0
  %t1073 = extractvalue %T.CList %t1070, 1
  %t1074 = getelementptr %T.Str, ptr null, i64 %t1073
  %t1075 = ptrtoint ptr %t1074 to i64
  %t1076 = call ptr @snake_alloc(i64 %t1075)
  br label %snake_list_pre379
snake_list_pre379:
  br label %snake_list_loop380
snake_list_loop380:
  %t1077 = phi i64 [ 0, %snake_list_pre379 ], [ %t1078, %snake_list_merge383 ]
  %t1079 = icmp slt i64 %t1077, %t1073
  br i1 %t1079, label %snake_list_body381, label %snake_list_done382
snake_list_body381:
  %t1080 = getelementptr %T.CStr, ptr %t1072, i64 %t1077
  %t1081 = load %T.CStr, ptr %t1080
  %t1082 = extractvalue %T.CStr %t1081, 0
  %t1083 = extractvalue %T.CStr %t1081, 1
  %t1084 = insertvalue %T.Str undef, ptr %t1082, 0
  %t1085 = insertvalue %T.Str %t1084, i64 %t1083, 1
  %t1086 = insertvalue %T.Str %t1085, i1 true, 2
  br label %snake_list_merge383
snake_list_merge383:
  %t1087 = getelementptr %T.Str, ptr %t1076, i64 %t1077
  store %T.Str %t1086, ptr %t1087
  %t1078 = add i64 %t1077, 1
  br label %snake_list_loop380
snake_list_done382:
  call void @snake_free(ptr %t1072)
  %t1088 = insertvalue %T.L_Str undef, ptr %t1076, 0
  %t1089 = insertvalue %T.L_Str %t1088, i64 %t1073, 1
  br label %snake_optlist_merge378
snake_optlist_none377:
  br label %snake_optlist_merge378
snake_optlist_merge378:
  %t1090 = phi %T.L_Str [ %t1089, %snake_list_done382 ], [ zeroinitializer, %snake_optlist_none377 ]
  %t1091 = select i1 %t1071, i64 0, i64 1
  %t1092 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %t1090, 0
  %t1093 = insertvalue %T.O_L_Str undef, i64 %t1091, 0
  %t1094 = insertvalue %T.O_L_Str %t1093, %T.P_O_L_Str_0 %t1092, 1
  %t1095 = call %T.Str @snake_fn_lib_a_opt_str_list_join(%T.O_L_Str %t1094)
  %t1096 = extractvalue %T.Str %t1095, 0
  %t1097 = extractvalue %T.Str %t1095, 1
  %t1098 = extractvalue %T.Str %t1095, 2
  br i1 %t1098, label %export_owned384, label %export_clone385
export_owned384:
  br label %export_done386
export_clone385:
  %t1099 = call ptr @snake_str_clone(ptr %t1096, i64 %t1097)
  br label %export_done386
export_done386:
  %t1100 = phi ptr [ %t1096, %export_owned384 ], [ %t1099, %export_clone385 ]
  %t1101 = insertvalue %T.CStr undef, ptr %t1100, 0
  %t1102 = insertvalue %T.CStr %t1101, i64 %t1097, 1
  ret %T.CStr %t1102
}
