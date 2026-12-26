; ModuleID = 'snake'
source_filename = "snake"

target triple = "x86_64-pc-linux-gnu"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
%T.COptionList = type { i64, %T.CList }
%T.CResult = type { i64, i64 }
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
%T.P_R_Int_Bool_0 = type { i64 }
%T.P_R_Int_Bool_1 = type { i1 }
%T.R_Int_Bool = type { i64, %T.P_R_Int_Bool_0, %T.P_R_Int_Bool_1 }
%T.P_R_Int_Int_0 = type { i64 }
%T.P_R_Int_Int_1 = type { i64 }
%T.R_Int_Int = type { i64, %T.P_R_Int_Int_0, %T.P_R_Int_Int_1 }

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
@.trap.14 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:116:25: runtime error: integer overflow in `+`", align 1
@.trap.15 = private unnamed_addr constant [74 x i8] c"tests/rust_to_snake/a.snake:123:25: runtime error: integer overflow in `*`", align 1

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
define internal %T.R_Int_Int @snake_fn_lib_a_res_inc(%T.R_Int_Int %arg0) {
entry:
  %l0 = alloca %T.R_Int_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca %T.R_Int_Int
  %l4 = alloca i64
  %l5 = alloca %T.R_Int_Int
  %l6 = alloca %T.R_Int_Int
  %l7 = alloca %T.R_Int_Int
  %l8 = alloca %T.R_Int_Int
  store %T.R_Int_Int %arg0, ptr %l0
  %t633 = load %T.R_Int_Int, ptr %l0
  store %T.R_Int_Int %t633, ptr %l3
  %t634 = load %T.R_Int_Int, ptr %l3
  %t635 = extractvalue %T.R_Int_Int %t634, 0
  %t636 = icmp eq i64 %t635, 0
  br i1 %t636, label %match_arm275, label %match_next276
match_arm275:
  %t637 = extractvalue %T.R_Int_Int %t634, 1
  %t638 = extractvalue %T.P_R_Int_Int_0 %t637, 0
  store i64 %t638, ptr %l1
  %t639 = load i64, ptr %l1
  %t640 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t639, i64 1)
  %t641 = extractvalue { i64, i1 } %t640, 0
  %t642 = extractvalue { i64, i1 } %t640, 1
  br i1 %t642, label %trap277, label %ok278
trap277:
  call void @snake_abort(ptr @.trap.14, i64 74)
  unreachable
ok278:
  store i64 %t641, ptr %l4
  %t643 = load i64, ptr %l4
  %t644 = insertvalue %T.P_R_Int_Int_0 undef, i64 %t643, 0
  %t645 = insertvalue %T.R_Int_Int undef, i64 0, 0
  %t646 = insertvalue %T.R_Int_Int %t645, %T.P_R_Int_Int_0 %t644, 1
  store %T.R_Int_Int %t646, ptr %l5
  %t647 = load %T.R_Int_Int, ptr %l5
  store %T.R_Int_Int %t647, ptr %l6
  %t648 = load %T.R_Int_Int, ptr %l6
  ret %T.R_Int_Int %t648
match_next276:
  br label %match_arm279
match_arm279:
  %t649 = extractvalue %T.R_Int_Int %t634, 2
  %t650 = extractvalue %T.P_R_Int_Int_1 %t649, 0
  store i64 %t650, ptr %l2
  %t651 = load i64, ptr %l2
  %t652 = insertvalue %T.P_R_Int_Int_1 undef, i64 %t651, 0
  %t653 = insertvalue %T.R_Int_Int undef, i64 1, 0
  %t654 = insertvalue %T.R_Int_Int %t653, %T.P_R_Int_Int_1 %t652, 2
  store %T.R_Int_Int %t654, ptr %l7
  %t655 = load %T.R_Int_Int, ptr %l7
  store %T.R_Int_Int %t655, ptr %l8
  %t656 = load %T.R_Int_Int, ptr %l8
  ret %T.R_Int_Int %t656
}
define internal %T.R_Int_Bool @snake_fn_lib_a_res_mixed(%T.R_Int_Bool %arg0) {
entry:
  %l0 = alloca %T.R_Int_Bool
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca %T.R_Int_Bool
  %l4 = alloca i64
  %l5 = alloca %T.R_Int_Bool
  %l6 = alloca %T.R_Int_Bool
  %l7 = alloca i1
  %l8 = alloca %T.R_Int_Bool
  %l9 = alloca %T.R_Int_Bool
  store %T.R_Int_Bool %arg0, ptr %l0
  %t657 = load %T.R_Int_Bool, ptr %l0
  store %T.R_Int_Bool %t657, ptr %l3
  %t658 = load %T.R_Int_Bool, ptr %l3
  %t659 = extractvalue %T.R_Int_Bool %t658, 0
  %t660 = icmp eq i64 %t659, 0
  br i1 %t660, label %match_arm281, label %match_next282
match_arm281:
  %t661 = extractvalue %T.R_Int_Bool %t658, 1
  %t662 = extractvalue %T.P_R_Int_Bool_0 %t661, 0
  store i64 %t662, ptr %l1
  %t663 = load i64, ptr %l1
  %t664 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t663, i64 2)
  %t665 = extractvalue { i64, i1 } %t664, 0
  %t666 = extractvalue { i64, i1 } %t664, 1
  br i1 %t666, label %trap283, label %ok284
trap283:
  call void @snake_abort(ptr @.trap.15, i64 74)
  unreachable
ok284:
  store i64 %t665, ptr %l4
  %t667 = load i64, ptr %l4
  %t668 = insertvalue %T.P_R_Int_Bool_0 undef, i64 %t667, 0
  %t669 = insertvalue %T.R_Int_Bool undef, i64 0, 0
  %t670 = insertvalue %T.R_Int_Bool %t669, %T.P_R_Int_Bool_0 %t668, 1
  store %T.R_Int_Bool %t670, ptr %l5
  %t671 = load %T.R_Int_Bool, ptr %l5
  store %T.R_Int_Bool %t671, ptr %l6
  %t672 = load %T.R_Int_Bool, ptr %l6
  ret %T.R_Int_Bool %t672
match_next282:
  br label %match_arm285
match_arm285:
  %t673 = extractvalue %T.R_Int_Bool %t658, 2
  %t674 = extractvalue %T.P_R_Int_Bool_1 %t673, 0
  store i1 %t674, ptr %l2
  %t675 = load i1, ptr %l2
  %t676 = xor i1 %t675, true
  store i1 %t676, ptr %l7
  %t677 = load i1, ptr %l7
  %t678 = insertvalue %T.P_R_Int_Bool_1 undef, i1 %t677, 0
  %t679 = insertvalue %T.R_Int_Bool undef, i64 1, 0
  %t680 = insertvalue %T.R_Int_Bool %t679, %T.P_R_Int_Bool_1 %t678, 2
  store %T.R_Int_Bool %t680, ptr %l8
  %t681 = load %T.R_Int_Bool, ptr %l8
  store %T.R_Int_Bool %t681, ptr %l9
  %t682 = load %T.R_Int_Bool, ptr %l9
  ret %T.R_Int_Bool %t682
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t683 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t683
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t684 = extractvalue %T.CStr %arg0, 0
  %t685 = extractvalue %T.CStr %arg0, 1
  %t686 = insertvalue %T.Str undef, ptr %t684, 0
  %t687 = insertvalue %T.Str %t686, i64 %t685, 1
  %t688 = insertvalue %T.Str %t687, i1 false, 2
  %t689 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t688)
  %t690 = extractvalue %T.Str %t689, 0
  %t691 = extractvalue %T.Str %t689, 1
  %t692 = extractvalue %T.Str %t689, 2
  br i1 %t692, label %export_owned286, label %export_clone287
export_owned286:
  br label %export_done288
export_clone287:
  %t693 = call ptr @snake_str_clone(ptr %t690, i64 %t691)
  br label %export_done288
export_done288:
  %t694 = phi ptr [ %t690, %export_owned286 ], [ %t693, %export_clone287 ]
  %t695 = insertvalue %T.CStr undef, ptr %t694, 0
  %t696 = insertvalue %T.CStr %t695, i64 %t691, 1
  ret %T.CStr %t696
}
define %T.CStr @lib_a_lit() {
entry:
  %t697 = call %T.Str @snake_fn_lib_a_lit()
  %t698 = extractvalue %T.Str %t697, 0
  %t699 = extractvalue %T.Str %t697, 1
  %t700 = extractvalue %T.Str %t697, 2
  br i1 %t700, label %export_owned289, label %export_clone290
export_owned289:
  br label %export_done291
export_clone290:
  %t701 = call ptr @snake_str_clone(ptr %t698, i64 %t699)
  br label %export_done291
export_done291:
  %t702 = phi ptr [ %t698, %export_owned289 ], [ %t701, %export_clone290 ]
  %t703 = insertvalue %T.CStr undef, ptr %t702, 0
  %t704 = insertvalue %T.CStr %t703, i64 %t699, 1
  ret %T.CStr %t704
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t705 = extractvalue %T.CList %arg0, 0
  %t706 = extractvalue %T.CList %arg0, 1
  %t707 = insertvalue %T.L_Int undef, ptr %t705, 0
  %t708 = insertvalue %T.L_Int %t707, i64 %t706, 1
  %t709 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t708)
  ret i64 %t709
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t710 = extractvalue %T.CList %arg0, 0
  %t711 = extractvalue %T.CList %arg0, 1
  %t712 = insertvalue %T.L_Int undef, ptr %t710, 0
  %t713 = insertvalue %T.L_Int %t712, i64 %t711, 1
  %t714 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t713)
  %t715 = extractvalue %T.L_Int %t714, 0
  %t716 = extractvalue %T.L_Int %t714, 1
  %t717 = insertvalue %T.CList undef, ptr %t715, 0
  %t718 = insertvalue %T.CList %t717, i64 %t716, 1
  ret %T.CList %t718
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t719 = extractvalue %T.CList %arg0, 0
  %t720 = extractvalue %T.CList %arg0, 1
  %t721 = getelementptr %T.Str, ptr null, i64 %t720
  %t722 = ptrtoint ptr %t721 to i64
  %t723 = call ptr @snake_alloc(i64 %t722)
  br label %snake_list_pre292
snake_list_pre292:
  br label %snake_list_loop293
snake_list_loop293:
  %t724 = phi i64 [ 0, %snake_list_pre292 ], [ %t725, %snake_list_merge296 ]
  %t726 = icmp slt i64 %t724, %t720
  br i1 %t726, label %snake_list_body294, label %snake_list_done295
snake_list_body294:
  %t727 = getelementptr %T.CStr, ptr %t719, i64 %t724
  %t728 = load %T.CStr, ptr %t727
  %t729 = extractvalue %T.CStr %t728, 0
  %t730 = extractvalue %T.CStr %t728, 1
  %t731 = insertvalue %T.Str undef, ptr %t729, 0
  %t732 = insertvalue %T.Str %t731, i64 %t730, 1
  %t733 = insertvalue %T.Str %t732, i1 true, 2
  br label %snake_list_merge296
snake_list_merge296:
  %t734 = getelementptr %T.Str, ptr %t723, i64 %t724
  store %T.Str %t733, ptr %t734
  %t725 = add i64 %t724, 1
  br label %snake_list_loop293
snake_list_done295:
  call void @snake_free(ptr %t719)
  %t735 = insertvalue %T.L_Str undef, ptr %t723, 0
  %t736 = insertvalue %T.L_Str %t735, i64 %t720, 1
  %t737 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t736)
  %t738 = extractvalue %T.Str %t737, 0
  %t739 = extractvalue %T.Str %t737, 1
  %t740 = extractvalue %T.Str %t737, 2
  br i1 %t740, label %export_owned297, label %export_clone298
export_owned297:
  br label %export_done299
export_clone298:
  %t741 = call ptr @snake_str_clone(ptr %t738, i64 %t739)
  br label %export_done299
export_done299:
  %t742 = phi ptr [ %t738, %export_owned297 ], [ %t741, %export_clone298 ]
  %t743 = insertvalue %T.CStr undef, ptr %t742, 0
  %t744 = insertvalue %T.CStr %t743, i64 %t739, 1
  ret %T.CStr %t744
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t745 = extractvalue %T.CList %arg0, 0
  %t746 = extractvalue %T.CList %arg0, 1
  %t747 = getelementptr %T.Str, ptr null, i64 %t746
  %t748 = ptrtoint ptr %t747 to i64
  %t749 = call ptr @snake_alloc(i64 %t748)
  br label %snake_list_pre300
snake_list_pre300:
  br label %snake_list_loop301
snake_list_loop301:
  %t750 = phi i64 [ 0, %snake_list_pre300 ], [ %t751, %snake_list_merge304 ]
  %t752 = icmp slt i64 %t750, %t746
  br i1 %t752, label %snake_list_body302, label %snake_list_done303
snake_list_body302:
  %t753 = getelementptr %T.CStr, ptr %t745, i64 %t750
  %t754 = load %T.CStr, ptr %t753
  %t755 = extractvalue %T.CStr %t754, 0
  %t756 = extractvalue %T.CStr %t754, 1
  %t757 = insertvalue %T.Str undef, ptr %t755, 0
  %t758 = insertvalue %T.Str %t757, i64 %t756, 1
  %t759 = insertvalue %T.Str %t758, i1 true, 2
  br label %snake_list_merge304
snake_list_merge304:
  %t760 = getelementptr %T.Str, ptr %t749, i64 %t750
  store %T.Str %t759, ptr %t760
  %t751 = add i64 %t750, 1
  br label %snake_list_loop301
snake_list_done303:
  call void @snake_free(ptr %t745)
  %t761 = insertvalue %T.L_Str undef, ptr %t749, 0
  %t762 = insertvalue %T.L_Str %t761, i64 %t746, 1
  %t763 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t762)
  %t764 = extractvalue %T.L_Str %t763, 0
  %t765 = extractvalue %T.L_Str %t763, 1
  %t766 = getelementptr %T.CStr, ptr null, i64 %t765
  %t767 = ptrtoint ptr %t766 to i64
  %t768 = call ptr @snake_alloc(i64 %t767)
  br label %cabi_list_pre305
cabi_list_pre305:
  br label %cabi_list_loop306
cabi_list_loop306:
  %t769 = phi i64 [ 0, %cabi_list_pre305 ], [ %t770, %cabi_list_merge309 ]
  %t771 = icmp slt i64 %t769, %t765
  br i1 %t771, label %cabi_list_body307, label %cabi_list_done308
cabi_list_body307:
  %t772 = getelementptr %T.Str, ptr %t764, i64 %t769
  %t773 = load %T.Str, ptr %t772
  %t774 = extractvalue %T.Str %t773, 0
  %t775 = extractvalue %T.Str %t773, 1
  %t776 = extractvalue %T.Str %t773, 2
  br i1 %t776, label %cabi_str_owned310, label %cabi_str_clone311
cabi_str_owned310:
  br label %cabi_list_merge309
cabi_str_clone311:
  %t777 = call ptr @snake_str_clone(ptr %t774, i64 %t775)
  br label %cabi_list_merge309
cabi_list_merge309:
  %t778 = phi ptr [ %t774, %cabi_str_owned310 ], [ %t777, %cabi_str_clone311 ]
  %t779 = insertvalue %T.CStr undef, ptr %t778, 0
  %t780 = insertvalue %T.CStr %t779, i64 %t775, 1
  %t781 = getelementptr %T.CStr, ptr %t768, i64 %t769
  store %T.CStr %t780, ptr %t781
  %t770 = add i64 %t769, 1
  br label %cabi_list_loop306
cabi_list_done308:
  call void @snake_free(ptr %t764)
  %t782 = insertvalue %T.CList undef, ptr %t768, 0
  %t783 = insertvalue %T.CList %t782, i64 %t765, 1
  ret %T.CList %t783
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t784 = extractvalue %T.CStr %arg0, 0
  %t785 = extractvalue %T.CStr %arg0, 1
  %t786 = insertvalue %T.Str undef, ptr %t784, 0
  %t787 = insertvalue %T.Str %t786, i64 %t785, 1
  %t788 = insertvalue %T.Str %t787, i1 false, 2
  %t789 = extractvalue %T.CStr %arg1, 0
  %t790 = extractvalue %T.CStr %arg1, 1
  %t791 = insertvalue %T.Str undef, ptr %t789, 0
  %t792 = insertvalue %T.Str %t791, i64 %t790, 1
  %t793 = insertvalue %T.Str %t792, i1 false, 2
  %t794 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t788, %T.Str %t793)
  %t795 = extractvalue %T.L_Str %t794, 0
  %t796 = extractvalue %T.L_Str %t794, 1
  %t797 = getelementptr %T.CStr, ptr null, i64 %t796
  %t798 = ptrtoint ptr %t797 to i64
  %t799 = call ptr @snake_alloc(i64 %t798)
  br label %cabi_list_pre312
cabi_list_pre312:
  br label %cabi_list_loop313
cabi_list_loop313:
  %t800 = phi i64 [ 0, %cabi_list_pre312 ], [ %t801, %cabi_list_merge316 ]
  %t802 = icmp slt i64 %t800, %t796
  br i1 %t802, label %cabi_list_body314, label %cabi_list_done315
cabi_list_body314:
  %t803 = getelementptr %T.Str, ptr %t795, i64 %t800
  %t804 = load %T.Str, ptr %t803
  %t805 = extractvalue %T.Str %t804, 0
  %t806 = extractvalue %T.Str %t804, 1
  %t807 = extractvalue %T.Str %t804, 2
  br i1 %t807, label %cabi_str_owned317, label %cabi_str_clone318
cabi_str_owned317:
  br label %cabi_list_merge316
cabi_str_clone318:
  %t808 = call ptr @snake_str_clone(ptr %t805, i64 %t806)
  br label %cabi_list_merge316
cabi_list_merge316:
  %t809 = phi ptr [ %t805, %cabi_str_owned317 ], [ %t808, %cabi_str_clone318 ]
  %t810 = insertvalue %T.CStr undef, ptr %t809, 0
  %t811 = insertvalue %T.CStr %t810, i64 %t806, 1
  %t812 = getelementptr %T.CStr, ptr %t799, i64 %t800
  store %T.CStr %t811, ptr %t812
  %t801 = add i64 %t800, 1
  br label %cabi_list_loop313
cabi_list_done315:
  call void @snake_free(ptr %t795)
  %t813 = insertvalue %T.CList undef, ptr %t799, 0
  %t814 = insertvalue %T.CList %t813, i64 %t796, 1
  ret %T.CList %t814
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t815 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t816 = extractvalue %T.L_Str %t815, 0
  %t817 = extractvalue %T.L_Str %t815, 1
  %t818 = getelementptr %T.CStr, ptr null, i64 %t817
  %t819 = ptrtoint ptr %t818 to i64
  %t820 = call ptr @snake_alloc(i64 %t819)
  br label %cabi_list_pre319
cabi_list_pre319:
  br label %cabi_list_loop320
cabi_list_loop320:
  %t821 = phi i64 [ 0, %cabi_list_pre319 ], [ %t822, %cabi_list_merge323 ]
  %t823 = icmp slt i64 %t821, %t817
  br i1 %t823, label %cabi_list_body321, label %cabi_list_done322
cabi_list_body321:
  %t824 = getelementptr %T.Str, ptr %t816, i64 %t821
  %t825 = load %T.Str, ptr %t824
  %t826 = extractvalue %T.Str %t825, 0
  %t827 = extractvalue %T.Str %t825, 1
  %t828 = extractvalue %T.Str %t825, 2
  br i1 %t828, label %cabi_str_owned324, label %cabi_str_clone325
cabi_str_owned324:
  br label %cabi_list_merge323
cabi_str_clone325:
  %t829 = call ptr @snake_str_clone(ptr %t826, i64 %t827)
  br label %cabi_list_merge323
cabi_list_merge323:
  %t830 = phi ptr [ %t826, %cabi_str_owned324 ], [ %t829, %cabi_str_clone325 ]
  %t831 = insertvalue %T.CStr undef, ptr %t830, 0
  %t832 = insertvalue %T.CStr %t831, i64 %t827, 1
  %t833 = getelementptr %T.CStr, ptr %t820, i64 %t821
  store %T.CStr %t832, ptr %t833
  %t822 = add i64 %t821, 1
  br label %cabi_list_loop320
cabi_list_done322:
  call void @snake_free(ptr %t816)
  %t834 = insertvalue %T.CList undef, ptr %t820, 0
  %t835 = insertvalue %T.CList %t834, i64 %t817, 1
  ret %T.CList %t835
}
define %T.CList @lib_a_nested_echo(%T.CList %arg0) {
entry:
  %t836 = extractvalue %T.CList %arg0, 0
  %t837 = extractvalue %T.CList %arg0, 1
  %t838 = getelementptr %T.L_Int, ptr null, i64 %t837
  %t839 = ptrtoint ptr %t838 to i64
  %t840 = call ptr @snake_alloc(i64 %t839)
  br label %snake_list_pre326
snake_list_pre326:
  br label %snake_list_loop327
snake_list_loop327:
  %t841 = phi i64 [ 0, %snake_list_pre326 ], [ %t842, %snake_list_merge330 ]
  %t843 = icmp slt i64 %t841, %t837
  br i1 %t843, label %snake_list_body328, label %snake_list_done329
snake_list_body328:
  %t844 = getelementptr %T.CList, ptr %t836, i64 %t841
  %t845 = load %T.CList, ptr %t844
  %t846 = extractvalue %T.CList %t845, 0
  %t847 = extractvalue %T.CList %t845, 1
  %t848 = insertvalue %T.L_Int undef, ptr %t846, 0
  %t849 = insertvalue %T.L_Int %t848, i64 %t847, 1
  br label %snake_list_merge330
snake_list_merge330:
  %t850 = getelementptr %T.L_Int, ptr %t840, i64 %t841
  store %T.L_Int %t849, ptr %t850
  %t842 = add i64 %t841, 1
  br label %snake_list_loop327
snake_list_done329:
  call void @snake_free(ptr %t836)
  %t851 = insertvalue %T.L_L_Int undef, ptr %t840, 0
  %t852 = insertvalue %T.L_L_Int %t851, i64 %t837, 1
  %t853 = call %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %t852)
  %t854 = extractvalue %T.L_L_Int %t853, 0
  %t855 = extractvalue %T.L_L_Int %t853, 1
  %t856 = getelementptr %T.CList, ptr null, i64 %t855
  %t857 = ptrtoint ptr %t856 to i64
  %t858 = call ptr @snake_alloc(i64 %t857)
  br label %cabi_list_pre331
cabi_list_pre331:
  br label %cabi_list_loop332
cabi_list_loop332:
  %t859 = phi i64 [ 0, %cabi_list_pre331 ], [ %t860, %cabi_list_merge335 ]
  %t861 = icmp slt i64 %t859, %t855
  br i1 %t861, label %cabi_list_body333, label %cabi_list_done334
cabi_list_body333:
  %t862 = getelementptr %T.L_Int, ptr %t854, i64 %t859
  %t863 = load %T.L_Int, ptr %t862
  %t864 = extractvalue %T.L_Int %t863, 0
  %t865 = extractvalue %T.L_Int %t863, 1
  %t866 = insertvalue %T.CList undef, ptr %t864, 0
  %t867 = insertvalue %T.CList %t866, i64 %t865, 1
  br label %cabi_list_merge335
cabi_list_merge335:
  %t868 = getelementptr %T.CList, ptr %t858, i64 %t859
  store %T.CList %t867, ptr %t868
  %t860 = add i64 %t859, 1
  br label %cabi_list_loop332
cabi_list_done334:
  call void @snake_free(ptr %t854)
  %t869 = insertvalue %T.CList undef, ptr %t858, 0
  %t870 = insertvalue %T.CList %t869, i64 %t855, 1
  ret %T.CList %t870
}
define %T.CList @lib_a_nested_make() {
entry:
  %t871 = call %T.L_L_Int @snake_fn_lib_a_nested_make()
  %t872 = extractvalue %T.L_L_Int %t871, 0
  %t873 = extractvalue %T.L_L_Int %t871, 1
  %t874 = getelementptr %T.CList, ptr null, i64 %t873
  %t875 = ptrtoint ptr %t874 to i64
  %t876 = call ptr @snake_alloc(i64 %t875)
  br label %cabi_list_pre336
cabi_list_pre336:
  br label %cabi_list_loop337
cabi_list_loop337:
  %t877 = phi i64 [ 0, %cabi_list_pre336 ], [ %t878, %cabi_list_merge340 ]
  %t879 = icmp slt i64 %t877, %t873
  br i1 %t879, label %cabi_list_body338, label %cabi_list_done339
cabi_list_body338:
  %t880 = getelementptr %T.L_Int, ptr %t872, i64 %t877
  %t881 = load %T.L_Int, ptr %t880
  %t882 = extractvalue %T.L_Int %t881, 0
  %t883 = extractvalue %T.L_Int %t881, 1
  %t884 = insertvalue %T.CList undef, ptr %t882, 0
  %t885 = insertvalue %T.CList %t884, i64 %t883, 1
  br label %cabi_list_merge340
cabi_list_merge340:
  %t886 = getelementptr %T.CList, ptr %t876, i64 %t877
  store %T.CList %t885, ptr %t886
  %t878 = add i64 %t877, 1
  br label %cabi_list_loop337
cabi_list_done339:
  call void @snake_free(ptr %t872)
  %t887 = insertvalue %T.CList undef, ptr %t876, 0
  %t888 = insertvalue %T.CList %t887, i64 %t873, 1
  ret %T.CList %t888
}
define %T.CList @lib_a_nested_str_make() {
entry:
  %t889 = call %T.L_L_Str @snake_fn_lib_a_nested_str_make()
  %t890 = extractvalue %T.L_L_Str %t889, 0
  %t891 = extractvalue %T.L_L_Str %t889, 1
  %t892 = getelementptr %T.CList, ptr null, i64 %t891
  %t893 = ptrtoint ptr %t892 to i64
  %t894 = call ptr @snake_alloc(i64 %t893)
  br label %cabi_list_pre341
cabi_list_pre341:
  br label %cabi_list_loop342
cabi_list_loop342:
  %t895 = phi i64 [ 0, %cabi_list_pre341 ], [ %t896, %cabi_list_merge345 ]
  %t897 = icmp slt i64 %t895, %t891
  br i1 %t897, label %cabi_list_body343, label %cabi_list_done344
cabi_list_body343:
  %t898 = getelementptr %T.L_Str, ptr %t890, i64 %t895
  %t899 = load %T.L_Str, ptr %t898
  %t900 = extractvalue %T.L_Str %t899, 0
  %t901 = extractvalue %T.L_Str %t899, 1
  %t902 = getelementptr %T.CStr, ptr null, i64 %t901
  %t903 = ptrtoint ptr %t902 to i64
  %t904 = call ptr @snake_alloc(i64 %t903)
  br label %cabi_list_pre346
cabi_list_pre346:
  br label %cabi_list_loop347
cabi_list_loop347:
  %t905 = phi i64 [ 0, %cabi_list_pre346 ], [ %t906, %cabi_list_merge350 ]
  %t907 = icmp slt i64 %t905, %t901
  br i1 %t907, label %cabi_list_body348, label %cabi_list_done349
cabi_list_body348:
  %t908 = getelementptr %T.Str, ptr %t900, i64 %t905
  %t909 = load %T.Str, ptr %t908
  %t910 = extractvalue %T.Str %t909, 0
  %t911 = extractvalue %T.Str %t909, 1
  %t912 = extractvalue %T.Str %t909, 2
  br i1 %t912, label %cabi_str_owned351, label %cabi_str_clone352
cabi_str_owned351:
  br label %cabi_list_merge350
cabi_str_clone352:
  %t913 = call ptr @snake_str_clone(ptr %t910, i64 %t911)
  br label %cabi_list_merge350
cabi_list_merge350:
  %t914 = phi ptr [ %t910, %cabi_str_owned351 ], [ %t913, %cabi_str_clone352 ]
  %t915 = insertvalue %T.CStr undef, ptr %t914, 0
  %t916 = insertvalue %T.CStr %t915, i64 %t911, 1
  %t917 = getelementptr %T.CStr, ptr %t904, i64 %t905
  store %T.CStr %t916, ptr %t917
  %t906 = add i64 %t905, 1
  br label %cabi_list_loop347
cabi_list_done349:
  call void @snake_free(ptr %t900)
  %t918 = insertvalue %T.CList undef, ptr %t904, 0
  %t919 = insertvalue %T.CList %t918, i64 %t901, 1
  br label %cabi_list_merge345
cabi_list_merge345:
  %t920 = getelementptr %T.CList, ptr %t894, i64 %t895
  store %T.CList %t919, ptr %t920
  %t896 = add i64 %t895, 1
  br label %cabi_list_loop342
cabi_list_done344:
  call void @snake_free(ptr %t890)
  %t921 = insertvalue %T.CList undef, ptr %t894, 0
  %t922 = insertvalue %T.CList %t921, i64 %t891, 1
  ret %T.CList %t922
}
define %T.CStr @lib_a_nested_str_join(%T.CList %arg0) {
entry:
  %t923 = extractvalue %T.CList %arg0, 0
  %t924 = extractvalue %T.CList %arg0, 1
  %t925 = getelementptr %T.L_Str, ptr null, i64 %t924
  %t926 = ptrtoint ptr %t925 to i64
  %t927 = call ptr @snake_alloc(i64 %t926)
  br label %snake_list_pre353
snake_list_pre353:
  br label %snake_list_loop354
snake_list_loop354:
  %t928 = phi i64 [ 0, %snake_list_pre353 ], [ %t929, %snake_list_merge357 ]
  %t930 = icmp slt i64 %t928, %t924
  br i1 %t930, label %snake_list_body355, label %snake_list_done356
snake_list_body355:
  %t931 = getelementptr %T.CList, ptr %t923, i64 %t928
  %t932 = load %T.CList, ptr %t931
  %t933 = extractvalue %T.CList %t932, 0
  %t934 = extractvalue %T.CList %t932, 1
  %t935 = getelementptr %T.Str, ptr null, i64 %t934
  %t936 = ptrtoint ptr %t935 to i64
  %t937 = call ptr @snake_alloc(i64 %t936)
  br label %snake_list_pre358
snake_list_pre358:
  br label %snake_list_loop359
snake_list_loop359:
  %t938 = phi i64 [ 0, %snake_list_pre358 ], [ %t939, %snake_list_merge362 ]
  %t940 = icmp slt i64 %t938, %t934
  br i1 %t940, label %snake_list_body360, label %snake_list_done361
snake_list_body360:
  %t941 = getelementptr %T.CStr, ptr %t933, i64 %t938
  %t942 = load %T.CStr, ptr %t941
  %t943 = extractvalue %T.CStr %t942, 0
  %t944 = extractvalue %T.CStr %t942, 1
  %t945 = insertvalue %T.Str undef, ptr %t943, 0
  %t946 = insertvalue %T.Str %t945, i64 %t944, 1
  %t947 = insertvalue %T.Str %t946, i1 true, 2
  br label %snake_list_merge362
snake_list_merge362:
  %t948 = getelementptr %T.Str, ptr %t937, i64 %t938
  store %T.Str %t947, ptr %t948
  %t939 = add i64 %t938, 1
  br label %snake_list_loop359
snake_list_done361:
  call void @snake_free(ptr %t933)
  %t949 = insertvalue %T.L_Str undef, ptr %t937, 0
  %t950 = insertvalue %T.L_Str %t949, i64 %t934, 1
  br label %snake_list_merge357
snake_list_merge357:
  %t951 = getelementptr %T.L_Str, ptr %t927, i64 %t928
  store %T.L_Str %t950, ptr %t951
  %t929 = add i64 %t928, 1
  br label %snake_list_loop354
snake_list_done356:
  call void @snake_free(ptr %t923)
  %t952 = insertvalue %T.L_L_Str undef, ptr %t927, 0
  %t953 = insertvalue %T.L_L_Str %t952, i64 %t924, 1
  %t954 = call %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %t953)
  %t955 = extractvalue %T.Str %t954, 0
  %t956 = extractvalue %T.Str %t954, 1
  %t957 = extractvalue %T.Str %t954, 2
  br i1 %t957, label %export_owned363, label %export_clone364
export_owned363:
  br label %export_done365
export_clone364:
  %t958 = call ptr @snake_str_clone(ptr %t955, i64 %t956)
  br label %export_done365
export_done365:
  %t959 = phi ptr [ %t955, %export_owned363 ], [ %t958, %export_clone364 ]
  %t960 = insertvalue %T.CStr undef, ptr %t959, 0
  %t961 = insertvalue %T.CStr %t960, i64 %t956, 1
  ret %T.CStr %t961
}
define %T.COption @lib_a_opt_inc(%T.COption %arg0) {
entry:
  %t962 = extractvalue %T.COption %arg0, 0
  %t963 = extractvalue %T.COption %arg0, 1
  %t964 = icmp eq i64 %t962, 0
  %t965 = select i1 %t964, i64 0, i64 1
  %t966 = select i1 %t964, i64 %t963, i64 0
  %t967 = insertvalue %T.P_O_Int_0 undef, i64 %t966, 0
  %t968 = insertvalue %T.O_Int undef, i64 %t965, 0
  %t969 = insertvalue %T.O_Int %t968, %T.P_O_Int_0 %t967, 1
  %t970 = call %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %t969)
  %t971 = extractvalue %T.O_Int %t970, 0
  %t972 = extractvalue %T.O_Int %t970, 1
  %t973 = extractvalue %T.P_O_Int_0 %t972, 0
  %t974 = icmp eq i64 %t971, 0
  %t975 = select i1 %t974, i64 0, i64 1
  %t976 = select i1 %t974, i64 %t973, i64 0
  %t977 = insertvalue %T.COption undef, i64 %t975, 0
  %t978 = insertvalue %T.COption %t977, i64 %t976, 1
  ret %T.COption %t978
}
define %T.COption @lib_a_opt_not(%T.COption %arg0) {
entry:
  %t979 = extractvalue %T.COption %arg0, 0
  %t980 = extractvalue %T.COption %arg0, 1
  %t981 = icmp eq i64 %t979, 0
  %t982 = select i1 %t981, i64 0, i64 1
  %t983 = select i1 %t981, i64 %t980, i64 0
  %t984 = icmp ne i64 %t983, 0
  %t985 = insertvalue %T.P_O_Bool_0 undef, i1 %t984, 0
  %t986 = insertvalue %T.O_Bool undef, i64 %t982, 0
  %t987 = insertvalue %T.O_Bool %t986, %T.P_O_Bool_0 %t985, 1
  %t988 = call %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %t987)
  %t989 = extractvalue %T.O_Bool %t988, 0
  %t990 = extractvalue %T.O_Bool %t988, 1
  %t991 = extractvalue %T.P_O_Bool_0 %t990, 0
  %t992 = zext i1 %t991 to i64
  %t993 = icmp eq i64 %t989, 0
  %t994 = select i1 %t993, i64 0, i64 1
  %t995 = select i1 %t993, i64 %t992, i64 0
  %t996 = insertvalue %T.COption undef, i64 %t994, 0
  %t997 = insertvalue %T.COption %t996, i64 %t995, 1
  ret %T.COption %t997
}
define i64 @lib_a_opt_str_len(ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t998 = load %T.COptionStr, ptr %arg0
  %t999 = extractvalue %T.COptionStr %t998, 0
  %t1000 = extractvalue %T.COptionStr %t998, 1
  %t1001 = extractvalue %T.CStr %t1000, 0
  %t1002 = extractvalue %T.CStr %t1000, 1
  %t1003 = icmp eq i64 %t999, 0
  %t1004 = select i1 %t1003, i64 0, i64 1
  %t1005 = select i1 %t1003, ptr %t1001, ptr null
  %t1006 = select i1 %t1003, i64 %t1002, i64 0
  %t1007 = insertvalue %T.Str undef, ptr %t1005, 0
  %t1008 = insertvalue %T.Str %t1007, i64 %t1006, 1
  %t1009 = insertvalue %T.Str %t1008, i1 %t1003, 2
  %t1010 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1009, 0
  %t1011 = insertvalue %T.O_Str undef, i64 %t1004, 0
  %t1012 = insertvalue %T.O_Str %t1011, %T.P_O_Str_0 %t1010, 1
  %t1013 = call i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %t1012)
  ret i64 %t1013
}
define void @lib_a_opt_str_wrap(ptr sret(%T.COptionStr) align 8 %sret, ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t1014 = load %T.COptionStr, ptr %arg0
  %t1015 = extractvalue %T.COptionStr %t1014, 0
  %t1016 = extractvalue %T.COptionStr %t1014, 1
  %t1017 = extractvalue %T.CStr %t1016, 0
  %t1018 = extractvalue %T.CStr %t1016, 1
  %t1019 = icmp eq i64 %t1015, 0
  %t1020 = select i1 %t1019, i64 0, i64 1
  %t1021 = select i1 %t1019, ptr %t1017, ptr null
  %t1022 = select i1 %t1019, i64 %t1018, i64 0
  %t1023 = insertvalue %T.Str undef, ptr %t1021, 0
  %t1024 = insertvalue %T.Str %t1023, i64 %t1022, 1
  %t1025 = insertvalue %T.Str %t1024, i1 %t1019, 2
  %t1026 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1025, 0
  %t1027 = insertvalue %T.O_Str undef, i64 %t1020, 0
  %t1028 = insertvalue %T.O_Str %t1027, %T.P_O_Str_0 %t1026, 1
  %t1029 = call %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %t1028)
  %t1030 = extractvalue %T.O_Str %t1029, 0
  %t1031 = extractvalue %T.O_Str %t1029, 1
  %t1032 = extractvalue %T.P_O_Str_0 %t1031, 0
  %t1033 = extractvalue %T.Str %t1032, 0
  %t1034 = extractvalue %T.Str %t1032, 1
  %t1035 = extractvalue %T.Str %t1032, 2
  %t1036 = icmp eq i64 %t1030, 0
  br i1 %t1036, label %cabi_optstr_some366, label %cabi_optstr_none367
cabi_optstr_some366:
  br i1 %t1035, label %cabi_optstr_owned368, label %cabi_optstr_clone369
cabi_optstr_owned368:
  br label %cabi_optstr_merge370
cabi_optstr_clone369:
  %t1037 = call ptr @snake_str_clone(ptr %t1033, i64 %t1034)
  br label %cabi_optstr_merge370
cabi_optstr_none367:
  br label %cabi_optstr_merge370
cabi_optstr_merge370:
  %t1038 = phi ptr [ %t1033, %cabi_optstr_owned368 ], [ %t1037, %cabi_optstr_clone369 ], [ null, %cabi_optstr_none367 ]
  %t1039 = select i1 %t1036, i64 %t1034, i64 0
  %t1040 = insertvalue %T.CStr undef, ptr %t1038, 0
  %t1041 = insertvalue %T.CStr %t1040, i64 %t1039, 1
  %t1042 = select i1 %t1036, i64 0, i64 1
  %t1043 = insertvalue %T.COptionStr undef, i64 %t1042, 0
  %t1044 = insertvalue %T.COptionStr %t1043, %T.CStr %t1041, 1
  store %T.COptionStr %t1044, ptr %sret
  ret void
}
define void @lib_a_opt_str_lit(ptr sret(%T.COptionStr) align 8 %sret) {
entry:
  %t1045 = call %T.O_Str @snake_fn_lib_a_opt_str_lit()
  %t1046 = extractvalue %T.O_Str %t1045, 0
  %t1047 = extractvalue %T.O_Str %t1045, 1
  %t1048 = extractvalue %T.P_O_Str_0 %t1047, 0
  %t1049 = extractvalue %T.Str %t1048, 0
  %t1050 = extractvalue %T.Str %t1048, 1
  %t1051 = extractvalue %T.Str %t1048, 2
  %t1052 = icmp eq i64 %t1046, 0
  br i1 %t1052, label %cabi_optstr_some371, label %cabi_optstr_none372
cabi_optstr_some371:
  br i1 %t1051, label %cabi_optstr_owned373, label %cabi_optstr_clone374
cabi_optstr_owned373:
  br label %cabi_optstr_merge375
cabi_optstr_clone374:
  %t1053 = call ptr @snake_str_clone(ptr %t1049, i64 %t1050)
  br label %cabi_optstr_merge375
cabi_optstr_none372:
  br label %cabi_optstr_merge375
cabi_optstr_merge375:
  %t1054 = phi ptr [ %t1049, %cabi_optstr_owned373 ], [ %t1053, %cabi_optstr_clone374 ], [ null, %cabi_optstr_none372 ]
  %t1055 = select i1 %t1052, i64 %t1050, i64 0
  %t1056 = insertvalue %T.CStr undef, ptr %t1054, 0
  %t1057 = insertvalue %T.CStr %t1056, i64 %t1055, 1
  %t1058 = select i1 %t1052, i64 0, i64 1
  %t1059 = insertvalue %T.COptionStr undef, i64 %t1058, 0
  %t1060 = insertvalue %T.COptionStr %t1059, %T.CStr %t1057, 1
  store %T.COptionStr %t1060, ptr %sret
  ret void
}
define i64 @lib_a_opt_list_len(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1061 = load %T.COptionList, ptr %arg0
  %t1062 = extractvalue %T.COptionList %t1061, 0
  %t1063 = extractvalue %T.COptionList %t1061, 1
  %t1064 = icmp eq i64 %t1062, 0
  br i1 %t1064, label %snake_optlist_some376, label %snake_optlist_none377
snake_optlist_some376:
  %t1065 = extractvalue %T.CList %t1063, 0
  %t1066 = extractvalue %T.CList %t1063, 1
  %t1067 = insertvalue %T.L_Int undef, ptr %t1065, 0
  %t1068 = insertvalue %T.L_Int %t1067, i64 %t1066, 1
  br label %snake_optlist_merge378
snake_optlist_none377:
  br label %snake_optlist_merge378
snake_optlist_merge378:
  %t1069 = phi %T.L_Int [ %t1068, %snake_optlist_some376 ], [ zeroinitializer, %snake_optlist_none377 ]
  %t1070 = select i1 %t1064, i64 0, i64 1
  %t1071 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1069, 0
  %t1072 = insertvalue %T.O_L_Int undef, i64 %t1070, 0
  %t1073 = insertvalue %T.O_L_Int %t1072, %T.P_O_L_Int_0 %t1071, 1
  %t1074 = call i64 @snake_fn_lib_a_opt_list_len(%T.O_L_Int %t1073)
  ret i64 %t1074
}
define void @lib_a_opt_list_echo(ptr sret(%T.COptionList) align 8 %sret, ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1075 = load %T.COptionList, ptr %arg0
  %t1076 = extractvalue %T.COptionList %t1075, 0
  %t1077 = extractvalue %T.COptionList %t1075, 1
  %t1078 = icmp eq i64 %t1076, 0
  br i1 %t1078, label %snake_optlist_some379, label %snake_optlist_none380
snake_optlist_some379:
  %t1079 = extractvalue %T.CList %t1077, 0
  %t1080 = extractvalue %T.CList %t1077, 1
  %t1081 = insertvalue %T.L_Int undef, ptr %t1079, 0
  %t1082 = insertvalue %T.L_Int %t1081, i64 %t1080, 1
  br label %snake_optlist_merge381
snake_optlist_none380:
  br label %snake_optlist_merge381
snake_optlist_merge381:
  %t1083 = phi %T.L_Int [ %t1082, %snake_optlist_some379 ], [ zeroinitializer, %snake_optlist_none380 ]
  %t1084 = select i1 %t1078, i64 0, i64 1
  %t1085 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1083, 0
  %t1086 = insertvalue %T.O_L_Int undef, i64 %t1084, 0
  %t1087 = insertvalue %T.O_L_Int %t1086, %T.P_O_L_Int_0 %t1085, 1
  %t1088 = call %T.O_L_Int @snake_fn_lib_a_opt_list_echo(%T.O_L_Int %t1087)
  %t1089 = extractvalue %T.O_L_Int %t1088, 0
  %t1090 = extractvalue %T.O_L_Int %t1088, 1
  %t1091 = extractvalue %T.P_O_L_Int_0 %t1090, 0
  %t1092 = icmp eq i64 %t1089, 0
  br i1 %t1092, label %cabi_optlist_some382, label %cabi_optlist_none383
cabi_optlist_some382:
  %t1093 = extractvalue %T.L_Int %t1091, 0
  %t1094 = extractvalue %T.L_Int %t1091, 1
  %t1095 = insertvalue %T.CList undef, ptr %t1093, 0
  %t1096 = insertvalue %T.CList %t1095, i64 %t1094, 1
  br label %cabi_optlist_merge384
cabi_optlist_none383:
  %t1097 = insertvalue %T.CList undef, ptr null, 0
  %t1098 = insertvalue %T.CList %t1097, i64 0, 1
  br label %cabi_optlist_merge384
cabi_optlist_merge384:
  %t1099 = phi %T.CList [ %t1096, %cabi_optlist_some382 ], [ %t1098, %cabi_optlist_none383 ]
  %t1100 = select i1 %t1092, i64 0, i64 1
  %t1101 = insertvalue %T.COptionList undef, i64 %t1100, 0
  %t1102 = insertvalue %T.COptionList %t1101, %T.CList %t1099, 1
  store %T.COptionList %t1102, ptr %sret
  ret void
}
define void @lib_a_opt_list_make(ptr sret(%T.COptionList) align 8 %sret) {
entry:
  %t1103 = call %T.O_L_Int @snake_fn_lib_a_opt_list_make()
  %t1104 = extractvalue %T.O_L_Int %t1103, 0
  %t1105 = extractvalue %T.O_L_Int %t1103, 1
  %t1106 = extractvalue %T.P_O_L_Int_0 %t1105, 0
  %t1107 = icmp eq i64 %t1104, 0
  br i1 %t1107, label %cabi_optlist_some385, label %cabi_optlist_none386
cabi_optlist_some385:
  %t1108 = extractvalue %T.L_Int %t1106, 0
  %t1109 = extractvalue %T.L_Int %t1106, 1
  %t1110 = insertvalue %T.CList undef, ptr %t1108, 0
  %t1111 = insertvalue %T.CList %t1110, i64 %t1109, 1
  br label %cabi_optlist_merge387
cabi_optlist_none386:
  %t1112 = insertvalue %T.CList undef, ptr null, 0
  %t1113 = insertvalue %T.CList %t1112, i64 0, 1
  br label %cabi_optlist_merge387
cabi_optlist_merge387:
  %t1114 = phi %T.CList [ %t1111, %cabi_optlist_some385 ], [ %t1113, %cabi_optlist_none386 ]
  %t1115 = select i1 %t1107, i64 0, i64 1
  %t1116 = insertvalue %T.COptionList undef, i64 %t1115, 0
  %t1117 = insertvalue %T.COptionList %t1116, %T.CList %t1114, 1
  store %T.COptionList %t1117, ptr %sret
  ret void
}
define %T.CStr @lib_a_opt_str_list_join(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1118 = load %T.COptionList, ptr %arg0
  %t1119 = extractvalue %T.COptionList %t1118, 0
  %t1120 = extractvalue %T.COptionList %t1118, 1
  %t1121 = icmp eq i64 %t1119, 0
  br i1 %t1121, label %snake_optlist_some388, label %snake_optlist_none389
snake_optlist_some388:
  %t1122 = extractvalue %T.CList %t1120, 0
  %t1123 = extractvalue %T.CList %t1120, 1
  %t1124 = getelementptr %T.Str, ptr null, i64 %t1123
  %t1125 = ptrtoint ptr %t1124 to i64
  %t1126 = call ptr @snake_alloc(i64 %t1125)
  br label %snake_list_pre391
snake_list_pre391:
  br label %snake_list_loop392
snake_list_loop392:
  %t1127 = phi i64 [ 0, %snake_list_pre391 ], [ %t1128, %snake_list_merge395 ]
  %t1129 = icmp slt i64 %t1127, %t1123
  br i1 %t1129, label %snake_list_body393, label %snake_list_done394
snake_list_body393:
  %t1130 = getelementptr %T.CStr, ptr %t1122, i64 %t1127
  %t1131 = load %T.CStr, ptr %t1130
  %t1132 = extractvalue %T.CStr %t1131, 0
  %t1133 = extractvalue %T.CStr %t1131, 1
  %t1134 = insertvalue %T.Str undef, ptr %t1132, 0
  %t1135 = insertvalue %T.Str %t1134, i64 %t1133, 1
  %t1136 = insertvalue %T.Str %t1135, i1 true, 2
  br label %snake_list_merge395
snake_list_merge395:
  %t1137 = getelementptr %T.Str, ptr %t1126, i64 %t1127
  store %T.Str %t1136, ptr %t1137
  %t1128 = add i64 %t1127, 1
  br label %snake_list_loop392
snake_list_done394:
  call void @snake_free(ptr %t1122)
  %t1138 = insertvalue %T.L_Str undef, ptr %t1126, 0
  %t1139 = insertvalue %T.L_Str %t1138, i64 %t1123, 1
  br label %snake_optlist_merge390
snake_optlist_none389:
  br label %snake_optlist_merge390
snake_optlist_merge390:
  %t1140 = phi %T.L_Str [ %t1139, %snake_list_done394 ], [ zeroinitializer, %snake_optlist_none389 ]
  %t1141 = select i1 %t1121, i64 0, i64 1
  %t1142 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %t1140, 0
  %t1143 = insertvalue %T.O_L_Str undef, i64 %t1141, 0
  %t1144 = insertvalue %T.O_L_Str %t1143, %T.P_O_L_Str_0 %t1142, 1
  %t1145 = call %T.Str @snake_fn_lib_a_opt_str_list_join(%T.O_L_Str %t1144)
  %t1146 = extractvalue %T.Str %t1145, 0
  %t1147 = extractvalue %T.Str %t1145, 1
  %t1148 = extractvalue %T.Str %t1145, 2
  br i1 %t1148, label %export_owned396, label %export_clone397
export_owned396:
  br label %export_done398
export_clone397:
  %t1149 = call ptr @snake_str_clone(ptr %t1146, i64 %t1147)
  br label %export_done398
export_done398:
  %t1150 = phi ptr [ %t1146, %export_owned396 ], [ %t1149, %export_clone397 ]
  %t1151 = insertvalue %T.CStr undef, ptr %t1150, 0
  %t1152 = insertvalue %T.CStr %t1151, i64 %t1147, 1
  ret %T.CStr %t1152
}
define %T.CResult @lib_a_res_inc(%T.CResult %arg0) {
entry:
  %t1153 = extractvalue %T.CResult %arg0, 0
  %t1154 = extractvalue %T.CResult %arg0, 1
  %t1155 = icmp eq i64 %t1153, 0
  %t1156 = select i1 %t1155, i64 0, i64 1
  %t1157 = insertvalue %T.P_R_Int_Int_0 undef, i64 %t1154, 0
  %t1158 = insertvalue %T.P_R_Int_Int_1 undef, i64 %t1154, 0
  %t1159 = insertvalue %T.R_Int_Int undef, i64 %t1156, 0
  %t1160 = insertvalue %T.R_Int_Int %t1159, %T.P_R_Int_Int_0 %t1157, 1
  %t1161 = insertvalue %T.R_Int_Int %t1160, %T.P_R_Int_Int_1 %t1158, 2
  %t1162 = call %T.R_Int_Int @snake_fn_lib_a_res_inc(%T.R_Int_Int %t1161)
  %t1163 = extractvalue %T.R_Int_Int %t1162, 0
  %t1164 = extractvalue %T.R_Int_Int %t1162, 1
  %t1165 = extractvalue %T.R_Int_Int %t1162, 2
  %t1166 = extractvalue %T.P_R_Int_Int_0 %t1164, 0
  %t1167 = extractvalue %T.P_R_Int_Int_1 %t1165, 0
  %t1168 = icmp eq i64 %t1163, 0
  %t1169 = select i1 %t1168, i64 0, i64 1
  %t1170 = select i1 %t1168, i64 %t1166, i64 %t1167
  %t1171 = insertvalue %T.CResult undef, i64 %t1169, 0
  %t1172 = insertvalue %T.CResult %t1171, i64 %t1170, 1
  ret %T.CResult %t1172
}
define %T.CResult @lib_a_res_mixed(%T.CResult %arg0) {
entry:
  %t1173 = extractvalue %T.CResult %arg0, 0
  %t1174 = extractvalue %T.CResult %arg0, 1
  %t1175 = icmp eq i64 %t1173, 0
  %t1176 = select i1 %t1175, i64 0, i64 1
  %t1177 = icmp ne i64 %t1174, 0
  %t1178 = insertvalue %T.P_R_Int_Bool_0 undef, i64 %t1174, 0
  %t1179 = insertvalue %T.P_R_Int_Bool_1 undef, i1 %t1177, 0
  %t1180 = insertvalue %T.R_Int_Bool undef, i64 %t1176, 0
  %t1181 = insertvalue %T.R_Int_Bool %t1180, %T.P_R_Int_Bool_0 %t1178, 1
  %t1182 = insertvalue %T.R_Int_Bool %t1181, %T.P_R_Int_Bool_1 %t1179, 2
  %t1183 = call %T.R_Int_Bool @snake_fn_lib_a_res_mixed(%T.R_Int_Bool %t1182)
  %t1184 = extractvalue %T.R_Int_Bool %t1183, 0
  %t1185 = extractvalue %T.R_Int_Bool %t1183, 1
  %t1186 = extractvalue %T.R_Int_Bool %t1183, 2
  %t1187 = extractvalue %T.P_R_Int_Bool_0 %t1185, 0
  %t1188 = extractvalue %T.P_R_Int_Bool_1 %t1186, 0
  %t1189 = zext i1 %t1188 to i64
  %t1190 = icmp eq i64 %t1184, 0
  %t1191 = select i1 %t1190, i64 0, i64 1
  %t1192 = select i1 %t1190, i64 %t1187, i64 %t1189
  %t1193 = insertvalue %T.CResult undef, i64 %t1191, 0
  %t1194 = insertvalue %T.CResult %t1193, i64 %t1192, 1
  ret %T.CResult %t1194
}
