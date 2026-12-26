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
%T.CResultStr = type { i64, %T.CStr }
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
%T.P_R_Str_Str_0 = type { %T.Str }
%T.P_R_Str_Str_1 = type { %T.Str }
%T.R_Str_Str = type { i64, %T.P_R_Str_Str_0, %T.P_R_Str_Str_1 }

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
@.str.12 = private unnamed_addr constant [1 x i8] c"<", align 1
@.str.val.12 = private unnamed_addr constant %T.Str { ptr @.str.12, i64 1, i1 false }, align 8
@.str.13 = private unnamed_addr constant [1 x i8] c">", align 1
@.str.val.13 = private unnamed_addr constant %T.Str { ptr @.str.13, i64 1, i1 false }, align 8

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
define internal void @snake_drop_R_Str_Str(%T.R_Str_Str %v) {
entry:
  %h0 = extractvalue %T.R_Str_Str %v, 0
  %h1 = icmp eq i64 %h0, 0
  br i1 %h1, label %case1, label %next2
case1:
  %h2 = extractvalue %T.R_Str_Str %v, 1
  %h3 = extractvalue %T.P_R_Str_Str_0 %h2, 0
  call void @snake_drop_Str(%T.Str %h3)
  br label %done0
next2:
  br label %case3
case3:
  %h4 = extractvalue %T.R_Str_Str %v, 2
  %h5 = extractvalue %T.P_R_Str_Str_1 %h4, 0
  call void @snake_drop_Str(%T.Str %h5)
  br label %done0
done0:
  ret void
}
define internal %T.R_Str_Str @snake_clone_R_Str_Str(%T.R_Str_Str %v) {
entry:
  %h0 = alloca %T.R_Str_Str
  %h1 = extractvalue %T.R_Str_Str %v, 0
  %h2 = icmp eq i64 %h1, 0
  br i1 %h2, label %case1, label %next2
case1:
  %h3 = extractvalue %T.R_Str_Str %v, 1
  %h4 = extractvalue %T.P_R_Str_Str_0 %h3, 0
  %h5 = call %T.Str @snake_clone_Str(%T.Str %h4)
  %h6 = insertvalue %T.P_R_Str_Str_0 undef, %T.Str %h5, 0
  %h7 = insertvalue %T.R_Str_Str undef, i64 0, 0
  %h8 = insertvalue %T.R_Str_Str %h7, %T.P_R_Str_Str_0 %h6, 1
  store %T.R_Str_Str %h8, ptr %h0
  br label %done0
next2:
  br label %case3
case3:
  %h9 = extractvalue %T.R_Str_Str %v, 2
  %h10 = extractvalue %T.P_R_Str_Str_1 %h9, 0
  %h11 = call %T.Str @snake_clone_Str(%T.Str %h10)
  %h12 = insertvalue %T.P_R_Str_Str_1 undef, %T.Str %h11, 0
  %h13 = insertvalue %T.R_Str_Str undef, i64 1, 0
  %h14 = insertvalue %T.R_Str_Str %h13, %T.P_R_Str_Str_1 %h12, 2
  store %T.R_Str_Str %h14, ptr %h0
  br label %done0
done0:
  %h15 = load %T.R_Str_Str, ptr %h0
  ret %T.R_Str_Str %h15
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
define internal %T.R_Str_Str @snake_fn_lib_a_resstr_wrap(%T.R_Str_Str %arg0) {
entry:
  %l0 = alloca %T.R_Str_Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.Str
  %l3 = alloca %T.R_Str_Str
  %l4 = alloca %T.Str
  %l5 = alloca %T.Str
  %l6 = alloca %T.R_Str_Str
  %l7 = alloca %T.R_Str_Str
  %l8 = alloca %T.Str
  %l9 = alloca %T.Str
  %l10 = alloca %T.R_Str_Str
  %l11 = alloca %T.R_Str_Str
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
  %d9 = alloca i1
  store i1 false, ptr %d9
  %d10 = alloca i1
  store i1 false, ptr %d10
  %d11 = alloca i1
  store i1 false, ptr %d11
  store %T.R_Str_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t683 = load %T.R_Str_Str, ptr %l0
  store i1 false, ptr %d0
  %t684 = load i1, ptr %d3
  br i1 %t684, label %drop286, label %drop_done287
drop286:
  store i1 false, ptr %d3
  %t685 = load %T.R_Str_Str, ptr %l3
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t685)
  br label %drop_done287
drop_done287:
  store %T.R_Str_Str %t683, ptr %l3
  store i1 true, ptr %d3
  %t686 = load %T.R_Str_Str, ptr %l3
  %t687 = extractvalue %T.R_Str_Str %t686, 0
  %t688 = icmp eq i64 %t687, 0
  br i1 %t688, label %match_arm289, label %match_next290
match_arm289:
  %t689 = extractvalue %T.R_Str_Str %t686, 1
  %t690 = extractvalue %T.P_R_Str_Str_0 %t689, 0
  store %T.Str %t690, ptr %l1
  store i1 true, ptr %d1
  %t691 = load %T.Str, ptr @.str.val.12
  %t692 = load %T.Str, ptr %l1
  %t693 = extractvalue %T.Str %t691, 0
  %t694 = extractvalue %T.Str %t691, 1
  %t695 = extractvalue %T.Str %t692, 0
  %t696 = extractvalue %T.Str %t692, 1
  %t697 = add i64 %t694, %t696
  %t698 = call ptr @snake_str_concat(ptr %t693, i64 %t694, ptr %t695, i64 %t696)
  %t699 = insertvalue %T.Str undef, ptr %t698, 0
  %t700 = insertvalue %T.Str %t699, i64 %t697, 1
  %t701 = insertvalue %T.Str %t700, i1 true, 2
  %t702 = load i1, ptr %d4
  br i1 %t702, label %drop291, label %drop_done292
drop291:
  store i1 false, ptr %d4
  %t703 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t703)
  br label %drop_done292
drop_done292:
  store %T.Str %t701, ptr %l4
  store i1 true, ptr %d4
  %t704 = load %T.Str, ptr %l4
  %t705 = load %T.Str, ptr @.str.val.13
  %t706 = extractvalue %T.Str %t704, 0
  %t707 = extractvalue %T.Str %t704, 1
  %t708 = extractvalue %T.Str %t705, 0
  %t709 = extractvalue %T.Str %t705, 1
  %t710 = add i64 %t707, %t709
  %t711 = call ptr @snake_str_concat(ptr %t706, i64 %t707, ptr %t708, i64 %t709)
  %t712 = insertvalue %T.Str undef, ptr %t711, 0
  %t713 = insertvalue %T.Str %t712, i64 %t710, 1
  %t714 = insertvalue %T.Str %t713, i1 true, 2
  %t715 = load i1, ptr %d5
  br i1 %t715, label %drop293, label %drop_done294
drop293:
  store i1 false, ptr %d5
  %t716 = load %T.Str, ptr %l5
  call void @snake_drop_Str(%T.Str %t716)
  br label %drop_done294
drop_done294:
  store %T.Str %t714, ptr %l5
  store i1 true, ptr %d5
  %t717 = load %T.Str, ptr %l5
  store i1 false, ptr %d5
  %t718 = insertvalue %T.P_R_Str_Str_0 undef, %T.Str %t717, 0
  %t719 = insertvalue %T.R_Str_Str undef, i64 0, 0
  %t720 = insertvalue %T.R_Str_Str %t719, %T.P_R_Str_Str_0 %t718, 1
  %t721 = load i1, ptr %d6
  br i1 %t721, label %drop295, label %drop_done296
drop295:
  store i1 false, ptr %d6
  %t722 = load %T.R_Str_Str, ptr %l6
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t722)
  br label %drop_done296
drop_done296:
  store %T.R_Str_Str %t720, ptr %l6
  store i1 true, ptr %d6
  %t723 = load %T.R_Str_Str, ptr %l6
  store i1 false, ptr %d6
  %t724 = load i1, ptr %d7
  br i1 %t724, label %drop297, label %drop_done298
drop297:
  store i1 false, ptr %d7
  %t725 = load %T.R_Str_Str, ptr %l7
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t725)
  br label %drop_done298
drop_done298:
  store %T.R_Str_Str %t723, ptr %l7
  store i1 true, ptr %d7
  %t726 = load i1, ptr %d6
  br i1 %t726, label %drop299, label %drop_done300
drop299:
  store i1 false, ptr %d6
  %t727 = load %T.R_Str_Str, ptr %l6
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t727)
  br label %drop_done300
drop_done300:
  %t728 = load i1, ptr %d5
  br i1 %t728, label %drop301, label %drop_done302
drop301:
  store i1 false, ptr %d5
  %t729 = load %T.Str, ptr %l5
  call void @snake_drop_Str(%T.Str %t729)
  br label %drop_done302
drop_done302:
  %t730 = load i1, ptr %d4
  br i1 %t730, label %drop303, label %drop_done304
drop303:
  store i1 false, ptr %d4
  %t731 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t731)
  br label %drop_done304
drop_done304:
  %t732 = load i1, ptr %d1
  br i1 %t732, label %drop305, label %drop_done306
drop305:
  store i1 false, ptr %d1
  %t733 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t733)
  br label %drop_done306
drop_done306:
  %t734 = load i1, ptr %d0
  br i1 %t734, label %drop307, label %drop_done308
drop307:
  store i1 false, ptr %d0
  %t735 = load %T.R_Str_Str, ptr %l0
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t735)
  br label %drop_done308
drop_done308:
  %t736 = load %T.R_Str_Str, ptr %l7
  ret %T.R_Str_Str %t736
match_next290:
  br label %match_arm309
match_arm309:
  %t737 = extractvalue %T.R_Str_Str %t686, 2
  %t738 = extractvalue %T.P_R_Str_Str_1 %t737, 0
  store %T.Str %t738, ptr %l2
  store i1 true, ptr %d2
  %t739 = load %T.Str, ptr @.str.val.9
  %t740 = load %T.Str, ptr %l2
  %t741 = extractvalue %T.Str %t739, 0
  %t742 = extractvalue %T.Str %t739, 1
  %t743 = extractvalue %T.Str %t740, 0
  %t744 = extractvalue %T.Str %t740, 1
  %t745 = add i64 %t742, %t744
  %t746 = call ptr @snake_str_concat(ptr %t741, i64 %t742, ptr %t743, i64 %t744)
  %t747 = insertvalue %T.Str undef, ptr %t746, 0
  %t748 = insertvalue %T.Str %t747, i64 %t745, 1
  %t749 = insertvalue %T.Str %t748, i1 true, 2
  %t750 = load i1, ptr %d8
  br i1 %t750, label %drop310, label %drop_done311
drop310:
  store i1 false, ptr %d8
  %t751 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t751)
  br label %drop_done311
drop_done311:
  store %T.Str %t749, ptr %l8
  store i1 true, ptr %d8
  %t752 = load %T.Str, ptr %l8
  %t753 = load %T.Str, ptr @.str.val.10
  %t754 = extractvalue %T.Str %t752, 0
  %t755 = extractvalue %T.Str %t752, 1
  %t756 = extractvalue %T.Str %t753, 0
  %t757 = extractvalue %T.Str %t753, 1
  %t758 = add i64 %t755, %t757
  %t759 = call ptr @snake_str_concat(ptr %t754, i64 %t755, ptr %t756, i64 %t757)
  %t760 = insertvalue %T.Str undef, ptr %t759, 0
  %t761 = insertvalue %T.Str %t760, i64 %t758, 1
  %t762 = insertvalue %T.Str %t761, i1 true, 2
  %t763 = load i1, ptr %d9
  br i1 %t763, label %drop312, label %drop_done313
drop312:
  store i1 false, ptr %d9
  %t764 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t764)
  br label %drop_done313
drop_done313:
  store %T.Str %t762, ptr %l9
  store i1 true, ptr %d9
  %t765 = load %T.Str, ptr %l9
  store i1 false, ptr %d9
  %t766 = insertvalue %T.P_R_Str_Str_1 undef, %T.Str %t765, 0
  %t767 = insertvalue %T.R_Str_Str undef, i64 1, 0
  %t768 = insertvalue %T.R_Str_Str %t767, %T.P_R_Str_Str_1 %t766, 2
  %t769 = load i1, ptr %d10
  br i1 %t769, label %drop314, label %drop_done315
drop314:
  store i1 false, ptr %d10
  %t770 = load %T.R_Str_Str, ptr %l10
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t770)
  br label %drop_done315
drop_done315:
  store %T.R_Str_Str %t768, ptr %l10
  store i1 true, ptr %d10
  %t771 = load %T.R_Str_Str, ptr %l10
  store i1 false, ptr %d10
  %t772 = load i1, ptr %d11
  br i1 %t772, label %drop316, label %drop_done317
drop316:
  store i1 false, ptr %d11
  %t773 = load %T.R_Str_Str, ptr %l11
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t773)
  br label %drop_done317
drop_done317:
  store %T.R_Str_Str %t771, ptr %l11
  store i1 true, ptr %d11
  %t774 = load i1, ptr %d10
  br i1 %t774, label %drop318, label %drop_done319
drop318:
  store i1 false, ptr %d10
  %t775 = load %T.R_Str_Str, ptr %l10
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t775)
  br label %drop_done319
drop_done319:
  %t776 = load i1, ptr %d9
  br i1 %t776, label %drop320, label %drop_done321
drop320:
  store i1 false, ptr %d9
  %t777 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t777)
  br label %drop_done321
drop_done321:
  %t778 = load i1, ptr %d8
  br i1 %t778, label %drop322, label %drop_done323
drop322:
  store i1 false, ptr %d8
  %t779 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t779)
  br label %drop_done323
drop_done323:
  %t780 = load i1, ptr %d2
  br i1 %t780, label %drop324, label %drop_done325
drop324:
  store i1 false, ptr %d2
  %t781 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t781)
  br label %drop_done325
drop_done325:
  %t782 = load i1, ptr %d0
  br i1 %t782, label %drop326, label %drop_done327
drop326:
  store i1 false, ptr %d0
  %t783 = load %T.R_Str_Str, ptr %l0
  call void @snake_drop_R_Str_Str(%T.R_Str_Str %t783)
  br label %drop_done327
drop_done327:
  %t784 = load %T.R_Str_Str, ptr %l11
  ret %T.R_Str_Str %t784
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @lib_a_add(i64 %arg0) {
entry:
  %t785 = call i64 @snake_fn_lib_a_add(i64 %arg0)
  ret i64 %t785
}
define %T.CStr @lib_a_greet(%T.CStr %arg0) {
entry:
  %t786 = extractvalue %T.CStr %arg0, 0
  %t787 = extractvalue %T.CStr %arg0, 1
  %t788 = insertvalue %T.Str undef, ptr %t786, 0
  %t789 = insertvalue %T.Str %t788, i64 %t787, 1
  %t790 = insertvalue %T.Str %t789, i1 false, 2
  %t791 = call %T.Str @snake_fn_lib_a_greet(%T.Str %t790)
  %t792 = extractvalue %T.Str %t791, 0
  %t793 = extractvalue %T.Str %t791, 1
  %t794 = extractvalue %T.Str %t791, 2
  br i1 %t794, label %export_owned328, label %export_clone329
export_owned328:
  br label %export_done330
export_clone329:
  %t795 = call ptr @snake_str_clone(ptr %t792, i64 %t793)
  br label %export_done330
export_done330:
  %t796 = phi ptr [ %t792, %export_owned328 ], [ %t795, %export_clone329 ]
  %t797 = insertvalue %T.CStr undef, ptr %t796, 0
  %t798 = insertvalue %T.CStr %t797, i64 %t793, 1
  ret %T.CStr %t798
}
define %T.CStr @lib_a_lit() {
entry:
  %t799 = call %T.Str @snake_fn_lib_a_lit()
  %t800 = extractvalue %T.Str %t799, 0
  %t801 = extractvalue %T.Str %t799, 1
  %t802 = extractvalue %T.Str %t799, 2
  br i1 %t802, label %export_owned331, label %export_clone332
export_owned331:
  br label %export_done333
export_clone332:
  %t803 = call ptr @snake_str_clone(ptr %t800, i64 %t801)
  br label %export_done333
export_done333:
  %t804 = phi ptr [ %t800, %export_owned331 ], [ %t803, %export_clone332 ]
  %t805 = insertvalue %T.CStr undef, ptr %t804, 0
  %t806 = insertvalue %T.CStr %t805, i64 %t801, 1
  ret %T.CStr %t806
}
define i64 @lib_a_sum(%T.CList %arg0) {
entry:
  %t807 = extractvalue %T.CList %arg0, 0
  %t808 = extractvalue %T.CList %arg0, 1
  %t809 = insertvalue %T.L_Int undef, ptr %t807, 0
  %t810 = insertvalue %T.L_Int %t809, i64 %t808, 1
  %t811 = call i64 @snake_fn_lib_a_sum(%T.L_Int %t810)
  ret i64 %t811
}
define %T.CList @lib_a_twice(%T.CList %arg0) {
entry:
  %t812 = extractvalue %T.CList %arg0, 0
  %t813 = extractvalue %T.CList %arg0, 1
  %t814 = insertvalue %T.L_Int undef, ptr %t812, 0
  %t815 = insertvalue %T.L_Int %t814, i64 %t813, 1
  %t816 = call %T.L_Int @snake_fn_lib_a_twice(%T.L_Int %t815)
  %t817 = extractvalue %T.L_Int %t816, 0
  %t818 = extractvalue %T.L_Int %t816, 1
  %t819 = insertvalue %T.CList undef, ptr %t817, 0
  %t820 = insertvalue %T.CList %t819, i64 %t818, 1
  ret %T.CList %t820
}
define %T.CStr @lib_a_join_strs(%T.CList %arg0) {
entry:
  %t821 = extractvalue %T.CList %arg0, 0
  %t822 = extractvalue %T.CList %arg0, 1
  %t823 = getelementptr %T.Str, ptr null, i64 %t822
  %t824 = ptrtoint ptr %t823 to i64
  %t825 = call ptr @snake_alloc(i64 %t824)
  br label %snake_list_pre334
snake_list_pre334:
  br label %snake_list_loop335
snake_list_loop335:
  %t826 = phi i64 [ 0, %snake_list_pre334 ], [ %t827, %snake_list_merge338 ]
  %t828 = icmp slt i64 %t826, %t822
  br i1 %t828, label %snake_list_body336, label %snake_list_done337
snake_list_body336:
  %t829 = getelementptr %T.CStr, ptr %t821, i64 %t826
  %t830 = load %T.CStr, ptr %t829
  %t831 = extractvalue %T.CStr %t830, 0
  %t832 = extractvalue %T.CStr %t830, 1
  %t833 = insertvalue %T.Str undef, ptr %t831, 0
  %t834 = insertvalue %T.Str %t833, i64 %t832, 1
  %t835 = insertvalue %T.Str %t834, i1 true, 2
  br label %snake_list_merge338
snake_list_merge338:
  %t836 = getelementptr %T.Str, ptr %t825, i64 %t826
  store %T.Str %t835, ptr %t836
  %t827 = add i64 %t826, 1
  br label %snake_list_loop335
snake_list_done337:
  call void @snake_free(ptr %t821)
  %t837 = insertvalue %T.L_Str undef, ptr %t825, 0
  %t838 = insertvalue %T.L_Str %t837, i64 %t822, 1
  %t839 = call %T.Str @snake_fn_lib_a_join_strs(%T.L_Str %t838)
  %t840 = extractvalue %T.Str %t839, 0
  %t841 = extractvalue %T.Str %t839, 1
  %t842 = extractvalue %T.Str %t839, 2
  br i1 %t842, label %export_owned339, label %export_clone340
export_owned339:
  br label %export_done341
export_clone340:
  %t843 = call ptr @snake_str_clone(ptr %t840, i64 %t841)
  br label %export_done341
export_done341:
  %t844 = phi ptr [ %t840, %export_owned339 ], [ %t843, %export_clone340 ]
  %t845 = insertvalue %T.CStr undef, ptr %t844, 0
  %t846 = insertvalue %T.CStr %t845, i64 %t841, 1
  ret %T.CStr %t846
}
define %T.CList @lib_a_echo_strs(%T.CList %arg0) {
entry:
  %t847 = extractvalue %T.CList %arg0, 0
  %t848 = extractvalue %T.CList %arg0, 1
  %t849 = getelementptr %T.Str, ptr null, i64 %t848
  %t850 = ptrtoint ptr %t849 to i64
  %t851 = call ptr @snake_alloc(i64 %t850)
  br label %snake_list_pre342
snake_list_pre342:
  br label %snake_list_loop343
snake_list_loop343:
  %t852 = phi i64 [ 0, %snake_list_pre342 ], [ %t853, %snake_list_merge346 ]
  %t854 = icmp slt i64 %t852, %t848
  br i1 %t854, label %snake_list_body344, label %snake_list_done345
snake_list_body344:
  %t855 = getelementptr %T.CStr, ptr %t847, i64 %t852
  %t856 = load %T.CStr, ptr %t855
  %t857 = extractvalue %T.CStr %t856, 0
  %t858 = extractvalue %T.CStr %t856, 1
  %t859 = insertvalue %T.Str undef, ptr %t857, 0
  %t860 = insertvalue %T.Str %t859, i64 %t858, 1
  %t861 = insertvalue %T.Str %t860, i1 true, 2
  br label %snake_list_merge346
snake_list_merge346:
  %t862 = getelementptr %T.Str, ptr %t851, i64 %t852
  store %T.Str %t861, ptr %t862
  %t853 = add i64 %t852, 1
  br label %snake_list_loop343
snake_list_done345:
  call void @snake_free(ptr %t847)
  %t863 = insertvalue %T.L_Str undef, ptr %t851, 0
  %t864 = insertvalue %T.L_Str %t863, i64 %t848, 1
  %t865 = call %T.L_Str @snake_fn_lib_a_echo_strs(%T.L_Str %t864)
  %t866 = extractvalue %T.L_Str %t865, 0
  %t867 = extractvalue %T.L_Str %t865, 1
  %t868 = getelementptr %T.CStr, ptr null, i64 %t867
  %t869 = ptrtoint ptr %t868 to i64
  %t870 = call ptr @snake_alloc(i64 %t869)
  br label %cabi_list_pre347
cabi_list_pre347:
  br label %cabi_list_loop348
cabi_list_loop348:
  %t871 = phi i64 [ 0, %cabi_list_pre347 ], [ %t872, %cabi_list_merge351 ]
  %t873 = icmp slt i64 %t871, %t867
  br i1 %t873, label %cabi_list_body349, label %cabi_list_done350
cabi_list_body349:
  %t874 = getelementptr %T.Str, ptr %t866, i64 %t871
  %t875 = load %T.Str, ptr %t874
  %t876 = extractvalue %T.Str %t875, 0
  %t877 = extractvalue %T.Str %t875, 1
  %t878 = extractvalue %T.Str %t875, 2
  br i1 %t878, label %cabi_str_owned352, label %cabi_str_clone353
cabi_str_owned352:
  br label %cabi_list_merge351
cabi_str_clone353:
  %t879 = call ptr @snake_str_clone(ptr %t876, i64 %t877)
  br label %cabi_list_merge351
cabi_list_merge351:
  %t880 = phi ptr [ %t876, %cabi_str_owned352 ], [ %t879, %cabi_str_clone353 ]
  %t881 = insertvalue %T.CStr undef, ptr %t880, 0
  %t882 = insertvalue %T.CStr %t881, i64 %t877, 1
  %t883 = getelementptr %T.CStr, ptr %t870, i64 %t871
  store %T.CStr %t882, ptr %t883
  %t872 = add i64 %t871, 1
  br label %cabi_list_loop348
cabi_list_done350:
  call void @snake_free(ptr %t866)
  %t884 = insertvalue %T.CList undef, ptr %t870, 0
  %t885 = insertvalue %T.CList %t884, i64 %t867, 1
  ret %T.CList %t885
}
define %T.CList @lib_a_str_pair(%T.CStr %arg0, %T.CStr %arg1) {
entry:
  %t886 = extractvalue %T.CStr %arg0, 0
  %t887 = extractvalue %T.CStr %arg0, 1
  %t888 = insertvalue %T.Str undef, ptr %t886, 0
  %t889 = insertvalue %T.Str %t888, i64 %t887, 1
  %t890 = insertvalue %T.Str %t889, i1 false, 2
  %t891 = extractvalue %T.CStr %arg1, 0
  %t892 = extractvalue %T.CStr %arg1, 1
  %t893 = insertvalue %T.Str undef, ptr %t891, 0
  %t894 = insertvalue %T.Str %t893, i64 %t892, 1
  %t895 = insertvalue %T.Str %t894, i1 false, 2
  %t896 = call %T.L_Str @snake_fn_lib_a_str_pair(%T.Str %t890, %T.Str %t895)
  %t897 = extractvalue %T.L_Str %t896, 0
  %t898 = extractvalue %T.L_Str %t896, 1
  %t899 = getelementptr %T.CStr, ptr null, i64 %t898
  %t900 = ptrtoint ptr %t899 to i64
  %t901 = call ptr @snake_alloc(i64 %t900)
  br label %cabi_list_pre354
cabi_list_pre354:
  br label %cabi_list_loop355
cabi_list_loop355:
  %t902 = phi i64 [ 0, %cabi_list_pre354 ], [ %t903, %cabi_list_merge358 ]
  %t904 = icmp slt i64 %t902, %t898
  br i1 %t904, label %cabi_list_body356, label %cabi_list_done357
cabi_list_body356:
  %t905 = getelementptr %T.Str, ptr %t897, i64 %t902
  %t906 = load %T.Str, ptr %t905
  %t907 = extractvalue %T.Str %t906, 0
  %t908 = extractvalue %T.Str %t906, 1
  %t909 = extractvalue %T.Str %t906, 2
  br i1 %t909, label %cabi_str_owned359, label %cabi_str_clone360
cabi_str_owned359:
  br label %cabi_list_merge358
cabi_str_clone360:
  %t910 = call ptr @snake_str_clone(ptr %t907, i64 %t908)
  br label %cabi_list_merge358
cabi_list_merge358:
  %t911 = phi ptr [ %t907, %cabi_str_owned359 ], [ %t910, %cabi_str_clone360 ]
  %t912 = insertvalue %T.CStr undef, ptr %t911, 0
  %t913 = insertvalue %T.CStr %t912, i64 %t908, 1
  %t914 = getelementptr %T.CStr, ptr %t901, i64 %t902
  store %T.CStr %t913, ptr %t914
  %t903 = add i64 %t902, 1
  br label %cabi_list_loop355
cabi_list_done357:
  call void @snake_free(ptr %t897)
  %t915 = insertvalue %T.CList undef, ptr %t901, 0
  %t916 = insertvalue %T.CList %t915, i64 %t898, 1
  ret %T.CList %t916
}
define %T.CList @lib_a_empty_strs() {
entry:
  %t917 = call %T.L_Str @snake_fn_lib_a_empty_strs()
  %t918 = extractvalue %T.L_Str %t917, 0
  %t919 = extractvalue %T.L_Str %t917, 1
  %t920 = getelementptr %T.CStr, ptr null, i64 %t919
  %t921 = ptrtoint ptr %t920 to i64
  %t922 = call ptr @snake_alloc(i64 %t921)
  br label %cabi_list_pre361
cabi_list_pre361:
  br label %cabi_list_loop362
cabi_list_loop362:
  %t923 = phi i64 [ 0, %cabi_list_pre361 ], [ %t924, %cabi_list_merge365 ]
  %t925 = icmp slt i64 %t923, %t919
  br i1 %t925, label %cabi_list_body363, label %cabi_list_done364
cabi_list_body363:
  %t926 = getelementptr %T.Str, ptr %t918, i64 %t923
  %t927 = load %T.Str, ptr %t926
  %t928 = extractvalue %T.Str %t927, 0
  %t929 = extractvalue %T.Str %t927, 1
  %t930 = extractvalue %T.Str %t927, 2
  br i1 %t930, label %cabi_str_owned366, label %cabi_str_clone367
cabi_str_owned366:
  br label %cabi_list_merge365
cabi_str_clone367:
  %t931 = call ptr @snake_str_clone(ptr %t928, i64 %t929)
  br label %cabi_list_merge365
cabi_list_merge365:
  %t932 = phi ptr [ %t928, %cabi_str_owned366 ], [ %t931, %cabi_str_clone367 ]
  %t933 = insertvalue %T.CStr undef, ptr %t932, 0
  %t934 = insertvalue %T.CStr %t933, i64 %t929, 1
  %t935 = getelementptr %T.CStr, ptr %t922, i64 %t923
  store %T.CStr %t934, ptr %t935
  %t924 = add i64 %t923, 1
  br label %cabi_list_loop362
cabi_list_done364:
  call void @snake_free(ptr %t918)
  %t936 = insertvalue %T.CList undef, ptr %t922, 0
  %t937 = insertvalue %T.CList %t936, i64 %t919, 1
  ret %T.CList %t937
}
define %T.CList @lib_a_nested_echo(%T.CList %arg0) {
entry:
  %t938 = extractvalue %T.CList %arg0, 0
  %t939 = extractvalue %T.CList %arg0, 1
  %t940 = getelementptr %T.L_Int, ptr null, i64 %t939
  %t941 = ptrtoint ptr %t940 to i64
  %t942 = call ptr @snake_alloc(i64 %t941)
  br label %snake_list_pre368
snake_list_pre368:
  br label %snake_list_loop369
snake_list_loop369:
  %t943 = phi i64 [ 0, %snake_list_pre368 ], [ %t944, %snake_list_merge372 ]
  %t945 = icmp slt i64 %t943, %t939
  br i1 %t945, label %snake_list_body370, label %snake_list_done371
snake_list_body370:
  %t946 = getelementptr %T.CList, ptr %t938, i64 %t943
  %t947 = load %T.CList, ptr %t946
  %t948 = extractvalue %T.CList %t947, 0
  %t949 = extractvalue %T.CList %t947, 1
  %t950 = insertvalue %T.L_Int undef, ptr %t948, 0
  %t951 = insertvalue %T.L_Int %t950, i64 %t949, 1
  br label %snake_list_merge372
snake_list_merge372:
  %t952 = getelementptr %T.L_Int, ptr %t942, i64 %t943
  store %T.L_Int %t951, ptr %t952
  %t944 = add i64 %t943, 1
  br label %snake_list_loop369
snake_list_done371:
  call void @snake_free(ptr %t938)
  %t953 = insertvalue %T.L_L_Int undef, ptr %t942, 0
  %t954 = insertvalue %T.L_L_Int %t953, i64 %t939, 1
  %t955 = call %T.L_L_Int @snake_fn_lib_a_nested_echo(%T.L_L_Int %t954)
  %t956 = extractvalue %T.L_L_Int %t955, 0
  %t957 = extractvalue %T.L_L_Int %t955, 1
  %t958 = getelementptr %T.CList, ptr null, i64 %t957
  %t959 = ptrtoint ptr %t958 to i64
  %t960 = call ptr @snake_alloc(i64 %t959)
  br label %cabi_list_pre373
cabi_list_pre373:
  br label %cabi_list_loop374
cabi_list_loop374:
  %t961 = phi i64 [ 0, %cabi_list_pre373 ], [ %t962, %cabi_list_merge377 ]
  %t963 = icmp slt i64 %t961, %t957
  br i1 %t963, label %cabi_list_body375, label %cabi_list_done376
cabi_list_body375:
  %t964 = getelementptr %T.L_Int, ptr %t956, i64 %t961
  %t965 = load %T.L_Int, ptr %t964
  %t966 = extractvalue %T.L_Int %t965, 0
  %t967 = extractvalue %T.L_Int %t965, 1
  %t968 = insertvalue %T.CList undef, ptr %t966, 0
  %t969 = insertvalue %T.CList %t968, i64 %t967, 1
  br label %cabi_list_merge377
cabi_list_merge377:
  %t970 = getelementptr %T.CList, ptr %t960, i64 %t961
  store %T.CList %t969, ptr %t970
  %t962 = add i64 %t961, 1
  br label %cabi_list_loop374
cabi_list_done376:
  call void @snake_free(ptr %t956)
  %t971 = insertvalue %T.CList undef, ptr %t960, 0
  %t972 = insertvalue %T.CList %t971, i64 %t957, 1
  ret %T.CList %t972
}
define %T.CList @lib_a_nested_make() {
entry:
  %t973 = call %T.L_L_Int @snake_fn_lib_a_nested_make()
  %t974 = extractvalue %T.L_L_Int %t973, 0
  %t975 = extractvalue %T.L_L_Int %t973, 1
  %t976 = getelementptr %T.CList, ptr null, i64 %t975
  %t977 = ptrtoint ptr %t976 to i64
  %t978 = call ptr @snake_alloc(i64 %t977)
  br label %cabi_list_pre378
cabi_list_pre378:
  br label %cabi_list_loop379
cabi_list_loop379:
  %t979 = phi i64 [ 0, %cabi_list_pre378 ], [ %t980, %cabi_list_merge382 ]
  %t981 = icmp slt i64 %t979, %t975
  br i1 %t981, label %cabi_list_body380, label %cabi_list_done381
cabi_list_body380:
  %t982 = getelementptr %T.L_Int, ptr %t974, i64 %t979
  %t983 = load %T.L_Int, ptr %t982
  %t984 = extractvalue %T.L_Int %t983, 0
  %t985 = extractvalue %T.L_Int %t983, 1
  %t986 = insertvalue %T.CList undef, ptr %t984, 0
  %t987 = insertvalue %T.CList %t986, i64 %t985, 1
  br label %cabi_list_merge382
cabi_list_merge382:
  %t988 = getelementptr %T.CList, ptr %t978, i64 %t979
  store %T.CList %t987, ptr %t988
  %t980 = add i64 %t979, 1
  br label %cabi_list_loop379
cabi_list_done381:
  call void @snake_free(ptr %t974)
  %t989 = insertvalue %T.CList undef, ptr %t978, 0
  %t990 = insertvalue %T.CList %t989, i64 %t975, 1
  ret %T.CList %t990
}
define %T.CList @lib_a_nested_str_make() {
entry:
  %t991 = call %T.L_L_Str @snake_fn_lib_a_nested_str_make()
  %t992 = extractvalue %T.L_L_Str %t991, 0
  %t993 = extractvalue %T.L_L_Str %t991, 1
  %t994 = getelementptr %T.CList, ptr null, i64 %t993
  %t995 = ptrtoint ptr %t994 to i64
  %t996 = call ptr @snake_alloc(i64 %t995)
  br label %cabi_list_pre383
cabi_list_pre383:
  br label %cabi_list_loop384
cabi_list_loop384:
  %t997 = phi i64 [ 0, %cabi_list_pre383 ], [ %t998, %cabi_list_merge387 ]
  %t999 = icmp slt i64 %t997, %t993
  br i1 %t999, label %cabi_list_body385, label %cabi_list_done386
cabi_list_body385:
  %t1000 = getelementptr %T.L_Str, ptr %t992, i64 %t997
  %t1001 = load %T.L_Str, ptr %t1000
  %t1002 = extractvalue %T.L_Str %t1001, 0
  %t1003 = extractvalue %T.L_Str %t1001, 1
  %t1004 = getelementptr %T.CStr, ptr null, i64 %t1003
  %t1005 = ptrtoint ptr %t1004 to i64
  %t1006 = call ptr @snake_alloc(i64 %t1005)
  br label %cabi_list_pre388
cabi_list_pre388:
  br label %cabi_list_loop389
cabi_list_loop389:
  %t1007 = phi i64 [ 0, %cabi_list_pre388 ], [ %t1008, %cabi_list_merge392 ]
  %t1009 = icmp slt i64 %t1007, %t1003
  br i1 %t1009, label %cabi_list_body390, label %cabi_list_done391
cabi_list_body390:
  %t1010 = getelementptr %T.Str, ptr %t1002, i64 %t1007
  %t1011 = load %T.Str, ptr %t1010
  %t1012 = extractvalue %T.Str %t1011, 0
  %t1013 = extractvalue %T.Str %t1011, 1
  %t1014 = extractvalue %T.Str %t1011, 2
  br i1 %t1014, label %cabi_str_owned393, label %cabi_str_clone394
cabi_str_owned393:
  br label %cabi_list_merge392
cabi_str_clone394:
  %t1015 = call ptr @snake_str_clone(ptr %t1012, i64 %t1013)
  br label %cabi_list_merge392
cabi_list_merge392:
  %t1016 = phi ptr [ %t1012, %cabi_str_owned393 ], [ %t1015, %cabi_str_clone394 ]
  %t1017 = insertvalue %T.CStr undef, ptr %t1016, 0
  %t1018 = insertvalue %T.CStr %t1017, i64 %t1013, 1
  %t1019 = getelementptr %T.CStr, ptr %t1006, i64 %t1007
  store %T.CStr %t1018, ptr %t1019
  %t1008 = add i64 %t1007, 1
  br label %cabi_list_loop389
cabi_list_done391:
  call void @snake_free(ptr %t1002)
  %t1020 = insertvalue %T.CList undef, ptr %t1006, 0
  %t1021 = insertvalue %T.CList %t1020, i64 %t1003, 1
  br label %cabi_list_merge387
cabi_list_merge387:
  %t1022 = getelementptr %T.CList, ptr %t996, i64 %t997
  store %T.CList %t1021, ptr %t1022
  %t998 = add i64 %t997, 1
  br label %cabi_list_loop384
cabi_list_done386:
  call void @snake_free(ptr %t992)
  %t1023 = insertvalue %T.CList undef, ptr %t996, 0
  %t1024 = insertvalue %T.CList %t1023, i64 %t993, 1
  ret %T.CList %t1024
}
define %T.CStr @lib_a_nested_str_join(%T.CList %arg0) {
entry:
  %t1025 = extractvalue %T.CList %arg0, 0
  %t1026 = extractvalue %T.CList %arg0, 1
  %t1027 = getelementptr %T.L_Str, ptr null, i64 %t1026
  %t1028 = ptrtoint ptr %t1027 to i64
  %t1029 = call ptr @snake_alloc(i64 %t1028)
  br label %snake_list_pre395
snake_list_pre395:
  br label %snake_list_loop396
snake_list_loop396:
  %t1030 = phi i64 [ 0, %snake_list_pre395 ], [ %t1031, %snake_list_merge399 ]
  %t1032 = icmp slt i64 %t1030, %t1026
  br i1 %t1032, label %snake_list_body397, label %snake_list_done398
snake_list_body397:
  %t1033 = getelementptr %T.CList, ptr %t1025, i64 %t1030
  %t1034 = load %T.CList, ptr %t1033
  %t1035 = extractvalue %T.CList %t1034, 0
  %t1036 = extractvalue %T.CList %t1034, 1
  %t1037 = getelementptr %T.Str, ptr null, i64 %t1036
  %t1038 = ptrtoint ptr %t1037 to i64
  %t1039 = call ptr @snake_alloc(i64 %t1038)
  br label %snake_list_pre400
snake_list_pre400:
  br label %snake_list_loop401
snake_list_loop401:
  %t1040 = phi i64 [ 0, %snake_list_pre400 ], [ %t1041, %snake_list_merge404 ]
  %t1042 = icmp slt i64 %t1040, %t1036
  br i1 %t1042, label %snake_list_body402, label %snake_list_done403
snake_list_body402:
  %t1043 = getelementptr %T.CStr, ptr %t1035, i64 %t1040
  %t1044 = load %T.CStr, ptr %t1043
  %t1045 = extractvalue %T.CStr %t1044, 0
  %t1046 = extractvalue %T.CStr %t1044, 1
  %t1047 = insertvalue %T.Str undef, ptr %t1045, 0
  %t1048 = insertvalue %T.Str %t1047, i64 %t1046, 1
  %t1049 = insertvalue %T.Str %t1048, i1 true, 2
  br label %snake_list_merge404
snake_list_merge404:
  %t1050 = getelementptr %T.Str, ptr %t1039, i64 %t1040
  store %T.Str %t1049, ptr %t1050
  %t1041 = add i64 %t1040, 1
  br label %snake_list_loop401
snake_list_done403:
  call void @snake_free(ptr %t1035)
  %t1051 = insertvalue %T.L_Str undef, ptr %t1039, 0
  %t1052 = insertvalue %T.L_Str %t1051, i64 %t1036, 1
  br label %snake_list_merge399
snake_list_merge399:
  %t1053 = getelementptr %T.L_Str, ptr %t1029, i64 %t1030
  store %T.L_Str %t1052, ptr %t1053
  %t1031 = add i64 %t1030, 1
  br label %snake_list_loop396
snake_list_done398:
  call void @snake_free(ptr %t1025)
  %t1054 = insertvalue %T.L_L_Str undef, ptr %t1029, 0
  %t1055 = insertvalue %T.L_L_Str %t1054, i64 %t1026, 1
  %t1056 = call %T.Str @snake_fn_lib_a_nested_str_join(%T.L_L_Str %t1055)
  %t1057 = extractvalue %T.Str %t1056, 0
  %t1058 = extractvalue %T.Str %t1056, 1
  %t1059 = extractvalue %T.Str %t1056, 2
  br i1 %t1059, label %export_owned405, label %export_clone406
export_owned405:
  br label %export_done407
export_clone406:
  %t1060 = call ptr @snake_str_clone(ptr %t1057, i64 %t1058)
  br label %export_done407
export_done407:
  %t1061 = phi ptr [ %t1057, %export_owned405 ], [ %t1060, %export_clone406 ]
  %t1062 = insertvalue %T.CStr undef, ptr %t1061, 0
  %t1063 = insertvalue %T.CStr %t1062, i64 %t1058, 1
  ret %T.CStr %t1063
}
define %T.COption @lib_a_opt_inc(%T.COption %arg0) {
entry:
  %t1064 = extractvalue %T.COption %arg0, 0
  %t1065 = extractvalue %T.COption %arg0, 1
  %t1066 = icmp eq i64 %t1064, 0
  %t1067 = select i1 %t1066, i64 0, i64 1
  %t1068 = select i1 %t1066, i64 %t1065, i64 0
  %t1069 = insertvalue %T.P_O_Int_0 undef, i64 %t1068, 0
  %t1070 = insertvalue %T.O_Int undef, i64 %t1067, 0
  %t1071 = insertvalue %T.O_Int %t1070, %T.P_O_Int_0 %t1069, 1
  %t1072 = call %T.O_Int @snake_fn_lib_a_opt_inc(%T.O_Int %t1071)
  %t1073 = extractvalue %T.O_Int %t1072, 0
  %t1074 = extractvalue %T.O_Int %t1072, 1
  %t1075 = extractvalue %T.P_O_Int_0 %t1074, 0
  %t1076 = icmp eq i64 %t1073, 0
  %t1077 = select i1 %t1076, i64 0, i64 1
  %t1078 = select i1 %t1076, i64 %t1075, i64 0
  %t1079 = insertvalue %T.COption undef, i64 %t1077, 0
  %t1080 = insertvalue %T.COption %t1079, i64 %t1078, 1
  ret %T.COption %t1080
}
define %T.COption @lib_a_opt_not(%T.COption %arg0) {
entry:
  %t1081 = extractvalue %T.COption %arg0, 0
  %t1082 = extractvalue %T.COption %arg0, 1
  %t1083 = icmp eq i64 %t1081, 0
  %t1084 = select i1 %t1083, i64 0, i64 1
  %t1085 = select i1 %t1083, i64 %t1082, i64 0
  %t1086 = icmp ne i64 %t1085, 0
  %t1087 = insertvalue %T.P_O_Bool_0 undef, i1 %t1086, 0
  %t1088 = insertvalue %T.O_Bool undef, i64 %t1084, 0
  %t1089 = insertvalue %T.O_Bool %t1088, %T.P_O_Bool_0 %t1087, 1
  %t1090 = call %T.O_Bool @snake_fn_lib_a_opt_not(%T.O_Bool %t1089)
  %t1091 = extractvalue %T.O_Bool %t1090, 0
  %t1092 = extractvalue %T.O_Bool %t1090, 1
  %t1093 = extractvalue %T.P_O_Bool_0 %t1092, 0
  %t1094 = zext i1 %t1093 to i64
  %t1095 = icmp eq i64 %t1091, 0
  %t1096 = select i1 %t1095, i64 0, i64 1
  %t1097 = select i1 %t1095, i64 %t1094, i64 0
  %t1098 = insertvalue %T.COption undef, i64 %t1096, 0
  %t1099 = insertvalue %T.COption %t1098, i64 %t1097, 1
  ret %T.COption %t1099
}
define i64 @lib_a_opt_str_len(ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t1100 = load %T.COptionStr, ptr %arg0
  %t1101 = extractvalue %T.COptionStr %t1100, 0
  %t1102 = extractvalue %T.COptionStr %t1100, 1
  %t1103 = extractvalue %T.CStr %t1102, 0
  %t1104 = extractvalue %T.CStr %t1102, 1
  %t1105 = icmp eq i64 %t1101, 0
  %t1106 = select i1 %t1105, i64 0, i64 1
  %t1107 = select i1 %t1105, ptr %t1103, ptr null
  %t1108 = select i1 %t1105, i64 %t1104, i64 0
  %t1109 = insertvalue %T.Str undef, ptr %t1107, 0
  %t1110 = insertvalue %T.Str %t1109, i64 %t1108, 1
  %t1111 = insertvalue %T.Str %t1110, i1 %t1105, 2
  %t1112 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1111, 0
  %t1113 = insertvalue %T.O_Str undef, i64 %t1106, 0
  %t1114 = insertvalue %T.O_Str %t1113, %T.P_O_Str_0 %t1112, 1
  %t1115 = call i64 @snake_fn_lib_a_opt_str_len(%T.O_Str %t1114)
  ret i64 %t1115
}
define void @lib_a_opt_str_wrap(ptr sret(%T.COptionStr) align 8 %sret, ptr byval(%T.COptionStr) align 8 %arg0) {
entry:
  %t1116 = load %T.COptionStr, ptr %arg0
  %t1117 = extractvalue %T.COptionStr %t1116, 0
  %t1118 = extractvalue %T.COptionStr %t1116, 1
  %t1119 = extractvalue %T.CStr %t1118, 0
  %t1120 = extractvalue %T.CStr %t1118, 1
  %t1121 = icmp eq i64 %t1117, 0
  %t1122 = select i1 %t1121, i64 0, i64 1
  %t1123 = select i1 %t1121, ptr %t1119, ptr null
  %t1124 = select i1 %t1121, i64 %t1120, i64 0
  %t1125 = insertvalue %T.Str undef, ptr %t1123, 0
  %t1126 = insertvalue %T.Str %t1125, i64 %t1124, 1
  %t1127 = insertvalue %T.Str %t1126, i1 %t1121, 2
  %t1128 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1127, 0
  %t1129 = insertvalue %T.O_Str undef, i64 %t1122, 0
  %t1130 = insertvalue %T.O_Str %t1129, %T.P_O_Str_0 %t1128, 1
  %t1131 = call %T.O_Str @snake_fn_lib_a_opt_str_wrap(%T.O_Str %t1130)
  %t1132 = extractvalue %T.O_Str %t1131, 0
  %t1133 = extractvalue %T.O_Str %t1131, 1
  %t1134 = extractvalue %T.P_O_Str_0 %t1133, 0
  %t1135 = extractvalue %T.Str %t1134, 0
  %t1136 = extractvalue %T.Str %t1134, 1
  %t1137 = extractvalue %T.Str %t1134, 2
  %t1138 = icmp eq i64 %t1132, 0
  br i1 %t1138, label %cabi_optstr_some408, label %cabi_optstr_none409
cabi_optstr_some408:
  br i1 %t1137, label %cabi_optstr_owned410, label %cabi_optstr_clone411
cabi_optstr_owned410:
  br label %cabi_optstr_merge412
cabi_optstr_clone411:
  %t1139 = call ptr @snake_str_clone(ptr %t1135, i64 %t1136)
  br label %cabi_optstr_merge412
cabi_optstr_none409:
  br label %cabi_optstr_merge412
cabi_optstr_merge412:
  %t1140 = phi ptr [ %t1135, %cabi_optstr_owned410 ], [ %t1139, %cabi_optstr_clone411 ], [ null, %cabi_optstr_none409 ]
  %t1141 = select i1 %t1138, i64 %t1136, i64 0
  %t1142 = insertvalue %T.CStr undef, ptr %t1140, 0
  %t1143 = insertvalue %T.CStr %t1142, i64 %t1141, 1
  %t1144 = select i1 %t1138, i64 0, i64 1
  %t1145 = insertvalue %T.COptionStr undef, i64 %t1144, 0
  %t1146 = insertvalue %T.COptionStr %t1145, %T.CStr %t1143, 1
  store %T.COptionStr %t1146, ptr %sret
  ret void
}
define void @lib_a_opt_str_lit(ptr sret(%T.COptionStr) align 8 %sret) {
entry:
  %t1147 = call %T.O_Str @snake_fn_lib_a_opt_str_lit()
  %t1148 = extractvalue %T.O_Str %t1147, 0
  %t1149 = extractvalue %T.O_Str %t1147, 1
  %t1150 = extractvalue %T.P_O_Str_0 %t1149, 0
  %t1151 = extractvalue %T.Str %t1150, 0
  %t1152 = extractvalue %T.Str %t1150, 1
  %t1153 = extractvalue %T.Str %t1150, 2
  %t1154 = icmp eq i64 %t1148, 0
  br i1 %t1154, label %cabi_optstr_some413, label %cabi_optstr_none414
cabi_optstr_some413:
  br i1 %t1153, label %cabi_optstr_owned415, label %cabi_optstr_clone416
cabi_optstr_owned415:
  br label %cabi_optstr_merge417
cabi_optstr_clone416:
  %t1155 = call ptr @snake_str_clone(ptr %t1151, i64 %t1152)
  br label %cabi_optstr_merge417
cabi_optstr_none414:
  br label %cabi_optstr_merge417
cabi_optstr_merge417:
  %t1156 = phi ptr [ %t1151, %cabi_optstr_owned415 ], [ %t1155, %cabi_optstr_clone416 ], [ null, %cabi_optstr_none414 ]
  %t1157 = select i1 %t1154, i64 %t1152, i64 0
  %t1158 = insertvalue %T.CStr undef, ptr %t1156, 0
  %t1159 = insertvalue %T.CStr %t1158, i64 %t1157, 1
  %t1160 = select i1 %t1154, i64 0, i64 1
  %t1161 = insertvalue %T.COptionStr undef, i64 %t1160, 0
  %t1162 = insertvalue %T.COptionStr %t1161, %T.CStr %t1159, 1
  store %T.COptionStr %t1162, ptr %sret
  ret void
}
define i64 @lib_a_opt_list_len(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1163 = load %T.COptionList, ptr %arg0
  %t1164 = extractvalue %T.COptionList %t1163, 0
  %t1165 = extractvalue %T.COptionList %t1163, 1
  %t1166 = icmp eq i64 %t1164, 0
  br i1 %t1166, label %snake_optlist_some418, label %snake_optlist_none419
snake_optlist_some418:
  %t1167 = extractvalue %T.CList %t1165, 0
  %t1168 = extractvalue %T.CList %t1165, 1
  %t1169 = insertvalue %T.L_Int undef, ptr %t1167, 0
  %t1170 = insertvalue %T.L_Int %t1169, i64 %t1168, 1
  br label %snake_optlist_merge420
snake_optlist_none419:
  br label %snake_optlist_merge420
snake_optlist_merge420:
  %t1171 = phi %T.L_Int [ %t1170, %snake_optlist_some418 ], [ zeroinitializer, %snake_optlist_none419 ]
  %t1172 = select i1 %t1166, i64 0, i64 1
  %t1173 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1171, 0
  %t1174 = insertvalue %T.O_L_Int undef, i64 %t1172, 0
  %t1175 = insertvalue %T.O_L_Int %t1174, %T.P_O_L_Int_0 %t1173, 1
  %t1176 = call i64 @snake_fn_lib_a_opt_list_len(%T.O_L_Int %t1175)
  ret i64 %t1176
}
define void @lib_a_opt_list_echo(ptr sret(%T.COptionList) align 8 %sret, ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1177 = load %T.COptionList, ptr %arg0
  %t1178 = extractvalue %T.COptionList %t1177, 0
  %t1179 = extractvalue %T.COptionList %t1177, 1
  %t1180 = icmp eq i64 %t1178, 0
  br i1 %t1180, label %snake_optlist_some421, label %snake_optlist_none422
snake_optlist_some421:
  %t1181 = extractvalue %T.CList %t1179, 0
  %t1182 = extractvalue %T.CList %t1179, 1
  %t1183 = insertvalue %T.L_Int undef, ptr %t1181, 0
  %t1184 = insertvalue %T.L_Int %t1183, i64 %t1182, 1
  br label %snake_optlist_merge423
snake_optlist_none422:
  br label %snake_optlist_merge423
snake_optlist_merge423:
  %t1185 = phi %T.L_Int [ %t1184, %snake_optlist_some421 ], [ zeroinitializer, %snake_optlist_none422 ]
  %t1186 = select i1 %t1180, i64 0, i64 1
  %t1187 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1185, 0
  %t1188 = insertvalue %T.O_L_Int undef, i64 %t1186, 0
  %t1189 = insertvalue %T.O_L_Int %t1188, %T.P_O_L_Int_0 %t1187, 1
  %t1190 = call %T.O_L_Int @snake_fn_lib_a_opt_list_echo(%T.O_L_Int %t1189)
  %t1191 = extractvalue %T.O_L_Int %t1190, 0
  %t1192 = extractvalue %T.O_L_Int %t1190, 1
  %t1193 = extractvalue %T.P_O_L_Int_0 %t1192, 0
  %t1194 = icmp eq i64 %t1191, 0
  br i1 %t1194, label %cabi_optlist_some424, label %cabi_optlist_none425
cabi_optlist_some424:
  %t1195 = extractvalue %T.L_Int %t1193, 0
  %t1196 = extractvalue %T.L_Int %t1193, 1
  %t1197 = insertvalue %T.CList undef, ptr %t1195, 0
  %t1198 = insertvalue %T.CList %t1197, i64 %t1196, 1
  br label %cabi_optlist_merge426
cabi_optlist_none425:
  %t1199 = insertvalue %T.CList undef, ptr null, 0
  %t1200 = insertvalue %T.CList %t1199, i64 0, 1
  br label %cabi_optlist_merge426
cabi_optlist_merge426:
  %t1201 = phi %T.CList [ %t1198, %cabi_optlist_some424 ], [ %t1200, %cabi_optlist_none425 ]
  %t1202 = select i1 %t1194, i64 0, i64 1
  %t1203 = insertvalue %T.COptionList undef, i64 %t1202, 0
  %t1204 = insertvalue %T.COptionList %t1203, %T.CList %t1201, 1
  store %T.COptionList %t1204, ptr %sret
  ret void
}
define void @lib_a_opt_list_make(ptr sret(%T.COptionList) align 8 %sret) {
entry:
  %t1205 = call %T.O_L_Int @snake_fn_lib_a_opt_list_make()
  %t1206 = extractvalue %T.O_L_Int %t1205, 0
  %t1207 = extractvalue %T.O_L_Int %t1205, 1
  %t1208 = extractvalue %T.P_O_L_Int_0 %t1207, 0
  %t1209 = icmp eq i64 %t1206, 0
  br i1 %t1209, label %cabi_optlist_some427, label %cabi_optlist_none428
cabi_optlist_some427:
  %t1210 = extractvalue %T.L_Int %t1208, 0
  %t1211 = extractvalue %T.L_Int %t1208, 1
  %t1212 = insertvalue %T.CList undef, ptr %t1210, 0
  %t1213 = insertvalue %T.CList %t1212, i64 %t1211, 1
  br label %cabi_optlist_merge429
cabi_optlist_none428:
  %t1214 = insertvalue %T.CList undef, ptr null, 0
  %t1215 = insertvalue %T.CList %t1214, i64 0, 1
  br label %cabi_optlist_merge429
cabi_optlist_merge429:
  %t1216 = phi %T.CList [ %t1213, %cabi_optlist_some427 ], [ %t1215, %cabi_optlist_none428 ]
  %t1217 = select i1 %t1209, i64 0, i64 1
  %t1218 = insertvalue %T.COptionList undef, i64 %t1217, 0
  %t1219 = insertvalue %T.COptionList %t1218, %T.CList %t1216, 1
  store %T.COptionList %t1219, ptr %sret
  ret void
}
define %T.CStr @lib_a_opt_str_list_join(ptr byval(%T.COptionList) align 8 %arg0) {
entry:
  %t1220 = load %T.COptionList, ptr %arg0
  %t1221 = extractvalue %T.COptionList %t1220, 0
  %t1222 = extractvalue %T.COptionList %t1220, 1
  %t1223 = icmp eq i64 %t1221, 0
  br i1 %t1223, label %snake_optlist_some430, label %snake_optlist_none431
snake_optlist_some430:
  %t1224 = extractvalue %T.CList %t1222, 0
  %t1225 = extractvalue %T.CList %t1222, 1
  %t1226 = getelementptr %T.Str, ptr null, i64 %t1225
  %t1227 = ptrtoint ptr %t1226 to i64
  %t1228 = call ptr @snake_alloc(i64 %t1227)
  br label %snake_list_pre433
snake_list_pre433:
  br label %snake_list_loop434
snake_list_loop434:
  %t1229 = phi i64 [ 0, %snake_list_pre433 ], [ %t1230, %snake_list_merge437 ]
  %t1231 = icmp slt i64 %t1229, %t1225
  br i1 %t1231, label %snake_list_body435, label %snake_list_done436
snake_list_body435:
  %t1232 = getelementptr %T.CStr, ptr %t1224, i64 %t1229
  %t1233 = load %T.CStr, ptr %t1232
  %t1234 = extractvalue %T.CStr %t1233, 0
  %t1235 = extractvalue %T.CStr %t1233, 1
  %t1236 = insertvalue %T.Str undef, ptr %t1234, 0
  %t1237 = insertvalue %T.Str %t1236, i64 %t1235, 1
  %t1238 = insertvalue %T.Str %t1237, i1 true, 2
  br label %snake_list_merge437
snake_list_merge437:
  %t1239 = getelementptr %T.Str, ptr %t1228, i64 %t1229
  store %T.Str %t1238, ptr %t1239
  %t1230 = add i64 %t1229, 1
  br label %snake_list_loop434
snake_list_done436:
  call void @snake_free(ptr %t1224)
  %t1240 = insertvalue %T.L_Str undef, ptr %t1228, 0
  %t1241 = insertvalue %T.L_Str %t1240, i64 %t1225, 1
  br label %snake_optlist_merge432
snake_optlist_none431:
  br label %snake_optlist_merge432
snake_optlist_merge432:
  %t1242 = phi %T.L_Str [ %t1241, %snake_list_done436 ], [ zeroinitializer, %snake_optlist_none431 ]
  %t1243 = select i1 %t1223, i64 0, i64 1
  %t1244 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %t1242, 0
  %t1245 = insertvalue %T.O_L_Str undef, i64 %t1243, 0
  %t1246 = insertvalue %T.O_L_Str %t1245, %T.P_O_L_Str_0 %t1244, 1
  %t1247 = call %T.Str @snake_fn_lib_a_opt_str_list_join(%T.O_L_Str %t1246)
  %t1248 = extractvalue %T.Str %t1247, 0
  %t1249 = extractvalue %T.Str %t1247, 1
  %t1250 = extractvalue %T.Str %t1247, 2
  br i1 %t1250, label %export_owned438, label %export_clone439
export_owned438:
  br label %export_done440
export_clone439:
  %t1251 = call ptr @snake_str_clone(ptr %t1248, i64 %t1249)
  br label %export_done440
export_done440:
  %t1252 = phi ptr [ %t1248, %export_owned438 ], [ %t1251, %export_clone439 ]
  %t1253 = insertvalue %T.CStr undef, ptr %t1252, 0
  %t1254 = insertvalue %T.CStr %t1253, i64 %t1249, 1
  ret %T.CStr %t1254
}
define %T.CResult @lib_a_res_inc(%T.CResult %arg0) {
entry:
  %t1255 = extractvalue %T.CResult %arg0, 0
  %t1256 = extractvalue %T.CResult %arg0, 1
  %t1257 = icmp eq i64 %t1255, 0
  %t1258 = select i1 %t1257, i64 0, i64 1
  %t1259 = insertvalue %T.P_R_Int_Int_0 undef, i64 %t1256, 0
  %t1260 = insertvalue %T.P_R_Int_Int_1 undef, i64 %t1256, 0
  %t1261 = insertvalue %T.R_Int_Int undef, i64 %t1258, 0
  %t1262 = insertvalue %T.R_Int_Int %t1261, %T.P_R_Int_Int_0 %t1259, 1
  %t1263 = insertvalue %T.R_Int_Int %t1262, %T.P_R_Int_Int_1 %t1260, 2
  %t1264 = call %T.R_Int_Int @snake_fn_lib_a_res_inc(%T.R_Int_Int %t1263)
  %t1265 = extractvalue %T.R_Int_Int %t1264, 0
  %t1266 = extractvalue %T.R_Int_Int %t1264, 1
  %t1267 = extractvalue %T.R_Int_Int %t1264, 2
  %t1268 = extractvalue %T.P_R_Int_Int_0 %t1266, 0
  %t1269 = extractvalue %T.P_R_Int_Int_1 %t1267, 0
  %t1270 = icmp eq i64 %t1265, 0
  %t1271 = select i1 %t1270, i64 0, i64 1
  %t1272 = select i1 %t1270, i64 %t1268, i64 %t1269
  %t1273 = insertvalue %T.CResult undef, i64 %t1271, 0
  %t1274 = insertvalue %T.CResult %t1273, i64 %t1272, 1
  ret %T.CResult %t1274
}
define %T.CResult @lib_a_res_mixed(%T.CResult %arg0) {
entry:
  %t1275 = extractvalue %T.CResult %arg0, 0
  %t1276 = extractvalue %T.CResult %arg0, 1
  %t1277 = icmp eq i64 %t1275, 0
  %t1278 = select i1 %t1277, i64 0, i64 1
  %t1279 = icmp ne i64 %t1276, 0
  %t1280 = insertvalue %T.P_R_Int_Bool_0 undef, i64 %t1276, 0
  %t1281 = insertvalue %T.P_R_Int_Bool_1 undef, i1 %t1279, 0
  %t1282 = insertvalue %T.R_Int_Bool undef, i64 %t1278, 0
  %t1283 = insertvalue %T.R_Int_Bool %t1282, %T.P_R_Int_Bool_0 %t1280, 1
  %t1284 = insertvalue %T.R_Int_Bool %t1283, %T.P_R_Int_Bool_1 %t1281, 2
  %t1285 = call %T.R_Int_Bool @snake_fn_lib_a_res_mixed(%T.R_Int_Bool %t1284)
  %t1286 = extractvalue %T.R_Int_Bool %t1285, 0
  %t1287 = extractvalue %T.R_Int_Bool %t1285, 1
  %t1288 = extractvalue %T.R_Int_Bool %t1285, 2
  %t1289 = extractvalue %T.P_R_Int_Bool_0 %t1287, 0
  %t1290 = extractvalue %T.P_R_Int_Bool_1 %t1288, 0
  %t1291 = zext i1 %t1290 to i64
  %t1292 = icmp eq i64 %t1286, 0
  %t1293 = select i1 %t1292, i64 0, i64 1
  %t1294 = select i1 %t1292, i64 %t1289, i64 %t1291
  %t1295 = insertvalue %T.CResult undef, i64 %t1293, 0
  %t1296 = insertvalue %T.CResult %t1295, i64 %t1294, 1
  ret %T.CResult %t1296
}
define void @lib_a_resstr_wrap(ptr sret(%T.CResultStr) align 8 %sret, ptr byval(%T.CResultStr) align 8 %arg0) {
entry:
  %t1297 = load %T.CResultStr, ptr %arg0
  %t1298 = extractvalue %T.CResultStr %t1297, 0
  %t1299 = extractvalue %T.CResultStr %t1297, 1
  %t1300 = extractvalue %T.CStr %t1299, 0
  %t1301 = extractvalue %T.CStr %t1299, 1
  %t1302 = icmp eq i64 %t1298, 0
  %t1303 = select i1 %t1302, i64 0, i64 1
  %t1304 = select i1 %t1302, ptr %t1300, ptr null
  %t1305 = select i1 %t1302, i64 %t1301, i64 0
  %t1306 = select i1 %t1302, ptr null, ptr %t1300
  %t1307 = select i1 %t1302, i64 0, i64 %t1301
  %t1308 = select i1 %t1302, i1 true, i1 false
  %t1309 = select i1 %t1302, i1 false, i1 true
  %t1310 = insertvalue %T.Str undef, ptr %t1304, 0
  %t1311 = insertvalue %T.Str %t1310, i64 %t1305, 1
  %t1312 = insertvalue %T.Str %t1311, i1 %t1308, 2
  %t1313 = insertvalue %T.Str undef, ptr %t1306, 0
  %t1314 = insertvalue %T.Str %t1313, i64 %t1307, 1
  %t1315 = insertvalue %T.Str %t1314, i1 %t1309, 2
  %t1316 = insertvalue %T.P_R_Str_Str_0 undef, %T.Str %t1312, 0
  %t1317 = insertvalue %T.P_R_Str_Str_1 undef, %T.Str %t1315, 0
  %t1318 = insertvalue %T.R_Str_Str undef, i64 %t1303, 0
  %t1319 = insertvalue %T.R_Str_Str %t1318, %T.P_R_Str_Str_0 %t1316, 1
  %t1320 = insertvalue %T.R_Str_Str %t1319, %T.P_R_Str_Str_1 %t1317, 2
  %t1321 = call %T.R_Str_Str @snake_fn_lib_a_resstr_wrap(%T.R_Str_Str %t1320)
  %t1322 = extractvalue %T.R_Str_Str %t1321, 0
  %t1323 = extractvalue %T.R_Str_Str %t1321, 1
  %t1324 = extractvalue %T.R_Str_Str %t1321, 2
  %t1325 = extractvalue %T.P_R_Str_Str_0 %t1323, 0
  %t1326 = extractvalue %T.P_R_Str_Str_1 %t1324, 0
  %t1327 = extractvalue %T.Str %t1325, 0
  %t1328 = extractvalue %T.Str %t1325, 1
  %t1329 = extractvalue %T.Str %t1325, 2
  %t1330 = extractvalue %T.Str %t1326, 0
  %t1331 = extractvalue %T.Str %t1326, 1
  %t1332 = extractvalue %T.Str %t1326, 2
  %t1333 = icmp eq i64 %t1322, 0
  %t1334 = select i1 %t1333, ptr %t1327, ptr %t1330
  %t1335 = select i1 %t1333, i64 %t1328, i64 %t1331
  %t1336 = select i1 %t1333, i1 %t1329, i1 %t1332
  br i1 %t1336, label %cabi_resstr_owned441, label %cabi_resstr_clone442
cabi_resstr_owned441:
  br label %cabi_resstr_merge443
cabi_resstr_clone442:
  %t1337 = call ptr @snake_str_clone(ptr %t1334, i64 %t1335)
  br label %cabi_resstr_merge443
cabi_resstr_merge443:
  %t1338 = phi ptr [ %t1334, %cabi_resstr_owned441 ], [ %t1337, %cabi_resstr_clone442 ]
  %t1339 = select i1 %t1333, i64 0, i64 1
  %t1340 = insertvalue %T.CStr undef, ptr %t1338, 0
  %t1341 = insertvalue %T.CStr %t1340, i64 %t1335, 1
  %t1342 = insertvalue %T.CResultStr undef, i64 %t1339, 0
  %t1343 = insertvalue %T.CResultStr %t1342, %T.CStr %t1341, 1
  store %T.CResultStr %t1343, ptr %sret
  ret void
}
