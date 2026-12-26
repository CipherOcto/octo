; ModuleID = 'snake'
source_filename = "snake"

target triple = "wasm32-unknown-unknown"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
%T.COptionList = type { i64, %T.CList }
%T.L_Bool = type { ptr, i64 }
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

@.trap.0 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:2:14: runtime error: integer overflow in `+`", align 1
@.trap.1 = private unnamed_addr constant [69 x i8] c"tests/wasm/library.snake:5:22: runtime error: integer overflow in `+`", align 1
@.trap.2 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:20:14: runtime error: integer overflow in `+`", align 1
@.trap.3 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:25:23: runtime error: integer overflow in `+`", align 1
@.trap.4 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:15: runtime error: list index out of bounds", align 1
@.trap.5 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:19: runtime error: integer overflow in `*`", align 1
@.trap.6 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:29:26: runtime error: list index out of bounds", align 1
@.trap.7 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:29:30: runtime error: integer overflow in `*`", align 1
@.trap.8 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:35:27: runtime error: integer overflow in `+`", align 1
@.trap.9 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:22: runtime error: list index out of bounds", align 1
@.trap.10 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:39:36: runtime error: list index out of bounds", align 1
@.trap.11 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:46:18: runtime error: list index out of bounds", align 1
@.trap.12 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:58:17: runtime error: list index out of bounds", align 1
@.trap.13 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:60:32: runtime error: list index out of bounds", align 1
@.trap.14 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:60:27: runtime error: integer overflow in `+`", align 1
@.trap.15 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:72:17: runtime error: list index out of bounds", align 1
@.trap.16 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:74:23: runtime error: list index out of bounds", align 1
@.trap.17 = private unnamed_addr constant [70 x i8] c"tests/wasm/library.snake:80:27: runtime error: integer overflow in `+`", align 1
@.trap.18 = private unnamed_addr constant [76 x i8] c"tests/wasm/library.snake:96:20: runtime error: integer overflow in unary `-`", align 1
@.trap.19 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:113:31: runtime error: integer overflow in `+`", align 1
@.trap.20 = private unnamed_addr constant [77 x i8] c"tests/wasm/library.snake:116:20: runtime error: integer overflow in unary `-`", align 1
@.trap.21 = private unnamed_addr constant [77 x i8] c"tests/wasm/library.snake:131:20: runtime error: integer overflow in unary `-`", align 1

@llvm.used = appending global [26 x ptr] [ptr @wasm_add, ptr @wasm_flag, ptr @wasm_greet, ptr @wasm_lit, ptr @wasm_eq, ptr @wasm_overflow, ptr @wasm_sum, ptr @wasm_twice, ptr @wasm_count_true, ptr @wasm_invert, ptr @wasm_join_strs, ptr @wasm_echo_strs, ptr @wasm_make_strs, ptr @wasm_nested_sum, ptr @wasm_nested_make, ptr @wasm_nested_str_make, ptr @wasm_nested_str_join, ptr @wasm_opt_inc, ptr @wasm_opt_not, ptr @wasm_opt_str_len, ptr @wasm_opt_str_wrap, ptr @wasm_opt_str_lit, ptr @wasm_opt_list_sum, ptr @wasm_opt_list_make, ptr @wasm_opt_list_none, ptr @wasm_opt_str_list_len], section "llvm.metadata"

define internal void @snake_drop_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  call void @snake_free(ptr %h0)
  ret void
}
define internal %T.L_Bool @snake_clone_L_Bool(%T.L_Bool %v) {
entry:
  %h0 = extractvalue %T.L_Bool %v, 0
  %h1 = extractvalue %T.L_Bool %v, 1
  %h2 = getelementptr i1, ptr null, i64 %h1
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
  %h8 = getelementptr i1, ptr %h0, i64 %h6
  %h9 = load i1, ptr %h8
  %h10 = getelementptr i1, ptr %h4, i64 %h6
  store i1 %h9, ptr %h10
  %h11 = add i64 %h6, 1
  store i64 %h11, ptr %h5
  br label %loop0
done2:
  %h12 = insertvalue %T.L_Bool undef, ptr %h4, 0
  %h13 = insertvalue %T.L_Bool %h12, i64 %h1, 1
  ret %T.L_Bool %h13
}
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
  call void @snake_abort(ptr @.trap.0, i64 69)
  unreachable
ok1:
  store i64 %t2, ptr %l1
  %t4 = load i64, ptr %l1
  store i64 %t4, ptr %l2
  %t5 = load i64, ptr %l2
  ret i64 %t5
}
define internal i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca i64
  store i64 %arg0, ptr %l0
  store i64 %arg1, ptr %l1
  %t6 = load i64, ptr %l0
  %t7 = call i64 @snake_fn_helper(i64 %t6)
  store i64 %t7, ptr %l2
  %t8 = load i64, ptr %l2
  %t9 = load i64, ptr %l1
  %t10 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 %t9)
  %t11 = extractvalue { i64, i1 } %t10, 0
  %t12 = extractvalue { i64, i1 } %t10, 1
  br i1 %t12, label %trap2, label %ok3
trap2:
  call void @snake_abort(ptr @.trap.1, i64 69)
  unreachable
ok3:
  store i64 %t11, ptr %l3
  %t13 = load i64, ptr %l3
  store i64 %t13, ptr %l4
  %t14 = load i64, ptr %l4
  ret i64 %t14
}
define internal i1 @snake_fn_wasm_flag(i1 %arg0) {
entry:
  %l0 = alloca i1
  %l1 = alloca i1
  %l2 = alloca i1
  store i1 %arg0, ptr %l0
  %t15 = load i1, ptr %l0
  %t16 = xor i1 %t15, true
  store i1 %t16, ptr %l1
  %t17 = load i1, ptr %l1
  store i1 %t17, ptr %l2
  %t18 = load i1, ptr %l2
  ret i1 %t18
}
define internal %T.Str @snake_fn_wasm_greet(%T.Str %arg0) {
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
  %t19 = load %T.Str, ptr @.str.val.0
  %t20 = load %T.Str, ptr %l0
  %t21 = extractvalue %T.Str %t19, 0
  %t22 = extractvalue %T.Str %t19, 1
  %t23 = extractvalue %T.Str %t20, 0
  %t24 = extractvalue %T.Str %t20, 1
  %t25 = add i64 %t22, %t24
  %t26 = call ptr @snake_str_concat(ptr %t21, i64 %t22, ptr %t23, i64 %t24)
  %t27 = insertvalue %T.Str undef, ptr %t26, 0
  %t28 = insertvalue %T.Str %t27, i64 %t25, 1
  %t29 = insertvalue %T.Str %t28, i1 true, 2
  %t30 = load i1, ptr %d1
  br i1 %t30, label %drop4, label %drop_done5
drop4:
  store i1 false, ptr %d1
  %t31 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t31)
  br label %drop_done5
drop_done5:
  store %T.Str %t29, ptr %l1
  store i1 true, ptr %d1
  %t32 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t33 = load i1, ptr %d2
  br i1 %t33, label %drop6, label %drop_done7
drop6:
  store i1 false, ptr %d2
  %t34 = load %T.Str, ptr %l2
  call void @snake_drop_Str(%T.Str %t34)
  br label %drop_done7
drop_done7:
  store %T.Str %t32, ptr %l2
  store i1 true, ptr %d2
  %t35 = load i1, ptr %d1
  br i1 %t35, label %drop8, label %drop_done9
drop8:
  store i1 false, ptr %d1
  %t36 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t36)
  br label %drop_done9
drop_done9:
  %t37 = load i1, ptr %d0
  br i1 %t37, label %drop10, label %drop_done11
drop10:
  store i1 false, ptr %d0
  %t38 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t38)
  br label %drop_done11
drop_done11:
  %t39 = load %T.Str, ptr %l2
  ret %T.Str %t39
}
define internal %T.Str @snake_fn_wasm_lit() {
entry:
  %l0 = alloca %T.Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %t40 = load %T.Str, ptr @.str.val.1
  %t41 = load i1, ptr %d0
  br i1 %t41, label %drop12, label %drop_done13
drop12:
  store i1 false, ptr %d0
  %t42 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t42)
  br label %drop_done13
drop_done13:
  store %T.Str %t40, ptr %l0
  store i1 true, ptr %d0
  %t43 = load %T.Str, ptr %l0
  ret %T.Str %t43
}
define internal i1 @snake_fn_wasm_eq(%T.Str %arg0, %T.Str %arg1) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca i1
  %l3 = alloca i1
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  store %T.Str %arg1, ptr %l1
  store i1 true, ptr %d1
  %t44 = load %T.Str, ptr %l0
  %t45 = load %T.Str, ptr %l1
  %t46 = extractvalue %T.Str %t44, 0
  %t47 = extractvalue %T.Str %t44, 1
  %t48 = extractvalue %T.Str %t45, 0
  %t49 = extractvalue %T.Str %t45, 1
  %t50 = call i8 @snake_str_eq(ptr %t46, i64 %t47, ptr %t48, i64 %t49)
  %t51 = icmp ne i8 %t50, 0
  store i1 %t51, ptr %l2
  %t52 = load i1, ptr %l2
  store i1 %t52, ptr %l3
  %t53 = load i1, ptr %d1
  br i1 %t53, label %drop14, label %drop_done15
drop14:
  store i1 false, ptr %d1
  %t54 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t54)
  br label %drop_done15
drop_done15:
  %t55 = load i1, ptr %d0
  br i1 %t55, label %drop16, label %drop_done17
drop16:
  store i1 false, ptr %d0
  %t56 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t56)
  br label %drop_done17
drop_done17:
  %t57 = load i1, ptr %l3
  ret i1 %t57
}
define internal i64 @snake_fn_wasm_overflow(i64 %arg0) {
entry:
  %l0 = alloca i64
  %l1 = alloca i64
  %l2 = alloca i64
  store i64 %arg0, ptr %l0
  %t58 = load i64, ptr %l0
  %t59 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t58, i64 1)
  %t60 = extractvalue { i64, i1 } %t59, 0
  %t61 = extractvalue { i64, i1 } %t59, 1
  br i1 %t61, label %trap18, label %ok19
trap18:
  call void @snake_abort(ptr @.trap.2, i64 70)
  unreachable
ok19:
  store i64 %t60, ptr %l1
  %t62 = load i64, ptr %l1
  store i64 %t62, ptr %l2
  %t63 = load i64, ptr %l2
  ret i64 %t63
}
define internal i64 @snake_fn_wasm_sum(%T.L_Int %arg0) {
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
  %t64 = load %T.L_Int, ptr %l0
  %t65 = extractvalue %T.L_Int %t64, 0
  %t66 = extractvalue %T.L_Int %t64, 1
  store i64 0, ptr %fl0
  br label %forl_cond20
forl_cond20:
  %t67 = load i64, ptr %fl0
  %t68 = icmp slt i64 %t67, %t66
  br i1 %t68, label %forl_body21, label %forl_end23
forl_body21:
  %t69 = getelementptr i64, ptr %t65, i64 %t67
  %t70 = load i64, ptr %t69
  store i64 %t70, ptr %l2
  %t71 = load i64, ptr %l1
  %t72 = load i64, ptr %l2
  %t73 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t71, i64 %t72)
  %t74 = extractvalue { i64, i1 } %t73, 0
  %t75 = extractvalue { i64, i1 } %t73, 1
  br i1 %t75, label %trap24, label %ok25
trap24:
  call void @snake_abort(ptr @.trap.3, i64 70)
  unreachable
ok25:
  store i64 %t74, ptr %l3
  %t76 = load i64, ptr %l3
  store i64 %t76, ptr %l1
  br label %forl_step22
forl_step22:
  %t77 = load i64, ptr %fl0
  %t78 = add i64 %t77, 1
  store i64 %t78, ptr %fl0
  br label %forl_cond20
forl_end23:
  %t79 = load i64, ptr %l1
  store i64 %t79, ptr %l4
  %t80 = load i1, ptr %d0
  br i1 %t80, label %drop26, label %drop_done27
drop26:
  store i1 false, ptr %d0
  %t81 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t81)
  br label %drop_done27
drop_done27:
  %t82 = load i64, ptr %l4
  ret i64 %t82
}
define internal %T.L_Int @snake_fn_wasm_twice(%T.L_Int %arg0) {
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
  %t83 = load %T.L_Int, ptr %l0
  %t84 = extractvalue %T.L_Int %t83, 0
  %t85 = extractvalue %T.L_Int %t83, 1
  %t86 = icmp ult i64 0, %t85
  br i1 %t86, label %bounds_ok29, label %bounds_trap28
bounds_trap28:
  call void @snake_abort(ptr @.trap.4, i64 71)
  unreachable
bounds_ok29:
  %t87 = getelementptr i64, ptr %t84, i64 0
  %t88 = load i64, ptr %t87
  store i64 %t88, ptr %l1
  %t89 = load i64, ptr %l1
  %t90 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t89, i64 2)
  %t91 = extractvalue { i64, i1 } %t90, 0
  %t92 = extractvalue { i64, i1 } %t90, 1
  br i1 %t92, label %trap30, label %ok31
trap30:
  call void @snake_abort(ptr @.trap.5, i64 70)
  unreachable
ok31:
  store i64 %t91, ptr %l2
  %t93 = load %T.L_Int, ptr %l0
  %t94 = extractvalue %T.L_Int %t93, 0
  %t95 = extractvalue %T.L_Int %t93, 1
  %t96 = icmp ult i64 1, %t95
  br i1 %t96, label %bounds_ok33, label %bounds_trap32
bounds_trap32:
  call void @snake_abort(ptr @.trap.6, i64 71)
  unreachable
bounds_ok33:
  %t97 = getelementptr i64, ptr %t94, i64 1
  %t98 = load i64, ptr %t97
  store i64 %t98, ptr %l3
  %t99 = load i64, ptr %l3
  %t100 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t99, i64 2)
  %t101 = extractvalue { i64, i1 } %t100, 0
  %t102 = extractvalue { i64, i1 } %t100, 1
  br i1 %t102, label %trap34, label %ok35
trap34:
  call void @snake_abort(ptr @.trap.7, i64 70)
  unreachable
ok35:
  store i64 %t101, ptr %l4
  %t103 = getelementptr i64, ptr null, i64 2
  %t104 = ptrtoint ptr %t103 to i64
  %t105 = call ptr @snake_alloc(i64 %t104)
  %t106 = load i64, ptr %l2
  %t107 = getelementptr i64, ptr %t105, i64 0
  store i64 %t106, ptr %t107
  %t108 = load i64, ptr %l4
  %t109 = getelementptr i64, ptr %t105, i64 1
  store i64 %t108, ptr %t109
  %t110 = insertvalue %T.L_Int undef, ptr %t105, 0
  %t111 = insertvalue %T.L_Int %t110, i64 2, 1
  %t112 = load i1, ptr %d5
  br i1 %t112, label %drop36, label %drop_done37
drop36:
  store i1 false, ptr %d5
  %t113 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t113)
  br label %drop_done37
drop_done37:
  store %T.L_Int %t111, ptr %l5
  store i1 true, ptr %d5
  %t114 = load %T.L_Int, ptr %l5
  store i1 false, ptr %d5
  %t115 = load i1, ptr %d6
  br i1 %t115, label %drop38, label %drop_done39
drop38:
  store i1 false, ptr %d6
  %t116 = load %T.L_Int, ptr %l6
  call void @snake_drop_L_Int(%T.L_Int %t116)
  br label %drop_done39
drop_done39:
  store %T.L_Int %t114, ptr %l6
  store i1 true, ptr %d6
  %t117 = load i1, ptr %d5
  br i1 %t117, label %drop40, label %drop_done41
drop40:
  store i1 false, ptr %d5
  %t118 = load %T.L_Int, ptr %l5
  call void @snake_drop_L_Int(%T.L_Int %t118)
  br label %drop_done41
drop_done41:
  %t119 = load i1, ptr %d0
  br i1 %t119, label %drop42, label %drop_done43
drop42:
  store i1 false, ptr %d0
  %t120 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t120)
  br label %drop_done43
drop_done43:
  %t121 = load %T.L_Int, ptr %l6
  ret %T.L_Int %t121
}
define internal i64 @snake_fn_wasm_count_true(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i64
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i64
  %l5 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  %t122 = load %T.L_Bool, ptr %l0
  %t123 = extractvalue %T.L_Bool %t122, 0
  %t124 = extractvalue %T.L_Bool %t122, 1
  store i64 0, ptr %fl0
  br label %forl_cond44
forl_cond44:
  %t125 = load i64, ptr %fl0
  %t126 = icmp slt i64 %t125, %t124
  br i1 %t126, label %forl_body45, label %forl_end47
forl_body45:
  %t127 = getelementptr i1, ptr %t123, i64 %t125
  %t128 = load i1, ptr %t127
  store i1 %t128, ptr %l2
  %t129 = load i1, ptr %l2
  store i1 %t129, ptr %l3
  %t130 = load i1, ptr %l3
  br i1 %t130, label %if_then48, label %if_else49
if_then48:
  %t131 = load i64, ptr %l1
  %t132 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t131, i64 1)
  %t133 = extractvalue { i64, i1 } %t132, 0
  %t134 = extractvalue { i64, i1 } %t132, 1
  br i1 %t134, label %trap51, label %ok52
trap51:
  call void @snake_abort(ptr @.trap.8, i64 70)
  unreachable
ok52:
  store i64 %t133, ptr %l4
  %t135 = load i64, ptr %l4
  store i64 %t135, ptr %l1
  br label %if_end50
if_else49:
  br label %if_end50
if_end50:
  br label %forl_step46
forl_step46:
  %t136 = load i64, ptr %fl0
  %t137 = add i64 %t136, 1
  store i64 %t137, ptr %fl0
  br label %forl_cond44
forl_end47:
  %t138 = load i64, ptr %l1
  store i64 %t138, ptr %l5
  %t139 = load i1, ptr %d0
  br i1 %t139, label %drop53, label %drop_done54
drop53:
  store i1 false, ptr %d0
  %t140 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t140)
  br label %drop_done54
drop_done54:
  %t141 = load i64, ptr %l5
  ret i64 %t141
}
define internal %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %arg0) {
entry:
  %l0 = alloca %T.L_Bool
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca i1
  %l4 = alloca i1
  %l5 = alloca %T.L_Bool
  %l6 = alloca %T.L_Bool
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d5 = alloca i1
  store i1 false, ptr %d5
  %d6 = alloca i1
  store i1 false, ptr %d6
  store %T.L_Bool %arg0, ptr %l0
  store i1 true, ptr %d0
  %t142 = load %T.L_Bool, ptr %l0
  %t143 = extractvalue %T.L_Bool %t142, 0
  %t144 = extractvalue %T.L_Bool %t142, 1
  %t145 = icmp ult i64 0, %t144
  br i1 %t145, label %bounds_ok56, label %bounds_trap55
bounds_trap55:
  call void @snake_abort(ptr @.trap.9, i64 71)
  unreachable
bounds_ok56:
  %t146 = getelementptr i1, ptr %t143, i64 0
  %t147 = load i1, ptr %t146
  store i1 %t147, ptr %l1
  %t148 = load i1, ptr %l1
  %t149 = xor i1 %t148, true
  store i1 %t149, ptr %l2
  %t150 = load %T.L_Bool, ptr %l0
  %t151 = extractvalue %T.L_Bool %t150, 0
  %t152 = extractvalue %T.L_Bool %t150, 1
  %t153 = icmp ult i64 1, %t152
  br i1 %t153, label %bounds_ok58, label %bounds_trap57
bounds_trap57:
  call void @snake_abort(ptr @.trap.10, i64 71)
  unreachable
bounds_ok58:
  %t154 = getelementptr i1, ptr %t151, i64 1
  %t155 = load i1, ptr %t154
  store i1 %t155, ptr %l3
  %t156 = load i1, ptr %l3
  %t157 = xor i1 %t156, true
  store i1 %t157, ptr %l4
  %t158 = getelementptr i1, ptr null, i64 2
  %t159 = ptrtoint ptr %t158 to i64
  %t160 = call ptr @snake_alloc(i64 %t159)
  %t161 = load i1, ptr %l2
  %t162 = getelementptr i1, ptr %t160, i64 0
  store i1 %t161, ptr %t162
  %t163 = load i1, ptr %l4
  %t164 = getelementptr i1, ptr %t160, i64 1
  store i1 %t163, ptr %t164
  %t165 = insertvalue %T.L_Bool undef, ptr %t160, 0
  %t166 = insertvalue %T.L_Bool %t165, i64 2, 1
  %t167 = load i1, ptr %d5
  br i1 %t167, label %drop59, label %drop_done60
drop59:
  store i1 false, ptr %d5
  %t168 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t168)
  br label %drop_done60
drop_done60:
  store %T.L_Bool %t166, ptr %l5
  store i1 true, ptr %d5
  %t169 = load %T.L_Bool, ptr %l5
  store i1 false, ptr %d5
  %t170 = load i1, ptr %d6
  br i1 %t170, label %drop61, label %drop_done62
drop61:
  store i1 false, ptr %d6
  %t171 = load %T.L_Bool, ptr %l6
  call void @snake_drop_L_Bool(%T.L_Bool %t171)
  br label %drop_done62
drop_done62:
  store %T.L_Bool %t169, ptr %l6
  store i1 true, ptr %d6
  %t172 = load i1, ptr %d5
  br i1 %t172, label %drop63, label %drop_done64
drop63:
  store i1 false, ptr %d5
  %t173 = load %T.L_Bool, ptr %l5
  call void @snake_drop_L_Bool(%T.L_Bool %t173)
  br label %drop_done64
drop_done64:
  %t174 = load i1, ptr %d0
  br i1 %t174, label %drop65, label %drop_done66
drop65:
  store i1 false, ptr %d0
  %t175 = load %T.L_Bool, ptr %l0
  call void @snake_drop_L_Bool(%T.L_Bool %t175)
  br label %drop_done66
drop_done66:
  %t176 = load %T.L_Bool, ptr %l6
  ret %T.L_Bool %t176
}
define internal %T.Str @snake_fn_wasm_join_strs(%T.L_Str %arg0) {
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
  %t177 = load %T.Str, ptr @.str.val.2
  %t178 = load i1, ptr %d1
  br i1 %t178, label %drop67, label %drop_done68
drop67:
  store i1 false, ptr %d1
  %t179 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t179)
  br label %drop_done68
drop_done68:
  store %T.Str %t177, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l3
  %t180 = load %T.L_Str, ptr %l0
  %t181 = extractvalue %T.L_Str %t180, 1
  store i64 %t181, ptr %l4
  %t182 = load i64, ptr %l4
  store i64 %t182, ptr %l5
  %t183 = load i64, ptr %l3
  %t184 = load i64, ptr %l5
  store i64 %t183, ptr %l2
  store i64 %t183, ptr %fl0
  br label %for_cond69
for_cond69:
  %t185 = load i64, ptr %fl0
  %t186 = icmp slt i64 %t185, %t184
  br i1 %t186, label %for_body70, label %for_end72
for_body70:
  store i64 %t185, ptr %l2
  %t187 = load i64, ptr %l2
  %t188 = icmp sgt i64 %t187, 0
  store i1 %t188, ptr %l6
  %t189 = load i1, ptr %l6
  store i1 %t189, ptr %l7
  %t190 = load i1, ptr %l7
  br i1 %t190, label %if_then73, label %if_else74
if_then73:
  %t191 = load %T.Str, ptr @.str.val.3
  %t192 = load %T.Str, ptr %l1
  %t193 = extractvalue %T.Str %t192, 0
  %t194 = extractvalue %T.Str %t192, 1
  %t195 = extractvalue %T.Str %t191, 0
  %t196 = extractvalue %T.Str %t191, 1
  %t197 = add i64 %t194, %t196
  %t198 = call ptr @snake_str_concat(ptr %t193, i64 %t194, ptr %t195, i64 %t196)
  %t199 = insertvalue %T.Str undef, ptr %t198, 0
  %t200 = insertvalue %T.Str %t199, i64 %t197, 1
  %t201 = insertvalue %T.Str %t200, i1 true, 2
  call void @snake_drop_Str(%T.Str %t192)
  store %T.Str %t201, ptr %l1
  br label %if_end75
if_else74:
  br label %if_end75
if_end75:
  %t202 = load %T.L_Str, ptr %l0
  %t203 = extractvalue %T.L_Str %t202, 0
  %t204 = extractvalue %T.L_Str %t202, 1
  %t205 = load i64, ptr %l2
  %t206 = icmp ult i64 %t205, %t204
  br i1 %t206, label %bounds_ok77, label %bounds_trap76
bounds_trap76:
  call void @snake_abort(ptr @.trap.11, i64 71)
  unreachable
bounds_ok77:
  %t207 = getelementptr %T.Str, ptr %t203, i64 %t205
  %t208 = load %T.Str, ptr %t207
  %t209 = call %T.Str @snake_clone_Str(%T.Str %t208)
  %t210 = load i1, ptr %d8
  br i1 %t210, label %drop78, label %drop_done79
drop78:
  store i1 false, ptr %d8
  %t211 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t211)
  br label %drop_done79
drop_done79:
  store %T.Str %t209, ptr %l8
  store i1 true, ptr %d8
  %t212 = load %T.Str, ptr %l8
  %t213 = load %T.Str, ptr %l1
  %t214 = extractvalue %T.Str %t213, 0
  %t215 = extractvalue %T.Str %t213, 1
  %t216 = extractvalue %T.Str %t212, 0
  %t217 = extractvalue %T.Str %t212, 1
  %t218 = add i64 %t215, %t217
  %t219 = call ptr @snake_str_concat(ptr %t214, i64 %t215, ptr %t216, i64 %t217)
  %t220 = insertvalue %T.Str undef, ptr %t219, 0
  %t221 = insertvalue %T.Str %t220, i64 %t218, 1
  %t222 = insertvalue %T.Str %t221, i1 true, 2
  call void @snake_drop_Str(%T.Str %t213)
  store %T.Str %t222, ptr %l1
  %t223 = load i1, ptr %d8
  br i1 %t223, label %drop80, label %drop_done81
drop80:
  store i1 false, ptr %d8
  %t224 = load %T.Str, ptr %l8
  call void @snake_drop_Str(%T.Str %t224)
  br label %drop_done81
drop_done81:
  br label %for_step71
for_step71:
  %t225 = load i64, ptr %fl0
  %t226 = add i64 %t225, 1
  store i64 %t226, ptr %fl0
  br label %for_cond69
for_end72:
  %t227 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t228 = load i1, ptr %d9
  br i1 %t228, label %drop82, label %drop_done83
drop82:
  store i1 false, ptr %d9
  %t229 = load %T.Str, ptr %l9
  call void @snake_drop_Str(%T.Str %t229)
  br label %drop_done83
drop_done83:
  store %T.Str %t227, ptr %l9
  store i1 true, ptr %d9
  %t230 = load i1, ptr %d1
  br i1 %t230, label %drop84, label %drop_done85
drop84:
  store i1 false, ptr %d1
  %t231 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t231)
  br label %drop_done85
drop_done85:
  %t232 = load i1, ptr %d0
  br i1 %t232, label %drop86, label %drop_done87
drop86:
  store i1 false, ptr %d0
  %t233 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t233)
  br label %drop_done87
drop_done87:
  %t234 = load %T.Str, ptr %l9
  ret %T.Str %t234
}
define internal %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %arg0) {
entry:
  %l0 = alloca %T.L_Str
  %l1 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  store %T.L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t235 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t236 = load i1, ptr %d1
  br i1 %t236, label %drop88, label %drop_done89
drop88:
  store i1 false, ptr %d1
  %t237 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t237)
  br label %drop_done89
drop_done89:
  store %T.L_Str %t235, ptr %l1
  store i1 true, ptr %d1
  %t238 = load i1, ptr %d0
  br i1 %t238, label %drop90, label %drop_done91
drop90:
  store i1 false, ptr %d0
  %t239 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t239)
  br label %drop_done91
drop_done91:
  %t240 = load %T.L_Str, ptr %l1
  ret %T.L_Str %t240
}
define internal %T.L_Str @snake_fn_wasm_make_strs(%T.Str %arg0) {
entry:
  %l0 = alloca %T.Str
  %l1 = alloca %T.Str
  %l2 = alloca %T.L_Str
  %l3 = alloca %T.L_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %d3 = alloca i1
  store i1 false, ptr %d3
  store %T.Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t241 = load %T.Str, ptr %l0
  %t242 = load %T.Str, ptr @.str.val.4
  %t243 = extractvalue %T.Str %t241, 0
  %t244 = extractvalue %T.Str %t241, 1
  %t245 = extractvalue %T.Str %t242, 0
  %t246 = extractvalue %T.Str %t242, 1
  %t247 = add i64 %t244, %t246
  %t248 = call ptr @snake_str_concat(ptr %t243, i64 %t244, ptr %t245, i64 %t246)
  %t249 = insertvalue %T.Str undef, ptr %t248, 0
  %t250 = insertvalue %T.Str %t249, i64 %t247, 1
  %t251 = insertvalue %T.Str %t250, i1 true, 2
  %t252 = load i1, ptr %d1
  br i1 %t252, label %drop92, label %drop_done93
drop92:
  store i1 false, ptr %d1
  %t253 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t253)
  br label %drop_done93
drop_done93:
  store %T.Str %t251, ptr %l1
  store i1 true, ptr %d1
  %t254 = getelementptr %T.Str, ptr null, i64 2
  %t255 = ptrtoint ptr %t254 to i64
  %t256 = call ptr @snake_alloc(i64 %t255)
  %t257 = load %T.Str, ptr @.str.val.5
  %t258 = getelementptr %T.Str, ptr %t256, i64 0
  store %T.Str %t257, ptr %t258
  %t259 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t260 = getelementptr %T.Str, ptr %t256, i64 1
  store %T.Str %t259, ptr %t260
  %t261 = insertvalue %T.L_Str undef, ptr %t256, 0
  %t262 = insertvalue %T.L_Str %t261, i64 2, 1
  %t263 = load i1, ptr %d2
  br i1 %t263, label %drop94, label %drop_done95
drop94:
  store i1 false, ptr %d2
  %t264 = load %T.L_Str, ptr %l2
  call void @snake_drop_L_Str(%T.L_Str %t264)
  br label %drop_done95
drop_done95:
  store %T.L_Str %t262, ptr %l2
  store i1 true, ptr %d2
  %t265 = load %T.L_Str, ptr %l2
  store i1 false, ptr %d2
  %t266 = load i1, ptr %d3
  br i1 %t266, label %drop96, label %drop_done97
drop96:
  store i1 false, ptr %d3
  %t267 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t267)
  br label %drop_done97
drop_done97:
  store %T.L_Str %t265, ptr %l3
  store i1 true, ptr %d3
  %t268 = load i1, ptr %d2
  br i1 %t268, label %drop98, label %drop_done99
drop98:
  store i1 false, ptr %d2
  %t269 = load %T.L_Str, ptr %l2
  call void @snake_drop_L_Str(%T.L_Str %t269)
  br label %drop_done99
drop_done99:
  %t270 = load i1, ptr %d1
  br i1 %t270, label %drop100, label %drop_done101
drop100:
  store i1 false, ptr %d1
  %t271 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t271)
  br label %drop_done101
drop_done101:
  %t272 = load i1, ptr %d0
  br i1 %t272, label %drop102, label %drop_done103
drop102:
  store i1 false, ptr %d0
  %t273 = load %T.Str, ptr %l0
  call void @snake_drop_Str(%T.Str %t273)
  br label %drop_done103
drop_done103:
  %t274 = load %T.L_Str, ptr %l3
  ret %T.L_Str %t274
}
define internal i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %arg0) {
entry:
  %l0 = alloca %T.L_L_Int
  %l1 = alloca i64
  %l2 = alloca i64
  %l3 = alloca %T.L_Int
  %l4 = alloca i64
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca %T.L_Int
  %l9 = alloca i64
  %l10 = alloca i64
  %l11 = alloca i64
  %l12 = alloca i64
  %l13 = alloca i64
  %l14 = alloca i64
  %fl1 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d3 = alloca i1
  store i1 false, ptr %d3
  %d8 = alloca i1
  store i1 false, ptr %d8
  store %T.L_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  store i64 0, ptr %l1
  store i64 0, ptr %l5
  %t275 = load %T.L_L_Int, ptr %l0
  %t276 = extractvalue %T.L_L_Int %t275, 1
  store i64 %t276, ptr %l6
  %t277 = load i64, ptr %l6
  store i64 %t277, ptr %l7
  %t278 = load i64, ptr %l5
  %t279 = load i64, ptr %l7
  store i64 %t278, ptr %l2
  store i64 %t278, ptr %fl1
  br label %for_cond104
for_cond104:
  %t280 = load i64, ptr %fl1
  %t281 = icmp slt i64 %t280, %t279
  br i1 %t281, label %for_body105, label %for_end107
for_body105:
  store i64 %t280, ptr %l2
  %t282 = load %T.L_L_Int, ptr %l0
  %t283 = extractvalue %T.L_L_Int %t282, 0
  %t284 = extractvalue %T.L_L_Int %t282, 1
  %t285 = load i64, ptr %l2
  %t286 = icmp ult i64 %t285, %t284
  br i1 %t286, label %bounds_ok109, label %bounds_trap108
bounds_trap108:
  call void @snake_abort(ptr @.trap.12, i64 71)
  unreachable
bounds_ok109:
  %t287 = getelementptr %T.L_Int, ptr %t283, i64 %t285
  %t288 = load %T.L_Int, ptr %t287
  %t289 = call %T.L_Int @snake_clone_L_Int(%T.L_Int %t288)
  %t290 = load i1, ptr %d8
  br i1 %t290, label %drop110, label %drop_done111
drop110:
  store i1 false, ptr %d8
  %t291 = load %T.L_Int, ptr %l8
  call void @snake_drop_L_Int(%T.L_Int %t291)
  br label %drop_done111
drop_done111:
  store %T.L_Int %t289, ptr %l8
  store i1 true, ptr %d8
  %t292 = load %T.L_Int, ptr %l8
  store i1 false, ptr %d8
  %t293 = load i1, ptr %d3
  br i1 %t293, label %drop112, label %drop_done113
drop112:
  store i1 false, ptr %d3
  %t294 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t294)
  br label %drop_done113
drop_done113:
  store %T.L_Int %t292, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t295 = load %T.L_Int, ptr %l3
  %t296 = extractvalue %T.L_Int %t295, 1
  store i64 %t296, ptr %l10
  %t297 = load i64, ptr %l10
  store i64 %t297, ptr %l11
  %t298 = load i64, ptr %l9
  %t299 = load i64, ptr %l11
  store i64 %t298, ptr %l4
  store i64 %t298, ptr %fl0
  br label %for_cond114
for_cond114:
  %t300 = load i64, ptr %fl0
  %t301 = icmp slt i64 %t300, %t299
  br i1 %t301, label %for_body115, label %for_end117
for_body115:
  store i64 %t300, ptr %l4
  %t302 = load %T.L_Int, ptr %l3
  %t303 = extractvalue %T.L_Int %t302, 0
  %t304 = extractvalue %T.L_Int %t302, 1
  %t305 = load i64, ptr %l4
  %t306 = icmp ult i64 %t305, %t304
  br i1 %t306, label %bounds_ok119, label %bounds_trap118
bounds_trap118:
  call void @snake_abort(ptr @.trap.13, i64 71)
  unreachable
bounds_ok119:
  %t307 = getelementptr i64, ptr %t303, i64 %t305
  %t308 = load i64, ptr %t307
  store i64 %t308, ptr %l12
  %t309 = load i64, ptr %l1
  %t310 = load i64, ptr %l12
  %t311 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t309, i64 %t310)
  %t312 = extractvalue { i64, i1 } %t311, 0
  %t313 = extractvalue { i64, i1 } %t311, 1
  br i1 %t313, label %trap120, label %ok121
trap120:
  call void @snake_abort(ptr @.trap.14, i64 70)
  unreachable
ok121:
  store i64 %t312, ptr %l13
  %t314 = load i64, ptr %l13
  store i64 %t314, ptr %l1
  br label %for_step116
for_step116:
  %t315 = load i64, ptr %fl0
  %t316 = add i64 %t315, 1
  store i64 %t316, ptr %fl0
  br label %for_cond114
for_end117:
  %t317 = load i1, ptr %d8
  br i1 %t317, label %drop122, label %drop_done123
drop122:
  store i1 false, ptr %d8
  %t318 = load %T.L_Int, ptr %l8
  call void @snake_drop_L_Int(%T.L_Int %t318)
  br label %drop_done123
drop_done123:
  %t319 = load i1, ptr %d3
  br i1 %t319, label %drop124, label %drop_done125
drop124:
  store i1 false, ptr %d3
  %t320 = load %T.L_Int, ptr %l3
  call void @snake_drop_L_Int(%T.L_Int %t320)
  br label %drop_done125
drop_done125:
  br label %for_step106
for_step106:
  %t321 = load i64, ptr %fl1
  %t322 = add i64 %t321, 1
  store i64 %t322, ptr %fl1
  br label %for_cond104
for_end107:
  %t323 = load i64, ptr %l1
  store i64 %t323, ptr %l14
  %t324 = load i1, ptr %d0
  br i1 %t324, label %drop126, label %drop_done127
drop126:
  store i1 false, ptr %d0
  %t325 = load %T.L_L_Int, ptr %l0
  call void @snake_drop_L_L_Int(%T.L_L_Int %t325)
  br label %drop_done127
drop_done127:
  %t326 = load i64, ptr %l14
  ret i64 %t326
}
define internal %T.L_L_Int @snake_fn_wasm_nested_make() {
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
  %t327 = getelementptr i64, ptr null, i64 2
  %t328 = ptrtoint ptr %t327 to i64
  %t329 = call ptr @snake_alloc(i64 %t328)
  %t330 = getelementptr i64, ptr %t329, i64 0
  store i64 1, ptr %t330
  %t331 = getelementptr i64, ptr %t329, i64 1
  store i64 2, ptr %t331
  %t332 = insertvalue %T.L_Int undef, ptr %t329, 0
  %t333 = insertvalue %T.L_Int %t332, i64 2, 1
  %t334 = load i1, ptr %d0
  br i1 %t334, label %drop128, label %drop_done129
drop128:
  store i1 false, ptr %d0
  %t335 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t335)
  br label %drop_done129
drop_done129:
  store %T.L_Int %t333, ptr %l0
  store i1 true, ptr %d0
  %t336 = getelementptr i64, ptr null, i64 2
  %t337 = ptrtoint ptr %t336 to i64
  %t338 = call ptr @snake_alloc(i64 %t337)
  %t339 = getelementptr i64, ptr %t338, i64 0
  store i64 3, ptr %t339
  %t340 = getelementptr i64, ptr %t338, i64 1
  store i64 4, ptr %t340
  %t341 = insertvalue %T.L_Int undef, ptr %t338, 0
  %t342 = insertvalue %T.L_Int %t341, i64 2, 1
  %t343 = load i1, ptr %d1
  br i1 %t343, label %drop130, label %drop_done131
drop130:
  store i1 false, ptr %d1
  %t344 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t344)
  br label %drop_done131
drop_done131:
  store %T.L_Int %t342, ptr %l1
  store i1 true, ptr %d1
  %t345 = getelementptr %T.L_Int, ptr null, i64 2
  %t346 = ptrtoint ptr %t345 to i64
  %t347 = call ptr @snake_alloc(i64 %t346)
  %t348 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t349 = getelementptr %T.L_Int, ptr %t347, i64 0
  store %T.L_Int %t348, ptr %t349
  %t350 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t351 = getelementptr %T.L_Int, ptr %t347, i64 1
  store %T.L_Int %t350, ptr %t351
  %t352 = insertvalue %T.L_L_Int undef, ptr %t347, 0
  %t353 = insertvalue %T.L_L_Int %t352, i64 2, 1
  %t354 = load i1, ptr %d2
  br i1 %t354, label %drop132, label %drop_done133
drop132:
  store i1 false, ptr %d2
  %t355 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t355)
  br label %drop_done133
drop_done133:
  store %T.L_L_Int %t353, ptr %l2
  store i1 true, ptr %d2
  %t356 = load %T.L_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t357 = load i1, ptr %d3
  br i1 %t357, label %drop134, label %drop_done135
drop134:
  store i1 false, ptr %d3
  %t358 = load %T.L_L_Int, ptr %l3
  call void @snake_drop_L_L_Int(%T.L_L_Int %t358)
  br label %drop_done135
drop_done135:
  store %T.L_L_Int %t356, ptr %l3
  store i1 true, ptr %d3
  %t359 = load i1, ptr %d2
  br i1 %t359, label %drop136, label %drop_done137
drop136:
  store i1 false, ptr %d2
  %t360 = load %T.L_L_Int, ptr %l2
  call void @snake_drop_L_L_Int(%T.L_L_Int %t360)
  br label %drop_done137
drop_done137:
  %t361 = load i1, ptr %d1
  br i1 %t361, label %drop138, label %drop_done139
drop138:
  store i1 false, ptr %d1
  %t362 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t362)
  br label %drop_done139
drop_done139:
  %t363 = load i1, ptr %d0
  br i1 %t363, label %drop140, label %drop_done141
drop140:
  store i1 false, ptr %d0
  %t364 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t364)
  br label %drop_done141
drop_done141:
  %t365 = load %T.L_L_Int, ptr %l3
  ret %T.L_L_Int %t365
}
define internal %T.L_L_Str @snake_fn_wasm_nested_str_make() {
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
  %t366 = getelementptr %T.Str, ptr null, i64 2
  %t367 = ptrtoint ptr %t366 to i64
  %t368 = call ptr @snake_alloc(i64 %t367)
  %t369 = load %T.Str, ptr @.str.val.6
  %t370 = getelementptr %T.Str, ptr %t368, i64 0
  store %T.Str %t369, ptr %t370
  %t371 = load %T.Str, ptr @.str.val.7
  %t372 = getelementptr %T.Str, ptr %t368, i64 1
  store %T.Str %t371, ptr %t372
  %t373 = insertvalue %T.L_Str undef, ptr %t368, 0
  %t374 = insertvalue %T.L_Str %t373, i64 2, 1
  %t375 = load i1, ptr %d0
  br i1 %t375, label %drop142, label %drop_done143
drop142:
  store i1 false, ptr %d0
  %t376 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t376)
  br label %drop_done143
drop_done143:
  store %T.L_Str %t374, ptr %l0
  store i1 true, ptr %d0
  %t377 = getelementptr %T.Str, ptr null, i64 1
  %t378 = ptrtoint ptr %t377 to i64
  %t379 = call ptr @snake_alloc(i64 %t378)
  %t380 = load %T.Str, ptr @.str.val.8
  %t381 = getelementptr %T.Str, ptr %t379, i64 0
  store %T.Str %t380, ptr %t381
  %t382 = insertvalue %T.L_Str undef, ptr %t379, 0
  %t383 = insertvalue %T.L_Str %t382, i64 1, 1
  %t384 = load i1, ptr %d1
  br i1 %t384, label %drop144, label %drop_done145
drop144:
  store i1 false, ptr %d1
  %t385 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t385)
  br label %drop_done145
drop_done145:
  store %T.L_Str %t383, ptr %l1
  store i1 true, ptr %d1
  %t386 = getelementptr %T.L_Str, ptr null, i64 2
  %t387 = ptrtoint ptr %t386 to i64
  %t388 = call ptr @snake_alloc(i64 %t387)
  %t389 = load %T.L_Str, ptr %l0
  store i1 false, ptr %d0
  %t390 = getelementptr %T.L_Str, ptr %t388, i64 0
  store %T.L_Str %t389, ptr %t390
  %t391 = load %T.L_Str, ptr %l1
  store i1 false, ptr %d1
  %t392 = getelementptr %T.L_Str, ptr %t388, i64 1
  store %T.L_Str %t391, ptr %t392
  %t393 = insertvalue %T.L_L_Str undef, ptr %t388, 0
  %t394 = insertvalue %T.L_L_Str %t393, i64 2, 1
  %t395 = load i1, ptr %d2
  br i1 %t395, label %drop146, label %drop_done147
drop146:
  store i1 false, ptr %d2
  %t396 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t396)
  br label %drop_done147
drop_done147:
  store %T.L_L_Str %t394, ptr %l2
  store i1 true, ptr %d2
  %t397 = load %T.L_L_Str, ptr %l2
  store i1 false, ptr %d2
  %t398 = load i1, ptr %d3
  br i1 %t398, label %drop148, label %drop_done149
drop148:
  store i1 false, ptr %d3
  %t399 = load %T.L_L_Str, ptr %l3
  call void @snake_drop_L_L_Str(%T.L_L_Str %t399)
  br label %drop_done149
drop_done149:
  store %T.L_L_Str %t397, ptr %l3
  store i1 true, ptr %d3
  %t400 = load i1, ptr %d2
  br i1 %t400, label %drop150, label %drop_done151
drop150:
  store i1 false, ptr %d2
  %t401 = load %T.L_L_Str, ptr %l2
  call void @snake_drop_L_L_Str(%T.L_L_Str %t401)
  br label %drop_done151
drop_done151:
  %t402 = load i1, ptr %d1
  br i1 %t402, label %drop152, label %drop_done153
drop152:
  store i1 false, ptr %d1
  %t403 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t403)
  br label %drop_done153
drop_done153:
  %t404 = load i1, ptr %d0
  br i1 %t404, label %drop154, label %drop_done155
drop154:
  store i1 false, ptr %d0
  %t405 = load %T.L_Str, ptr %l0
  call void @snake_drop_L_Str(%T.L_Str %t405)
  br label %drop_done155
drop_done155:
  %t406 = load %T.L_L_Str, ptr %l3
  ret %T.L_L_Str %t406
}
define internal %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %arg0) {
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
  %t407 = load %T.Str, ptr @.str.val.2
  %t408 = load i1, ptr %d1
  br i1 %t408, label %drop156, label %drop_done157
drop156:
  store i1 false, ptr %d1
  %t409 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t409)
  br label %drop_done157
drop_done157:
  store %T.Str %t407, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l5
  %t410 = load %T.L_L_Str, ptr %l0
  %t411 = extractvalue %T.L_L_Str %t410, 1
  store i64 %t411, ptr %l6
  %t412 = load i64, ptr %l6
  store i64 %t412, ptr %l7
  %t413 = load i64, ptr %l5
  %t414 = load i64, ptr %l7
  store i64 %t413, ptr %l2
  store i64 %t413, ptr %fl1
  br label %for_cond158
for_cond158:
  %t415 = load i64, ptr %fl1
  %t416 = icmp slt i64 %t415, %t414
  br i1 %t416, label %for_body159, label %for_end161
for_body159:
  store i64 %t415, ptr %l2
  %t417 = load %T.L_L_Str, ptr %l0
  %t418 = extractvalue %T.L_L_Str %t417, 0
  %t419 = extractvalue %T.L_L_Str %t417, 1
  %t420 = load i64, ptr %l2
  %t421 = icmp ult i64 %t420, %t419
  br i1 %t421, label %bounds_ok163, label %bounds_trap162
bounds_trap162:
  call void @snake_abort(ptr @.trap.15, i64 71)
  unreachable
bounds_ok163:
  %t422 = getelementptr %T.L_Str, ptr %t418, i64 %t420
  %t423 = load %T.L_Str, ptr %t422
  %t424 = call %T.L_Str @snake_clone_L_Str(%T.L_Str %t423)
  %t425 = load i1, ptr %d8
  br i1 %t425, label %drop164, label %drop_done165
drop164:
  store i1 false, ptr %d8
  %t426 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t426)
  br label %drop_done165
drop_done165:
  store %T.L_Str %t424, ptr %l8
  store i1 true, ptr %d8
  %t427 = load %T.L_Str, ptr %l8
  store i1 false, ptr %d8
  %t428 = load i1, ptr %d3
  br i1 %t428, label %drop166, label %drop_done167
drop166:
  store i1 false, ptr %d3
  %t429 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t429)
  br label %drop_done167
drop_done167:
  store %T.L_Str %t427, ptr %l3
  store i1 true, ptr %d3
  store i64 0, ptr %l9
  %t430 = load %T.L_Str, ptr %l3
  %t431 = extractvalue %T.L_Str %t430, 1
  store i64 %t431, ptr %l10
  %t432 = load i64, ptr %l10
  store i64 %t432, ptr %l11
  %t433 = load i64, ptr %l9
  %t434 = load i64, ptr %l11
  store i64 %t433, ptr %l4
  store i64 %t433, ptr %fl0
  br label %for_cond168
for_cond168:
  %t435 = load i64, ptr %fl0
  %t436 = icmp slt i64 %t435, %t434
  br i1 %t436, label %for_body169, label %for_end171
for_body169:
  store i64 %t435, ptr %l4
  %t437 = load %T.L_Str, ptr %l3
  %t438 = extractvalue %T.L_Str %t437, 0
  %t439 = extractvalue %T.L_Str %t437, 1
  %t440 = load i64, ptr %l4
  %t441 = icmp ult i64 %t440, %t439
  br i1 %t441, label %bounds_ok173, label %bounds_trap172
bounds_trap172:
  call void @snake_abort(ptr @.trap.16, i64 71)
  unreachable
bounds_ok173:
  %t442 = getelementptr %T.Str, ptr %t438, i64 %t440
  %t443 = load %T.Str, ptr %t442
  %t444 = call %T.Str @snake_clone_Str(%T.Str %t443)
  %t445 = load i1, ptr %d12
  br i1 %t445, label %drop174, label %drop_done175
drop174:
  store i1 false, ptr %d12
  %t446 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t446)
  br label %drop_done175
drop_done175:
  store %T.Str %t444, ptr %l12
  store i1 true, ptr %d12
  %t447 = load %T.Str, ptr %l12
  %t448 = load %T.Str, ptr %l1
  %t449 = extractvalue %T.Str %t448, 0
  %t450 = extractvalue %T.Str %t448, 1
  %t451 = extractvalue %T.Str %t447, 0
  %t452 = extractvalue %T.Str %t447, 1
  %t453 = add i64 %t450, %t452
  %t454 = call ptr @snake_str_concat(ptr %t449, i64 %t450, ptr %t451, i64 %t452)
  %t455 = insertvalue %T.Str undef, ptr %t454, 0
  %t456 = insertvalue %T.Str %t455, i64 %t453, 1
  %t457 = insertvalue %T.Str %t456, i1 true, 2
  call void @snake_drop_Str(%T.Str %t448)
  store %T.Str %t457, ptr %l1
  %t458 = load i1, ptr %d12
  br i1 %t458, label %drop176, label %drop_done177
drop176:
  store i1 false, ptr %d12
  %t459 = load %T.Str, ptr %l12
  call void @snake_drop_Str(%T.Str %t459)
  br label %drop_done177
drop_done177:
  br label %for_step170
for_step170:
  %t460 = load i64, ptr %fl0
  %t461 = add i64 %t460, 1
  store i64 %t461, ptr %fl0
  br label %for_cond168
for_end171:
  %t462 = load i1, ptr %d8
  br i1 %t462, label %drop178, label %drop_done179
drop178:
  store i1 false, ptr %d8
  %t463 = load %T.L_Str, ptr %l8
  call void @snake_drop_L_Str(%T.L_Str %t463)
  br label %drop_done179
drop_done179:
  %t464 = load i1, ptr %d3
  br i1 %t464, label %drop180, label %drop_done181
drop180:
  store i1 false, ptr %d3
  %t465 = load %T.L_Str, ptr %l3
  call void @snake_drop_L_Str(%T.L_Str %t465)
  br label %drop_done181
drop_done181:
  br label %for_step160
for_step160:
  %t466 = load i64, ptr %fl1
  %t467 = add i64 %t466, 1
  store i64 %t467, ptr %fl1
  br label %for_cond158
for_end161:
  %t468 = load %T.Str, ptr %l1
  store i1 false, ptr %d1
  %t469 = load i1, ptr %d13
  br i1 %t469, label %drop182, label %drop_done183
drop182:
  store i1 false, ptr %d13
  %t470 = load %T.Str, ptr %l13
  call void @snake_drop_Str(%T.Str %t470)
  br label %drop_done183
drop_done183:
  store %T.Str %t468, ptr %l13
  store i1 true, ptr %d13
  %t471 = load i1, ptr %d1
  br i1 %t471, label %drop184, label %drop_done185
drop184:
  store i1 false, ptr %d1
  %t472 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t472)
  br label %drop_done185
drop_done185:
  %t473 = load i1, ptr %d0
  br i1 %t473, label %drop186, label %drop_done187
drop186:
  store i1 false, ptr %d0
  %t474 = load %T.L_L_Str, ptr %l0
  call void @snake_drop_L_L_Str(%T.L_L_Str %t474)
  br label %drop_done187
drop_done187:
  %t475 = load %T.Str, ptr %l13
  ret %T.Str %t475
}
define internal %T.O_Int @snake_fn_wasm_opt_inc(%T.O_Int %arg0) {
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
  %t476 = load %T.O_Int, ptr %l0
  store %T.O_Int %t476, ptr %l2
  %t477 = load %T.O_Int, ptr %l2
  %t478 = extractvalue %T.O_Int %t477, 0
  %t479 = icmp eq i64 %t478, 0
  br i1 %t479, label %match_arm189, label %match_next190
match_arm189:
  %t480 = extractvalue %T.O_Int %t477, 1
  %t481 = extractvalue %T.P_O_Int_0 %t480, 0
  store i64 %t481, ptr %l1
  %t482 = load i64, ptr %l1
  %t483 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t482, i64 1)
  %t484 = extractvalue { i64, i1 } %t483, 0
  %t485 = extractvalue { i64, i1 } %t483, 1
  br i1 %t485, label %trap191, label %ok192
trap191:
  call void @snake_abort(ptr @.trap.17, i64 70)
  unreachable
ok192:
  store i64 %t484, ptr %l3
  %t486 = load i64, ptr %l3
  %t487 = insertvalue %T.P_O_Int_0 undef, i64 %t486, 0
  %t488 = insertvalue %T.O_Int undef, i64 0, 0
  %t489 = insertvalue %T.O_Int %t488, %T.P_O_Int_0 %t487, 1
  store %T.O_Int %t489, ptr %l4
  %t490 = load %T.O_Int, ptr %l4
  store %T.O_Int %t490, ptr %l5
  %t491 = load %T.O_Int, ptr %l5
  ret %T.O_Int %t491
match_next190:
  br label %match_arm193
match_arm193:
  %t492 = insertvalue %T.O_Int undef, i64 1, 0
  store %T.O_Int %t492, ptr %l6
  %t493 = load %T.O_Int, ptr %l6
  store %T.O_Int %t493, ptr %l7
  %t494 = load %T.O_Int, ptr %l7
  ret %T.O_Int %t494
}
define internal %T.O_Bool @snake_fn_wasm_opt_not(%T.O_Bool %arg0) {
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
  %t495 = load %T.O_Bool, ptr %l0
  store %T.O_Bool %t495, ptr %l2
  %t496 = load %T.O_Bool, ptr %l2
  %t497 = extractvalue %T.O_Bool %t496, 0
  %t498 = icmp eq i64 %t497, 0
  br i1 %t498, label %match_arm195, label %match_next196
match_arm195:
  %t499 = extractvalue %T.O_Bool %t496, 1
  %t500 = extractvalue %T.P_O_Bool_0 %t499, 0
  store i1 %t500, ptr %l1
  %t501 = load i1, ptr %l1
  %t502 = xor i1 %t501, true
  store i1 %t502, ptr %l3
  %t503 = load i1, ptr %l3
  %t504 = insertvalue %T.P_O_Bool_0 undef, i1 %t503, 0
  %t505 = insertvalue %T.O_Bool undef, i64 0, 0
  %t506 = insertvalue %T.O_Bool %t505, %T.P_O_Bool_0 %t504, 1
  store %T.O_Bool %t506, ptr %l4
  %t507 = load %T.O_Bool, ptr %l4
  store %T.O_Bool %t507, ptr %l5
  %t508 = load %T.O_Bool, ptr %l5
  ret %T.O_Bool %t508
match_next196:
  br label %match_arm197
match_arm197:
  %t509 = insertvalue %T.O_Bool undef, i64 1, 0
  store %T.O_Bool %t509, ptr %l6
  %t510 = load %T.O_Bool, ptr %l6
  store %T.O_Bool %t510, ptr %l7
  %t511 = load %T.O_Bool, ptr %l7
  ret %T.O_Bool %t511
}
define internal i64 @snake_fn_wasm_opt_str_len(%T.O_Str %arg0) {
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
  %t512 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t513 = load i1, ptr %d2
  br i1 %t513, label %drop198, label %drop_done199
drop198:
  store i1 false, ptr %d2
  %t514 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t514)
  br label %drop_done199
drop_done199:
  store %T.O_Str %t512, ptr %l2
  store i1 true, ptr %d2
  %t515 = load %T.O_Str, ptr %l2
  %t516 = extractvalue %T.O_Str %t515, 0
  %t517 = icmp eq i64 %t516, 0
  br i1 %t517, label %match_arm201, label %match_next202
match_arm201:
  %t518 = extractvalue %T.O_Str %t515, 1
  %t519 = extractvalue %T.P_O_Str_0 %t518, 0
  store %T.Str %t519, ptr %l1
  store i1 true, ptr %d1
  %t520 = load %T.Str, ptr %l1
  %t521 = extractvalue %T.Str %t520, 1
  store i64 %t521, ptr %l3
  %t522 = load i64, ptr %l3
  store i64 %t522, ptr %l4
  %t523 = load i1, ptr %d1
  br i1 %t523, label %drop203, label %drop_done204
drop203:
  store i1 false, ptr %d1
  %t524 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t524)
  br label %drop_done204
drop_done204:
  %t525 = load i1, ptr %d0
  br i1 %t525, label %drop205, label %drop_done206
drop205:
  store i1 false, ptr %d0
  %t526 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t526)
  br label %drop_done206
drop_done206:
  %t527 = load i64, ptr %l4
  ret i64 %t527
match_next202:
  br label %match_arm207
match_arm207:
  %t528 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t529 = extractvalue { i64, i1 } %t528, 0
  %t530 = extractvalue { i64, i1 } %t528, 1
  br i1 %t530, label %trap208, label %ok209
trap208:
  call void @snake_abort(ptr @.trap.18, i64 76)
  unreachable
ok209:
  store i64 %t529, ptr %l5
  %t531 = load i64, ptr %l5
  store i64 %t531, ptr %l6
  %t532 = load i1, ptr %d0
  br i1 %t532, label %drop210, label %drop_done211
drop210:
  store i1 false, ptr %d0
  %t533 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t533)
  br label %drop_done211
drop_done211:
  %t534 = load i64, ptr %l6
  ret i64 %t534
}
define internal %T.O_Str @snake_fn_wasm_opt_str_wrap(%T.O_Str %arg0) {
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
  %t535 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t536 = load i1, ptr %d2
  br i1 %t536, label %drop212, label %drop_done213
drop212:
  store i1 false, ptr %d2
  %t537 = load %T.O_Str, ptr %l2
  call void @snake_drop_O_Str(%T.O_Str %t537)
  br label %drop_done213
drop_done213:
  store %T.O_Str %t535, ptr %l2
  store i1 true, ptr %d2
  %t538 = load %T.O_Str, ptr %l2
  %t539 = extractvalue %T.O_Str %t538, 0
  %t540 = icmp eq i64 %t539, 0
  br i1 %t540, label %match_arm215, label %match_next216
match_arm215:
  %t541 = extractvalue %T.O_Str %t538, 1
  %t542 = extractvalue %T.P_O_Str_0 %t541, 0
  store %T.Str %t542, ptr %l1
  store i1 true, ptr %d1
  %t543 = load %T.Str, ptr @.str.val.9
  %t544 = load %T.Str, ptr %l1
  %t545 = extractvalue %T.Str %t543, 0
  %t546 = extractvalue %T.Str %t543, 1
  %t547 = extractvalue %T.Str %t544, 0
  %t548 = extractvalue %T.Str %t544, 1
  %t549 = add i64 %t546, %t548
  %t550 = call ptr @snake_str_concat(ptr %t545, i64 %t546, ptr %t547, i64 %t548)
  %t551 = insertvalue %T.Str undef, ptr %t550, 0
  %t552 = insertvalue %T.Str %t551, i64 %t549, 1
  %t553 = insertvalue %T.Str %t552, i1 true, 2
  %t554 = load i1, ptr %d3
  br i1 %t554, label %drop217, label %drop_done218
drop217:
  store i1 false, ptr %d3
  %t555 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t555)
  br label %drop_done218
drop_done218:
  store %T.Str %t553, ptr %l3
  store i1 true, ptr %d3
  %t556 = load %T.Str, ptr %l3
  %t557 = load %T.Str, ptr @.str.val.10
  %t558 = extractvalue %T.Str %t556, 0
  %t559 = extractvalue %T.Str %t556, 1
  %t560 = extractvalue %T.Str %t557, 0
  %t561 = extractvalue %T.Str %t557, 1
  %t562 = add i64 %t559, %t561
  %t563 = call ptr @snake_str_concat(ptr %t558, i64 %t559, ptr %t560, i64 %t561)
  %t564 = insertvalue %T.Str undef, ptr %t563, 0
  %t565 = insertvalue %T.Str %t564, i64 %t562, 1
  %t566 = insertvalue %T.Str %t565, i1 true, 2
  %t567 = load i1, ptr %d4
  br i1 %t567, label %drop219, label %drop_done220
drop219:
  store i1 false, ptr %d4
  %t568 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t568)
  br label %drop_done220
drop_done220:
  store %T.Str %t566, ptr %l4
  store i1 true, ptr %d4
  %t569 = load %T.Str, ptr %l4
  store i1 false, ptr %d4
  %t570 = insertvalue %T.P_O_Str_0 undef, %T.Str %t569, 0
  %t571 = insertvalue %T.O_Str undef, i64 0, 0
  %t572 = insertvalue %T.O_Str %t571, %T.P_O_Str_0 %t570, 1
  %t573 = load i1, ptr %d5
  br i1 %t573, label %drop221, label %drop_done222
drop221:
  store i1 false, ptr %d5
  %t574 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t574)
  br label %drop_done222
drop_done222:
  store %T.O_Str %t572, ptr %l5
  store i1 true, ptr %d5
  %t575 = load %T.O_Str, ptr %l5
  store i1 false, ptr %d5
  %t576 = load i1, ptr %d6
  br i1 %t576, label %drop223, label %drop_done224
drop223:
  store i1 false, ptr %d6
  %t577 = load %T.O_Str, ptr %l6
  call void @snake_drop_O_Str(%T.O_Str %t577)
  br label %drop_done224
drop_done224:
  store %T.O_Str %t575, ptr %l6
  store i1 true, ptr %d6
  %t578 = load i1, ptr %d5
  br i1 %t578, label %drop225, label %drop_done226
drop225:
  store i1 false, ptr %d5
  %t579 = load %T.O_Str, ptr %l5
  call void @snake_drop_O_Str(%T.O_Str %t579)
  br label %drop_done226
drop_done226:
  %t580 = load i1, ptr %d4
  br i1 %t580, label %drop227, label %drop_done228
drop227:
  store i1 false, ptr %d4
  %t581 = load %T.Str, ptr %l4
  call void @snake_drop_Str(%T.Str %t581)
  br label %drop_done228
drop_done228:
  %t582 = load i1, ptr %d3
  br i1 %t582, label %drop229, label %drop_done230
drop229:
  store i1 false, ptr %d3
  %t583 = load %T.Str, ptr %l3
  call void @snake_drop_Str(%T.Str %t583)
  br label %drop_done230
drop_done230:
  %t584 = load i1, ptr %d1
  br i1 %t584, label %drop231, label %drop_done232
drop231:
  store i1 false, ptr %d1
  %t585 = load %T.Str, ptr %l1
  call void @snake_drop_Str(%T.Str %t585)
  br label %drop_done232
drop_done232:
  %t586 = load i1, ptr %d0
  br i1 %t586, label %drop233, label %drop_done234
drop233:
  store i1 false, ptr %d0
  %t587 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t587)
  br label %drop_done234
drop_done234:
  %t588 = load %T.O_Str, ptr %l6
  ret %T.O_Str %t588
match_next216:
  br label %match_arm235
match_arm235:
  %t589 = insertvalue %T.O_Str undef, i64 1, 0
  %t590 = load i1, ptr %d7
  br i1 %t590, label %drop236, label %drop_done237
drop236:
  store i1 false, ptr %d7
  %t591 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t591)
  br label %drop_done237
drop_done237:
  store %T.O_Str %t589, ptr %l7
  store i1 true, ptr %d7
  %t592 = load %T.O_Str, ptr %l7
  store i1 false, ptr %d7
  %t593 = load i1, ptr %d8
  br i1 %t593, label %drop238, label %drop_done239
drop238:
  store i1 false, ptr %d8
  %t594 = load %T.O_Str, ptr %l8
  call void @snake_drop_O_Str(%T.O_Str %t594)
  br label %drop_done239
drop_done239:
  store %T.O_Str %t592, ptr %l8
  store i1 true, ptr %d8
  %t595 = load i1, ptr %d7
  br i1 %t595, label %drop240, label %drop_done241
drop240:
  store i1 false, ptr %d7
  %t596 = load %T.O_Str, ptr %l7
  call void @snake_drop_O_Str(%T.O_Str %t596)
  br label %drop_done241
drop_done241:
  %t597 = load i1, ptr %d0
  br i1 %t597, label %drop242, label %drop_done243
drop242:
  store i1 false, ptr %d0
  %t598 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t598)
  br label %drop_done243
drop_done243:
  %t599 = load %T.O_Str, ptr %l8
  ret %T.O_Str %t599
}
define internal %T.O_Str @snake_fn_wasm_opt_str_lit() {
entry:
  %l0 = alloca %T.O_Str
  %l1 = alloca %T.O_Str
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %t600 = load %T.Str, ptr @.str.val.1
  %t601 = insertvalue %T.P_O_Str_0 undef, %T.Str %t600, 0
  %t602 = insertvalue %T.O_Str undef, i64 0, 0
  %t603 = insertvalue %T.O_Str %t602, %T.P_O_Str_0 %t601, 1
  %t604 = load i1, ptr %d0
  br i1 %t604, label %drop244, label %drop_done245
drop244:
  store i1 false, ptr %d0
  %t605 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t605)
  br label %drop_done245
drop_done245:
  store %T.O_Str %t603, ptr %l0
  store i1 true, ptr %d0
  %t606 = load %T.O_Str, ptr %l0
  store i1 false, ptr %d0
  %t607 = load i1, ptr %d1
  br i1 %t607, label %drop246, label %drop_done247
drop246:
  store i1 false, ptr %d1
  %t608 = load %T.O_Str, ptr %l1
  call void @snake_drop_O_Str(%T.O_Str %t608)
  br label %drop_done247
drop_done247:
  store %T.O_Str %t606, ptr %l1
  store i1 true, ptr %d1
  %t609 = load i1, ptr %d0
  br i1 %t609, label %drop248, label %drop_done249
drop248:
  store i1 false, ptr %d0
  %t610 = load %T.O_Str, ptr %l0
  call void @snake_drop_O_Str(%T.O_Str %t610)
  br label %drop_done249
drop_done249:
  %t611 = load %T.O_Str, ptr %l1
  ret %T.O_Str %t611
}
define internal i64 @snake_fn_wasm_opt_list_sum(%T.O_L_Int %arg0) {
entry:
  %l0 = alloca %T.O_L_Int
  %l1 = alloca %T.L_Int
  %l2 = alloca i64
  %l3 = alloca i64
  %l4 = alloca %T.O_L_Int
  %l5 = alloca i64
  %l6 = alloca i64
  %l7 = alloca i64
  %l8 = alloca i64
  %fl0 = alloca i64
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d4 = alloca i1
  store i1 false, ptr %d4
  store %T.O_L_Int %arg0, ptr %l0
  store i1 true, ptr %d0
  %t612 = load %T.O_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t613 = load i1, ptr %d4
  br i1 %t613, label %drop250, label %drop_done251
drop250:
  store i1 false, ptr %d4
  %t614 = load %T.O_L_Int, ptr %l4
  call void @snake_drop_O_L_Int(%T.O_L_Int %t614)
  br label %drop_done251
drop_done251:
  store %T.O_L_Int %t612, ptr %l4
  store i1 true, ptr %d4
  %t615 = load %T.O_L_Int, ptr %l4
  %t616 = extractvalue %T.O_L_Int %t615, 0
  %t617 = icmp eq i64 %t616, 0
  br i1 %t617, label %match_arm253, label %match_next254
match_arm253:
  %t618 = extractvalue %T.O_L_Int %t615, 1
  %t619 = extractvalue %T.P_O_L_Int_0 %t618, 0
  store %T.L_Int %t619, ptr %l1
  store i1 true, ptr %d1
  store i64 0, ptr %l2
  %t620 = load %T.L_Int, ptr %l1
  %t621 = extractvalue %T.L_Int %t620, 0
  %t622 = extractvalue %T.L_Int %t620, 1
  store i64 0, ptr %fl0
  br label %forl_cond255
forl_cond255:
  %t623 = load i64, ptr %fl0
  %t624 = icmp slt i64 %t623, %t622
  br i1 %t624, label %forl_body256, label %forl_end258
forl_body256:
  %t625 = getelementptr i64, ptr %t621, i64 %t623
  %t626 = load i64, ptr %t625
  store i64 %t626, ptr %l3
  %t627 = load i64, ptr %l2
  %t628 = load i64, ptr %l3
  %t629 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t627, i64 %t628)
  %t630 = extractvalue { i64, i1 } %t629, 0
  %t631 = extractvalue { i64, i1 } %t629, 1
  br i1 %t631, label %trap259, label %ok260
trap259:
  call void @snake_abort(ptr @.trap.19, i64 71)
  unreachable
ok260:
  store i64 %t630, ptr %l5
  %t632 = load i64, ptr %l5
  store i64 %t632, ptr %l2
  br label %forl_step257
forl_step257:
  %t633 = load i64, ptr %fl0
  %t634 = add i64 %t633, 1
  store i64 %t634, ptr %fl0
  br label %forl_cond255
forl_end258:
  %t635 = load i64, ptr %l2
  store i64 %t635, ptr %l6
  %t636 = load i1, ptr %d1
  br i1 %t636, label %drop261, label %drop_done262
drop261:
  store i1 false, ptr %d1
  %t637 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t637)
  br label %drop_done262
drop_done262:
  %t638 = load i1, ptr %d0
  br i1 %t638, label %drop263, label %drop_done264
drop263:
  store i1 false, ptr %d0
  %t639 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t639)
  br label %drop_done264
drop_done264:
  %t640 = load i64, ptr %l6
  ret i64 %t640
match_next254:
  br label %match_arm265
match_arm265:
  %t641 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t642 = extractvalue { i64, i1 } %t641, 0
  %t643 = extractvalue { i64, i1 } %t641, 1
  br i1 %t643, label %trap266, label %ok267
trap266:
  call void @snake_abort(ptr @.trap.20, i64 77)
  unreachable
ok267:
  store i64 %t642, ptr %l7
  %t644 = load i64, ptr %l7
  store i64 %t644, ptr %l8
  %t645 = load i1, ptr %d0
  br i1 %t645, label %drop268, label %drop_done269
drop268:
  store i1 false, ptr %d0
  %t646 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t646)
  br label %drop_done269
drop_done269:
  %t647 = load i64, ptr %l8
  ret i64 %t647
}
define internal %T.O_L_Int @snake_fn_wasm_opt_list_make() {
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
  %t648 = getelementptr i64, ptr null, i64 2
  %t649 = ptrtoint ptr %t648 to i64
  %t650 = call ptr @snake_alloc(i64 %t649)
  %t651 = getelementptr i64, ptr %t650, i64 0
  store i64 1, ptr %t651
  %t652 = getelementptr i64, ptr %t650, i64 1
  store i64 2, ptr %t652
  %t653 = insertvalue %T.L_Int undef, ptr %t650, 0
  %t654 = insertvalue %T.L_Int %t653, i64 2, 1
  %t655 = load i1, ptr %d1
  br i1 %t655, label %drop270, label %drop_done271
drop270:
  store i1 false, ptr %d1
  %t656 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t656)
  br label %drop_done271
drop_done271:
  store %T.L_Int %t654, ptr %l1
  store i1 true, ptr %d1
  %t657 = load %T.L_Int, ptr %l1
  store i1 false, ptr %d1
  %t658 = load i1, ptr %d0
  br i1 %t658, label %drop272, label %drop_done273
drop272:
  store i1 false, ptr %d0
  %t659 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t659)
  br label %drop_done273
drop_done273:
  store %T.L_Int %t657, ptr %l0
  store i1 true, ptr %d0
  %t660 = load %T.L_Int, ptr %l0
  store i1 false, ptr %d0
  %t661 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t660, 0
  %t662 = insertvalue %T.O_L_Int undef, i64 0, 0
  %t663 = insertvalue %T.O_L_Int %t662, %T.P_O_L_Int_0 %t661, 1
  %t664 = load i1, ptr %d2
  br i1 %t664, label %drop274, label %drop_done275
drop274:
  store i1 false, ptr %d2
  %t665 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t665)
  br label %drop_done275
drop_done275:
  store %T.O_L_Int %t663, ptr %l2
  store i1 true, ptr %d2
  %t666 = load %T.O_L_Int, ptr %l2
  store i1 false, ptr %d2
  %t667 = load i1, ptr %d3
  br i1 %t667, label %drop276, label %drop_done277
drop276:
  store i1 false, ptr %d3
  %t668 = load %T.O_L_Int, ptr %l3
  call void @snake_drop_O_L_Int(%T.O_L_Int %t668)
  br label %drop_done277
drop_done277:
  store %T.O_L_Int %t666, ptr %l3
  store i1 true, ptr %d3
  %t669 = load i1, ptr %d2
  br i1 %t669, label %drop278, label %drop_done279
drop278:
  store i1 false, ptr %d2
  %t670 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t670)
  br label %drop_done279
drop_done279:
  %t671 = load i1, ptr %d1
  br i1 %t671, label %drop280, label %drop_done281
drop280:
  store i1 false, ptr %d1
  %t672 = load %T.L_Int, ptr %l1
  call void @snake_drop_L_Int(%T.L_Int %t672)
  br label %drop_done281
drop_done281:
  %t673 = load i1, ptr %d0
  br i1 %t673, label %drop282, label %drop_done283
drop282:
  store i1 false, ptr %d0
  %t674 = load %T.L_Int, ptr %l0
  call void @snake_drop_L_Int(%T.L_Int %t674)
  br label %drop_done283
drop_done283:
  %t675 = load %T.O_L_Int, ptr %l3
  ret %T.O_L_Int %t675
}
define internal %T.O_L_Int @snake_fn_wasm_opt_list_none() {
entry:
  %l0 = alloca %T.O_L_Int
  %l1 = alloca %T.O_L_Int
  %l2 = alloca %T.O_L_Int
  %d0 = alloca i1
  store i1 false, ptr %d0
  %d1 = alloca i1
  store i1 false, ptr %d1
  %d2 = alloca i1
  store i1 false, ptr %d2
  %t676 = insertvalue %T.O_L_Int undef, i64 1, 0
  %t677 = load i1, ptr %d1
  br i1 %t677, label %drop284, label %drop_done285
drop284:
  store i1 false, ptr %d1
  %t678 = load %T.O_L_Int, ptr %l1
  call void @snake_drop_O_L_Int(%T.O_L_Int %t678)
  br label %drop_done285
drop_done285:
  store %T.O_L_Int %t676, ptr %l1
  store i1 true, ptr %d1
  %t679 = load %T.O_L_Int, ptr %l1
  store i1 false, ptr %d1
  %t680 = load i1, ptr %d0
  br i1 %t680, label %drop286, label %drop_done287
drop286:
  store i1 false, ptr %d0
  %t681 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t681)
  br label %drop_done287
drop_done287:
  store %T.O_L_Int %t679, ptr %l0
  store i1 true, ptr %d0
  %t682 = load %T.O_L_Int, ptr %l0
  store i1 false, ptr %d0
  %t683 = load i1, ptr %d2
  br i1 %t683, label %drop288, label %drop_done289
drop288:
  store i1 false, ptr %d2
  %t684 = load %T.O_L_Int, ptr %l2
  call void @snake_drop_O_L_Int(%T.O_L_Int %t684)
  br label %drop_done289
drop_done289:
  store %T.O_L_Int %t682, ptr %l2
  store i1 true, ptr %d2
  %t685 = load i1, ptr %d1
  br i1 %t685, label %drop290, label %drop_done291
drop290:
  store i1 false, ptr %d1
  %t686 = load %T.O_L_Int, ptr %l1
  call void @snake_drop_O_L_Int(%T.O_L_Int %t686)
  br label %drop_done291
drop_done291:
  %t687 = load i1, ptr %d0
  br i1 %t687, label %drop292, label %drop_done293
drop292:
  store i1 false, ptr %d0
  %t688 = load %T.O_L_Int, ptr %l0
  call void @snake_drop_O_L_Int(%T.O_L_Int %t688)
  br label %drop_done293
drop_done293:
  %t689 = load %T.O_L_Int, ptr %l2
  ret %T.O_L_Int %t689
}
define internal i64 @snake_fn_wasm_opt_str_list_len(%T.O_L_Str %arg0) {
entry:
  %l0 = alloca %T.O_L_Str
  %l1 = alloca %T.L_Str
  %l2 = alloca %T.O_L_Str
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
  store %T.O_L_Str %arg0, ptr %l0
  store i1 true, ptr %d0
  %t690 = load %T.O_L_Str, ptr %l0
  store i1 false, ptr %d0
  %t691 = load i1, ptr %d2
  br i1 %t691, label %drop294, label %drop_done295
drop294:
  store i1 false, ptr %d2
  %t692 = load %T.O_L_Str, ptr %l2
  call void @snake_drop_O_L_Str(%T.O_L_Str %t692)
  br label %drop_done295
drop_done295:
  store %T.O_L_Str %t690, ptr %l2
  store i1 true, ptr %d2
  %t693 = load %T.O_L_Str, ptr %l2
  %t694 = extractvalue %T.O_L_Str %t693, 0
  %t695 = icmp eq i64 %t694, 0
  br i1 %t695, label %match_arm297, label %match_next298
match_arm297:
  %t696 = extractvalue %T.O_L_Str %t693, 1
  %t697 = extractvalue %T.P_O_L_Str_0 %t696, 0
  store %T.L_Str %t697, ptr %l1
  store i1 true, ptr %d1
  %t698 = load %T.L_Str, ptr %l1
  %t699 = extractvalue %T.L_Str %t698, 1
  store i64 %t699, ptr %l3
  %t700 = load i64, ptr %l3
  store i64 %t700, ptr %l4
  %t701 = load i1, ptr %d1
  br i1 %t701, label %drop299, label %drop_done300
drop299:
  store i1 false, ptr %d1
  %t702 = load %T.L_Str, ptr %l1
  call void @snake_drop_L_Str(%T.L_Str %t702)
  br label %drop_done300
drop_done300:
  %t703 = load i1, ptr %d0
  br i1 %t703, label %drop301, label %drop_done302
drop301:
  store i1 false, ptr %d0
  %t704 = load %T.O_L_Str, ptr %l0
  call void @snake_drop_O_L_Str(%T.O_L_Str %t704)
  br label %drop_done302
drop_done302:
  %t705 = load i64, ptr %l4
  ret i64 %t705
match_next298:
  br label %match_arm303
match_arm303:
  %t706 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t707 = extractvalue { i64, i1 } %t706, 0
  %t708 = extractvalue { i64, i1 } %t706, 1
  br i1 %t708, label %trap304, label %ok305
trap304:
  call void @snake_abort(ptr @.trap.21, i64 77)
  unreachable
ok305:
  store i64 %t707, ptr %l5
  %t709 = load i64, ptr %l5
  store i64 %t709, ptr %l6
  %t710 = load i1, ptr %d0
  br i1 %t710, label %drop306, label %drop_done307
drop306:
  store i1 false, ptr %d0
  %t711 = load %T.O_L_Str, ptr %l0
  call void @snake_drop_O_L_Str(%T.O_L_Str %t711)
  br label %drop_done307
drop_done307:
  %t712 = load i64, ptr %l6
  ret i64 %t712
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @wasm_add(i64 %arg0, i64 %arg1) "wasm-export-name"="wasm_add" {
entry:
  %t713 = call i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1)
  ret i64 %t713
}
define zeroext i1 @wasm_flag(i1 zeroext %arg0) "wasm-export-name"="wasm_flag" {
entry:
  %t714 = call zeroext i1 @snake_fn_wasm_flag(i1 %arg0)
  ret i1 %t714
}
define %T.CStr @wasm_greet(%T.CStr %arg0) "wasm-export-name"="wasm_greet" {
entry:
  %t715 = extractvalue %T.CStr %arg0, 0
  %t716 = extractvalue %T.CStr %arg0, 1
  %t717 = insertvalue %T.Str undef, ptr %t715, 0
  %t718 = insertvalue %T.Str %t717, i64 %t716, 1
  %t719 = insertvalue %T.Str %t718, i1 false, 2
  %t720 = call %T.Str @snake_fn_wasm_greet(%T.Str %t719)
  %t721 = extractvalue %T.Str %t720, 0
  %t722 = extractvalue %T.Str %t720, 1
  %t723 = extractvalue %T.Str %t720, 2
  br i1 %t723, label %export_owned308, label %export_clone309
export_owned308:
  br label %export_done310
export_clone309:
  %t724 = call ptr @snake_str_clone(ptr %t721, i64 %t722)
  br label %export_done310
export_done310:
  %t725 = phi ptr [ %t721, %export_owned308 ], [ %t724, %export_clone309 ]
  %t726 = insertvalue %T.CStr undef, ptr %t725, 0
  %t727 = insertvalue %T.CStr %t726, i64 %t722, 1
  ret %T.CStr %t727
}
define %T.CStr @wasm_lit() "wasm-export-name"="wasm_lit" {
entry:
  %t728 = call %T.Str @snake_fn_wasm_lit()
  %t729 = extractvalue %T.Str %t728, 0
  %t730 = extractvalue %T.Str %t728, 1
  %t731 = extractvalue %T.Str %t728, 2
  br i1 %t731, label %export_owned311, label %export_clone312
export_owned311:
  br label %export_done313
export_clone312:
  %t732 = call ptr @snake_str_clone(ptr %t729, i64 %t730)
  br label %export_done313
export_done313:
  %t733 = phi ptr [ %t729, %export_owned311 ], [ %t732, %export_clone312 ]
  %t734 = insertvalue %T.CStr undef, ptr %t733, 0
  %t735 = insertvalue %T.CStr %t734, i64 %t730, 1
  ret %T.CStr %t735
}
define zeroext i1 @wasm_eq(%T.CStr %arg0, %T.CStr %arg1) "wasm-export-name"="wasm_eq" {
entry:
  %t736 = extractvalue %T.CStr %arg0, 0
  %t737 = extractvalue %T.CStr %arg0, 1
  %t738 = insertvalue %T.Str undef, ptr %t736, 0
  %t739 = insertvalue %T.Str %t738, i64 %t737, 1
  %t740 = insertvalue %T.Str %t739, i1 false, 2
  %t741 = extractvalue %T.CStr %arg1, 0
  %t742 = extractvalue %T.CStr %arg1, 1
  %t743 = insertvalue %T.Str undef, ptr %t741, 0
  %t744 = insertvalue %T.Str %t743, i64 %t742, 1
  %t745 = insertvalue %T.Str %t744, i1 false, 2
  %t746 = call zeroext i1 @snake_fn_wasm_eq(%T.Str %t740, %T.Str %t745)
  ret i1 %t746
}
define i64 @wasm_overflow(i64 %arg0) "wasm-export-name"="wasm_overflow" {
entry:
  %t747 = call i64 @snake_fn_wasm_overflow(i64 %arg0)
  ret i64 %t747
}
define i64 @wasm_sum(%T.CList %arg0) "wasm-export-name"="wasm_sum" {
entry:
  %t748 = extractvalue %T.CList %arg0, 0
  %t749 = extractvalue %T.CList %arg0, 1
  %t750 = insertvalue %T.L_Int undef, ptr %t748, 0
  %t751 = insertvalue %T.L_Int %t750, i64 %t749, 1
  %t752 = call i64 @snake_fn_wasm_sum(%T.L_Int %t751)
  ret i64 %t752
}
define %T.CList @wasm_twice(%T.CList %arg0) "wasm-export-name"="wasm_twice" {
entry:
  %t753 = extractvalue %T.CList %arg0, 0
  %t754 = extractvalue %T.CList %arg0, 1
  %t755 = insertvalue %T.L_Int undef, ptr %t753, 0
  %t756 = insertvalue %T.L_Int %t755, i64 %t754, 1
  %t757 = call %T.L_Int @snake_fn_wasm_twice(%T.L_Int %t756)
  %t758 = extractvalue %T.L_Int %t757, 0
  %t759 = extractvalue %T.L_Int %t757, 1
  %t760 = insertvalue %T.CList undef, ptr %t758, 0
  %t761 = insertvalue %T.CList %t760, i64 %t759, 1
  ret %T.CList %t761
}
define i64 @wasm_count_true(%T.CList %arg0) "wasm-export-name"="wasm_count_true" {
entry:
  %t762 = extractvalue %T.CList %arg0, 0
  %t763 = extractvalue %T.CList %arg0, 1
  %t764 = insertvalue %T.L_Bool undef, ptr %t762, 0
  %t765 = insertvalue %T.L_Bool %t764, i64 %t763, 1
  %t766 = call i64 @snake_fn_wasm_count_true(%T.L_Bool %t765)
  ret i64 %t766
}
define %T.CList @wasm_invert(%T.CList %arg0) "wasm-export-name"="wasm_invert" {
entry:
  %t767 = extractvalue %T.CList %arg0, 0
  %t768 = extractvalue %T.CList %arg0, 1
  %t769 = insertvalue %T.L_Bool undef, ptr %t767, 0
  %t770 = insertvalue %T.L_Bool %t769, i64 %t768, 1
  %t771 = call %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %t770)
  %t772 = extractvalue %T.L_Bool %t771, 0
  %t773 = extractvalue %T.L_Bool %t771, 1
  %t774 = insertvalue %T.CList undef, ptr %t772, 0
  %t775 = insertvalue %T.CList %t774, i64 %t773, 1
  ret %T.CList %t775
}
define %T.CStr @wasm_join_strs(%T.CList %arg0) "wasm-export-name"="wasm_join_strs" {
entry:
  %t776 = extractvalue %T.CList %arg0, 0
  %t777 = extractvalue %T.CList %arg0, 1
  %t778 = getelementptr %T.Str, ptr null, i64 %t777
  %t779 = ptrtoint ptr %t778 to i64
  %t780 = call ptr @snake_alloc(i64 %t779)
  br label %snake_list_pre314
snake_list_pre314:
  br label %snake_list_loop315
snake_list_loop315:
  %t781 = phi i64 [ 0, %snake_list_pre314 ], [ %t782, %snake_list_merge318 ]
  %t783 = icmp slt i64 %t781, %t777
  br i1 %t783, label %snake_list_body316, label %snake_list_done317
snake_list_body316:
  %t784 = getelementptr %T.CStr, ptr %t776, i64 %t781
  %t785 = load %T.CStr, ptr %t784
  %t786 = extractvalue %T.CStr %t785, 0
  %t787 = extractvalue %T.CStr %t785, 1
  %t788 = insertvalue %T.Str undef, ptr %t786, 0
  %t789 = insertvalue %T.Str %t788, i64 %t787, 1
  %t790 = insertvalue %T.Str %t789, i1 true, 2
  br label %snake_list_merge318
snake_list_merge318:
  %t791 = getelementptr %T.Str, ptr %t780, i64 %t781
  store %T.Str %t790, ptr %t791
  %t782 = add i64 %t781, 1
  br label %snake_list_loop315
snake_list_done317:
  call void @snake_free(ptr %t776)
  %t792 = insertvalue %T.L_Str undef, ptr %t780, 0
  %t793 = insertvalue %T.L_Str %t792, i64 %t777, 1
  %t794 = call %T.Str @snake_fn_wasm_join_strs(%T.L_Str %t793)
  %t795 = extractvalue %T.Str %t794, 0
  %t796 = extractvalue %T.Str %t794, 1
  %t797 = extractvalue %T.Str %t794, 2
  br i1 %t797, label %export_owned319, label %export_clone320
export_owned319:
  br label %export_done321
export_clone320:
  %t798 = call ptr @snake_str_clone(ptr %t795, i64 %t796)
  br label %export_done321
export_done321:
  %t799 = phi ptr [ %t795, %export_owned319 ], [ %t798, %export_clone320 ]
  %t800 = insertvalue %T.CStr undef, ptr %t799, 0
  %t801 = insertvalue %T.CStr %t800, i64 %t796, 1
  ret %T.CStr %t801
}
define %T.CList @wasm_echo_strs(%T.CList %arg0) "wasm-export-name"="wasm_echo_strs" {
entry:
  %t802 = extractvalue %T.CList %arg0, 0
  %t803 = extractvalue %T.CList %arg0, 1
  %t804 = getelementptr %T.Str, ptr null, i64 %t803
  %t805 = ptrtoint ptr %t804 to i64
  %t806 = call ptr @snake_alloc(i64 %t805)
  br label %snake_list_pre322
snake_list_pre322:
  br label %snake_list_loop323
snake_list_loop323:
  %t807 = phi i64 [ 0, %snake_list_pre322 ], [ %t808, %snake_list_merge326 ]
  %t809 = icmp slt i64 %t807, %t803
  br i1 %t809, label %snake_list_body324, label %snake_list_done325
snake_list_body324:
  %t810 = getelementptr %T.CStr, ptr %t802, i64 %t807
  %t811 = load %T.CStr, ptr %t810
  %t812 = extractvalue %T.CStr %t811, 0
  %t813 = extractvalue %T.CStr %t811, 1
  %t814 = insertvalue %T.Str undef, ptr %t812, 0
  %t815 = insertvalue %T.Str %t814, i64 %t813, 1
  %t816 = insertvalue %T.Str %t815, i1 true, 2
  br label %snake_list_merge326
snake_list_merge326:
  %t817 = getelementptr %T.Str, ptr %t806, i64 %t807
  store %T.Str %t816, ptr %t817
  %t808 = add i64 %t807, 1
  br label %snake_list_loop323
snake_list_done325:
  call void @snake_free(ptr %t802)
  %t818 = insertvalue %T.L_Str undef, ptr %t806, 0
  %t819 = insertvalue %T.L_Str %t818, i64 %t803, 1
  %t820 = call %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %t819)
  %t821 = extractvalue %T.L_Str %t820, 0
  %t822 = extractvalue %T.L_Str %t820, 1
  %t823 = getelementptr %T.CStr, ptr null, i64 %t822
  %t824 = ptrtoint ptr %t823 to i64
  %t825 = call ptr @snake_alloc(i64 %t824)
  br label %cabi_list_pre327
cabi_list_pre327:
  br label %cabi_list_loop328
cabi_list_loop328:
  %t826 = phi i64 [ 0, %cabi_list_pre327 ], [ %t827, %cabi_list_merge331 ]
  %t828 = icmp slt i64 %t826, %t822
  br i1 %t828, label %cabi_list_body329, label %cabi_list_done330
cabi_list_body329:
  %t829 = getelementptr %T.Str, ptr %t821, i64 %t826
  %t830 = load %T.Str, ptr %t829
  %t831 = extractvalue %T.Str %t830, 0
  %t832 = extractvalue %T.Str %t830, 1
  %t833 = extractvalue %T.Str %t830, 2
  br i1 %t833, label %cabi_str_owned332, label %cabi_str_clone333
cabi_str_owned332:
  br label %cabi_list_merge331
cabi_str_clone333:
  %t834 = call ptr @snake_str_clone(ptr %t831, i64 %t832)
  br label %cabi_list_merge331
cabi_list_merge331:
  %t835 = phi ptr [ %t831, %cabi_str_owned332 ], [ %t834, %cabi_str_clone333 ]
  %t836 = insertvalue %T.CStr undef, ptr %t835, 0
  %t837 = insertvalue %T.CStr %t836, i64 %t832, 1
  %t838 = getelementptr %T.CStr, ptr %t825, i64 %t826
  store %T.CStr %t837, ptr %t838
  %t827 = add i64 %t826, 1
  br label %cabi_list_loop328
cabi_list_done330:
  call void @snake_free(ptr %t821)
  %t839 = insertvalue %T.CList undef, ptr %t825, 0
  %t840 = insertvalue %T.CList %t839, i64 %t822, 1
  ret %T.CList %t840
}
define %T.CList @wasm_make_strs(%T.CStr %arg0) "wasm-export-name"="wasm_make_strs" {
entry:
  %t841 = extractvalue %T.CStr %arg0, 0
  %t842 = extractvalue %T.CStr %arg0, 1
  %t843 = insertvalue %T.Str undef, ptr %t841, 0
  %t844 = insertvalue %T.Str %t843, i64 %t842, 1
  %t845 = insertvalue %T.Str %t844, i1 false, 2
  %t846 = call %T.L_Str @snake_fn_wasm_make_strs(%T.Str %t845)
  %t847 = extractvalue %T.L_Str %t846, 0
  %t848 = extractvalue %T.L_Str %t846, 1
  %t849 = getelementptr %T.CStr, ptr null, i64 %t848
  %t850 = ptrtoint ptr %t849 to i64
  %t851 = call ptr @snake_alloc(i64 %t850)
  br label %cabi_list_pre334
cabi_list_pre334:
  br label %cabi_list_loop335
cabi_list_loop335:
  %t852 = phi i64 [ 0, %cabi_list_pre334 ], [ %t853, %cabi_list_merge338 ]
  %t854 = icmp slt i64 %t852, %t848
  br i1 %t854, label %cabi_list_body336, label %cabi_list_done337
cabi_list_body336:
  %t855 = getelementptr %T.Str, ptr %t847, i64 %t852
  %t856 = load %T.Str, ptr %t855
  %t857 = extractvalue %T.Str %t856, 0
  %t858 = extractvalue %T.Str %t856, 1
  %t859 = extractvalue %T.Str %t856, 2
  br i1 %t859, label %cabi_str_owned339, label %cabi_str_clone340
cabi_str_owned339:
  br label %cabi_list_merge338
cabi_str_clone340:
  %t860 = call ptr @snake_str_clone(ptr %t857, i64 %t858)
  br label %cabi_list_merge338
cabi_list_merge338:
  %t861 = phi ptr [ %t857, %cabi_str_owned339 ], [ %t860, %cabi_str_clone340 ]
  %t862 = insertvalue %T.CStr undef, ptr %t861, 0
  %t863 = insertvalue %T.CStr %t862, i64 %t858, 1
  %t864 = getelementptr %T.CStr, ptr %t851, i64 %t852
  store %T.CStr %t863, ptr %t864
  %t853 = add i64 %t852, 1
  br label %cabi_list_loop335
cabi_list_done337:
  call void @snake_free(ptr %t847)
  %t865 = insertvalue %T.CList undef, ptr %t851, 0
  %t866 = insertvalue %T.CList %t865, i64 %t848, 1
  ret %T.CList %t866
}
define i64 @wasm_nested_sum(%T.CList %arg0) "wasm-export-name"="wasm_nested_sum" {
entry:
  %t867 = extractvalue %T.CList %arg0, 0
  %t868 = extractvalue %T.CList %arg0, 1
  %t869 = getelementptr %T.L_Int, ptr null, i64 %t868
  %t870 = ptrtoint ptr %t869 to i64
  %t871 = call ptr @snake_alloc(i64 %t870)
  br label %snake_list_pre341
snake_list_pre341:
  br label %snake_list_loop342
snake_list_loop342:
  %t872 = phi i64 [ 0, %snake_list_pre341 ], [ %t873, %snake_list_merge345 ]
  %t874 = icmp slt i64 %t872, %t868
  br i1 %t874, label %snake_list_body343, label %snake_list_done344
snake_list_body343:
  %t875 = getelementptr %T.CList, ptr %t867, i64 %t872
  %t876 = load %T.CList, ptr %t875
  %t877 = extractvalue %T.CList %t876, 0
  %t878 = extractvalue %T.CList %t876, 1
  %t879 = insertvalue %T.L_Int undef, ptr %t877, 0
  %t880 = insertvalue %T.L_Int %t879, i64 %t878, 1
  br label %snake_list_merge345
snake_list_merge345:
  %t881 = getelementptr %T.L_Int, ptr %t871, i64 %t872
  store %T.L_Int %t880, ptr %t881
  %t873 = add i64 %t872, 1
  br label %snake_list_loop342
snake_list_done344:
  call void @snake_free(ptr %t867)
  %t882 = insertvalue %T.L_L_Int undef, ptr %t871, 0
  %t883 = insertvalue %T.L_L_Int %t882, i64 %t868, 1
  %t884 = call i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %t883)
  ret i64 %t884
}
define %T.CList @wasm_nested_make() "wasm-export-name"="wasm_nested_make" {
entry:
  %t885 = call %T.L_L_Int @snake_fn_wasm_nested_make()
  %t886 = extractvalue %T.L_L_Int %t885, 0
  %t887 = extractvalue %T.L_L_Int %t885, 1
  %t888 = getelementptr %T.CList, ptr null, i64 %t887
  %t889 = ptrtoint ptr %t888 to i64
  %t890 = call ptr @snake_alloc(i64 %t889)
  br label %cabi_list_pre346
cabi_list_pre346:
  br label %cabi_list_loop347
cabi_list_loop347:
  %t891 = phi i64 [ 0, %cabi_list_pre346 ], [ %t892, %cabi_list_merge350 ]
  %t893 = icmp slt i64 %t891, %t887
  br i1 %t893, label %cabi_list_body348, label %cabi_list_done349
cabi_list_body348:
  %t894 = getelementptr %T.L_Int, ptr %t886, i64 %t891
  %t895 = load %T.L_Int, ptr %t894
  %t896 = extractvalue %T.L_Int %t895, 0
  %t897 = extractvalue %T.L_Int %t895, 1
  %t898 = insertvalue %T.CList undef, ptr %t896, 0
  %t899 = insertvalue %T.CList %t898, i64 %t897, 1
  br label %cabi_list_merge350
cabi_list_merge350:
  %t900 = getelementptr %T.CList, ptr %t890, i64 %t891
  store %T.CList %t899, ptr %t900
  %t892 = add i64 %t891, 1
  br label %cabi_list_loop347
cabi_list_done349:
  call void @snake_free(ptr %t886)
  %t901 = insertvalue %T.CList undef, ptr %t890, 0
  %t902 = insertvalue %T.CList %t901, i64 %t887, 1
  ret %T.CList %t902
}
define %T.CList @wasm_nested_str_make() "wasm-export-name"="wasm_nested_str_make" {
entry:
  %t903 = call %T.L_L_Str @snake_fn_wasm_nested_str_make()
  %t904 = extractvalue %T.L_L_Str %t903, 0
  %t905 = extractvalue %T.L_L_Str %t903, 1
  %t906 = getelementptr %T.CList, ptr null, i64 %t905
  %t907 = ptrtoint ptr %t906 to i64
  %t908 = call ptr @snake_alloc(i64 %t907)
  br label %cabi_list_pre351
cabi_list_pre351:
  br label %cabi_list_loop352
cabi_list_loop352:
  %t909 = phi i64 [ 0, %cabi_list_pre351 ], [ %t910, %cabi_list_merge355 ]
  %t911 = icmp slt i64 %t909, %t905
  br i1 %t911, label %cabi_list_body353, label %cabi_list_done354
cabi_list_body353:
  %t912 = getelementptr %T.L_Str, ptr %t904, i64 %t909
  %t913 = load %T.L_Str, ptr %t912
  %t914 = extractvalue %T.L_Str %t913, 0
  %t915 = extractvalue %T.L_Str %t913, 1
  %t916 = getelementptr %T.CStr, ptr null, i64 %t915
  %t917 = ptrtoint ptr %t916 to i64
  %t918 = call ptr @snake_alloc(i64 %t917)
  br label %cabi_list_pre356
cabi_list_pre356:
  br label %cabi_list_loop357
cabi_list_loop357:
  %t919 = phi i64 [ 0, %cabi_list_pre356 ], [ %t920, %cabi_list_merge360 ]
  %t921 = icmp slt i64 %t919, %t915
  br i1 %t921, label %cabi_list_body358, label %cabi_list_done359
cabi_list_body358:
  %t922 = getelementptr %T.Str, ptr %t914, i64 %t919
  %t923 = load %T.Str, ptr %t922
  %t924 = extractvalue %T.Str %t923, 0
  %t925 = extractvalue %T.Str %t923, 1
  %t926 = extractvalue %T.Str %t923, 2
  br i1 %t926, label %cabi_str_owned361, label %cabi_str_clone362
cabi_str_owned361:
  br label %cabi_list_merge360
cabi_str_clone362:
  %t927 = call ptr @snake_str_clone(ptr %t924, i64 %t925)
  br label %cabi_list_merge360
cabi_list_merge360:
  %t928 = phi ptr [ %t924, %cabi_str_owned361 ], [ %t927, %cabi_str_clone362 ]
  %t929 = insertvalue %T.CStr undef, ptr %t928, 0
  %t930 = insertvalue %T.CStr %t929, i64 %t925, 1
  %t931 = getelementptr %T.CStr, ptr %t918, i64 %t919
  store %T.CStr %t930, ptr %t931
  %t920 = add i64 %t919, 1
  br label %cabi_list_loop357
cabi_list_done359:
  call void @snake_free(ptr %t914)
  %t932 = insertvalue %T.CList undef, ptr %t918, 0
  %t933 = insertvalue %T.CList %t932, i64 %t915, 1
  br label %cabi_list_merge355
cabi_list_merge355:
  %t934 = getelementptr %T.CList, ptr %t908, i64 %t909
  store %T.CList %t933, ptr %t934
  %t910 = add i64 %t909, 1
  br label %cabi_list_loop352
cabi_list_done354:
  call void @snake_free(ptr %t904)
  %t935 = insertvalue %T.CList undef, ptr %t908, 0
  %t936 = insertvalue %T.CList %t935, i64 %t905, 1
  ret %T.CList %t936
}
define %T.CStr @wasm_nested_str_join(%T.CList %arg0) "wasm-export-name"="wasm_nested_str_join" {
entry:
  %t937 = extractvalue %T.CList %arg0, 0
  %t938 = extractvalue %T.CList %arg0, 1
  %t939 = getelementptr %T.L_Str, ptr null, i64 %t938
  %t940 = ptrtoint ptr %t939 to i64
  %t941 = call ptr @snake_alloc(i64 %t940)
  br label %snake_list_pre363
snake_list_pre363:
  br label %snake_list_loop364
snake_list_loop364:
  %t942 = phi i64 [ 0, %snake_list_pre363 ], [ %t943, %snake_list_merge367 ]
  %t944 = icmp slt i64 %t942, %t938
  br i1 %t944, label %snake_list_body365, label %snake_list_done366
snake_list_body365:
  %t945 = getelementptr %T.CList, ptr %t937, i64 %t942
  %t946 = load %T.CList, ptr %t945
  %t947 = extractvalue %T.CList %t946, 0
  %t948 = extractvalue %T.CList %t946, 1
  %t949 = getelementptr %T.Str, ptr null, i64 %t948
  %t950 = ptrtoint ptr %t949 to i64
  %t951 = call ptr @snake_alloc(i64 %t950)
  br label %snake_list_pre368
snake_list_pre368:
  br label %snake_list_loop369
snake_list_loop369:
  %t952 = phi i64 [ 0, %snake_list_pre368 ], [ %t953, %snake_list_merge372 ]
  %t954 = icmp slt i64 %t952, %t948
  br i1 %t954, label %snake_list_body370, label %snake_list_done371
snake_list_body370:
  %t955 = getelementptr %T.CStr, ptr %t947, i64 %t952
  %t956 = load %T.CStr, ptr %t955
  %t957 = extractvalue %T.CStr %t956, 0
  %t958 = extractvalue %T.CStr %t956, 1
  %t959 = insertvalue %T.Str undef, ptr %t957, 0
  %t960 = insertvalue %T.Str %t959, i64 %t958, 1
  %t961 = insertvalue %T.Str %t960, i1 true, 2
  br label %snake_list_merge372
snake_list_merge372:
  %t962 = getelementptr %T.Str, ptr %t951, i64 %t952
  store %T.Str %t961, ptr %t962
  %t953 = add i64 %t952, 1
  br label %snake_list_loop369
snake_list_done371:
  call void @snake_free(ptr %t947)
  %t963 = insertvalue %T.L_Str undef, ptr %t951, 0
  %t964 = insertvalue %T.L_Str %t963, i64 %t948, 1
  br label %snake_list_merge367
snake_list_merge367:
  %t965 = getelementptr %T.L_Str, ptr %t941, i64 %t942
  store %T.L_Str %t964, ptr %t965
  %t943 = add i64 %t942, 1
  br label %snake_list_loop364
snake_list_done366:
  call void @snake_free(ptr %t937)
  %t966 = insertvalue %T.L_L_Str undef, ptr %t941, 0
  %t967 = insertvalue %T.L_L_Str %t966, i64 %t938, 1
  %t968 = call %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %t967)
  %t969 = extractvalue %T.Str %t968, 0
  %t970 = extractvalue %T.Str %t968, 1
  %t971 = extractvalue %T.Str %t968, 2
  br i1 %t971, label %export_owned373, label %export_clone374
export_owned373:
  br label %export_done375
export_clone374:
  %t972 = call ptr @snake_str_clone(ptr %t969, i64 %t970)
  br label %export_done375
export_done375:
  %t973 = phi ptr [ %t969, %export_owned373 ], [ %t972, %export_clone374 ]
  %t974 = insertvalue %T.CStr undef, ptr %t973, 0
  %t975 = insertvalue %T.CStr %t974, i64 %t970, 1
  ret %T.CStr %t975
}
define %T.COption @wasm_opt_inc(%T.COption %arg0) "wasm-export-name"="wasm_opt_inc" {
entry:
  %t976 = extractvalue %T.COption %arg0, 0
  %t977 = extractvalue %T.COption %arg0, 1
  %t978 = icmp eq i64 %t976, 0
  %t979 = select i1 %t978, i64 0, i64 1
  %t980 = select i1 %t978, i64 %t977, i64 0
  %t981 = insertvalue %T.P_O_Int_0 undef, i64 %t980, 0
  %t982 = insertvalue %T.O_Int undef, i64 %t979, 0
  %t983 = insertvalue %T.O_Int %t982, %T.P_O_Int_0 %t981, 1
  %t984 = call %T.O_Int @snake_fn_wasm_opt_inc(%T.O_Int %t983)
  %t985 = extractvalue %T.O_Int %t984, 0
  %t986 = extractvalue %T.O_Int %t984, 1
  %t987 = extractvalue %T.P_O_Int_0 %t986, 0
  %t988 = icmp eq i64 %t985, 0
  %t989 = select i1 %t988, i64 0, i64 1
  %t990 = select i1 %t988, i64 %t987, i64 0
  %t991 = insertvalue %T.COption undef, i64 %t989, 0
  %t992 = insertvalue %T.COption %t991, i64 %t990, 1
  ret %T.COption %t992
}
define %T.COption @wasm_opt_not(%T.COption %arg0) "wasm-export-name"="wasm_opt_not" {
entry:
  %t993 = extractvalue %T.COption %arg0, 0
  %t994 = extractvalue %T.COption %arg0, 1
  %t995 = icmp eq i64 %t993, 0
  %t996 = select i1 %t995, i64 0, i64 1
  %t997 = select i1 %t995, i64 %t994, i64 0
  %t998 = icmp ne i64 %t997, 0
  %t999 = insertvalue %T.P_O_Bool_0 undef, i1 %t998, 0
  %t1000 = insertvalue %T.O_Bool undef, i64 %t996, 0
  %t1001 = insertvalue %T.O_Bool %t1000, %T.P_O_Bool_0 %t999, 1
  %t1002 = call %T.O_Bool @snake_fn_wasm_opt_not(%T.O_Bool %t1001)
  %t1003 = extractvalue %T.O_Bool %t1002, 0
  %t1004 = extractvalue %T.O_Bool %t1002, 1
  %t1005 = extractvalue %T.P_O_Bool_0 %t1004, 0
  %t1006 = zext i1 %t1005 to i64
  %t1007 = icmp eq i64 %t1003, 0
  %t1008 = select i1 %t1007, i64 0, i64 1
  %t1009 = select i1 %t1007, i64 %t1006, i64 0
  %t1010 = insertvalue %T.COption undef, i64 %t1008, 0
  %t1011 = insertvalue %T.COption %t1010, i64 %t1009, 1
  ret %T.COption %t1011
}
define i64 @wasm_opt_str_len(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_len" {
entry:
  %t1012 = extractvalue %T.COptionStr %arg0, 0
  %t1013 = extractvalue %T.COptionStr %arg0, 1
  %t1014 = extractvalue %T.CStr %t1013, 0
  %t1015 = extractvalue %T.CStr %t1013, 1
  %t1016 = icmp eq i64 %t1012, 0
  %t1017 = select i1 %t1016, i64 0, i64 1
  %t1018 = select i1 %t1016, ptr %t1014, ptr null
  %t1019 = select i1 %t1016, i64 %t1015, i64 0
  %t1020 = insertvalue %T.Str undef, ptr %t1018, 0
  %t1021 = insertvalue %T.Str %t1020, i64 %t1019, 1
  %t1022 = insertvalue %T.Str %t1021, i1 %t1016, 2
  %t1023 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1022, 0
  %t1024 = insertvalue %T.O_Str undef, i64 %t1017, 0
  %t1025 = insertvalue %T.O_Str %t1024, %T.P_O_Str_0 %t1023, 1
  %t1026 = call i64 @snake_fn_wasm_opt_str_len(%T.O_Str %t1025)
  ret i64 %t1026
}
define %T.COptionStr @wasm_opt_str_wrap(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_wrap" {
entry:
  %t1027 = extractvalue %T.COptionStr %arg0, 0
  %t1028 = extractvalue %T.COptionStr %arg0, 1
  %t1029 = extractvalue %T.CStr %t1028, 0
  %t1030 = extractvalue %T.CStr %t1028, 1
  %t1031 = icmp eq i64 %t1027, 0
  %t1032 = select i1 %t1031, i64 0, i64 1
  %t1033 = select i1 %t1031, ptr %t1029, ptr null
  %t1034 = select i1 %t1031, i64 %t1030, i64 0
  %t1035 = insertvalue %T.Str undef, ptr %t1033, 0
  %t1036 = insertvalue %T.Str %t1035, i64 %t1034, 1
  %t1037 = insertvalue %T.Str %t1036, i1 %t1031, 2
  %t1038 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1037, 0
  %t1039 = insertvalue %T.O_Str undef, i64 %t1032, 0
  %t1040 = insertvalue %T.O_Str %t1039, %T.P_O_Str_0 %t1038, 1
  %t1041 = call %T.O_Str @snake_fn_wasm_opt_str_wrap(%T.O_Str %t1040)
  %t1042 = extractvalue %T.O_Str %t1041, 0
  %t1043 = extractvalue %T.O_Str %t1041, 1
  %t1044 = extractvalue %T.P_O_Str_0 %t1043, 0
  %t1045 = extractvalue %T.Str %t1044, 0
  %t1046 = extractvalue %T.Str %t1044, 1
  %t1047 = extractvalue %T.Str %t1044, 2
  %t1048 = icmp eq i64 %t1042, 0
  br i1 %t1048, label %cabi_optstr_some376, label %cabi_optstr_none377
cabi_optstr_some376:
  br i1 %t1047, label %cabi_optstr_owned378, label %cabi_optstr_clone379
cabi_optstr_owned378:
  br label %cabi_optstr_merge380
cabi_optstr_clone379:
  %t1049 = call ptr @snake_str_clone(ptr %t1045, i64 %t1046)
  br label %cabi_optstr_merge380
cabi_optstr_none377:
  br label %cabi_optstr_merge380
cabi_optstr_merge380:
  %t1050 = phi ptr [ %t1045, %cabi_optstr_owned378 ], [ %t1049, %cabi_optstr_clone379 ], [ null, %cabi_optstr_none377 ]
  %t1051 = select i1 %t1048, i64 %t1046, i64 0
  %t1052 = insertvalue %T.CStr undef, ptr %t1050, 0
  %t1053 = insertvalue %T.CStr %t1052, i64 %t1051, 1
  %t1054 = select i1 %t1048, i64 0, i64 1
  %t1055 = insertvalue %T.COptionStr undef, i64 %t1054, 0
  %t1056 = insertvalue %T.COptionStr %t1055, %T.CStr %t1053, 1
  ret %T.COptionStr %t1056
}
define %T.COptionStr @wasm_opt_str_lit() "wasm-export-name"="wasm_opt_str_lit" {
entry:
  %t1057 = call %T.O_Str @snake_fn_wasm_opt_str_lit()
  %t1058 = extractvalue %T.O_Str %t1057, 0
  %t1059 = extractvalue %T.O_Str %t1057, 1
  %t1060 = extractvalue %T.P_O_Str_0 %t1059, 0
  %t1061 = extractvalue %T.Str %t1060, 0
  %t1062 = extractvalue %T.Str %t1060, 1
  %t1063 = extractvalue %T.Str %t1060, 2
  %t1064 = icmp eq i64 %t1058, 0
  br i1 %t1064, label %cabi_optstr_some381, label %cabi_optstr_none382
cabi_optstr_some381:
  br i1 %t1063, label %cabi_optstr_owned383, label %cabi_optstr_clone384
cabi_optstr_owned383:
  br label %cabi_optstr_merge385
cabi_optstr_clone384:
  %t1065 = call ptr @snake_str_clone(ptr %t1061, i64 %t1062)
  br label %cabi_optstr_merge385
cabi_optstr_none382:
  br label %cabi_optstr_merge385
cabi_optstr_merge385:
  %t1066 = phi ptr [ %t1061, %cabi_optstr_owned383 ], [ %t1065, %cabi_optstr_clone384 ], [ null, %cabi_optstr_none382 ]
  %t1067 = select i1 %t1064, i64 %t1062, i64 0
  %t1068 = insertvalue %T.CStr undef, ptr %t1066, 0
  %t1069 = insertvalue %T.CStr %t1068, i64 %t1067, 1
  %t1070 = select i1 %t1064, i64 0, i64 1
  %t1071 = insertvalue %T.COptionStr undef, i64 %t1070, 0
  %t1072 = insertvalue %T.COptionStr %t1071, %T.CStr %t1069, 1
  ret %T.COptionStr %t1072
}
define i64 @wasm_opt_list_sum(%T.COptionList %arg0) "wasm-export-name"="wasm_opt_list_sum" {
entry:
  %t1073 = extractvalue %T.COptionList %arg0, 0
  %t1074 = extractvalue %T.COptionList %arg0, 1
  %t1075 = icmp eq i64 %t1073, 0
  br i1 %t1075, label %snake_optlist_some386, label %snake_optlist_none387
snake_optlist_some386:
  %t1076 = extractvalue %T.CList %t1074, 0
  %t1077 = extractvalue %T.CList %t1074, 1
  %t1078 = insertvalue %T.L_Int undef, ptr %t1076, 0
  %t1079 = insertvalue %T.L_Int %t1078, i64 %t1077, 1
  br label %snake_optlist_merge388
snake_optlist_none387:
  br label %snake_optlist_merge388
snake_optlist_merge388:
  %t1080 = phi %T.L_Int [ %t1079, %snake_optlist_some386 ], [ zeroinitializer, %snake_optlist_none387 ]
  %t1081 = select i1 %t1075, i64 0, i64 1
  %t1082 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1080, 0
  %t1083 = insertvalue %T.O_L_Int undef, i64 %t1081, 0
  %t1084 = insertvalue %T.O_L_Int %t1083, %T.P_O_L_Int_0 %t1082, 1
  %t1085 = call i64 @snake_fn_wasm_opt_list_sum(%T.O_L_Int %t1084)
  ret i64 %t1085
}
define %T.COptionList @wasm_opt_list_make() "wasm-export-name"="wasm_opt_list_make" {
entry:
  %t1086 = call %T.O_L_Int @snake_fn_wasm_opt_list_make()
  %t1087 = extractvalue %T.O_L_Int %t1086, 0
  %t1088 = extractvalue %T.O_L_Int %t1086, 1
  %t1089 = extractvalue %T.P_O_L_Int_0 %t1088, 0
  %t1090 = icmp eq i64 %t1087, 0
  br i1 %t1090, label %cabi_optlist_some389, label %cabi_optlist_none390
cabi_optlist_some389:
  %t1091 = extractvalue %T.L_Int %t1089, 0
  %t1092 = extractvalue %T.L_Int %t1089, 1
  %t1093 = insertvalue %T.CList undef, ptr %t1091, 0
  %t1094 = insertvalue %T.CList %t1093, i64 %t1092, 1
  br label %cabi_optlist_merge391
cabi_optlist_none390:
  %t1095 = insertvalue %T.CList undef, ptr null, 0
  %t1096 = insertvalue %T.CList %t1095, i64 0, 1
  br label %cabi_optlist_merge391
cabi_optlist_merge391:
  %t1097 = phi %T.CList [ %t1094, %cabi_optlist_some389 ], [ %t1096, %cabi_optlist_none390 ]
  %t1098 = select i1 %t1090, i64 0, i64 1
  %t1099 = insertvalue %T.COptionList undef, i64 %t1098, 0
  %t1100 = insertvalue %T.COptionList %t1099, %T.CList %t1097, 1
  ret %T.COptionList %t1100
}
define %T.COptionList @wasm_opt_list_none() "wasm-export-name"="wasm_opt_list_none" {
entry:
  %t1101 = call %T.O_L_Int @snake_fn_wasm_opt_list_none()
  %t1102 = extractvalue %T.O_L_Int %t1101, 0
  %t1103 = extractvalue %T.O_L_Int %t1101, 1
  %t1104 = extractvalue %T.P_O_L_Int_0 %t1103, 0
  %t1105 = icmp eq i64 %t1102, 0
  br i1 %t1105, label %cabi_optlist_some392, label %cabi_optlist_none393
cabi_optlist_some392:
  %t1106 = extractvalue %T.L_Int %t1104, 0
  %t1107 = extractvalue %T.L_Int %t1104, 1
  %t1108 = insertvalue %T.CList undef, ptr %t1106, 0
  %t1109 = insertvalue %T.CList %t1108, i64 %t1107, 1
  br label %cabi_optlist_merge394
cabi_optlist_none393:
  %t1110 = insertvalue %T.CList undef, ptr null, 0
  %t1111 = insertvalue %T.CList %t1110, i64 0, 1
  br label %cabi_optlist_merge394
cabi_optlist_merge394:
  %t1112 = phi %T.CList [ %t1109, %cabi_optlist_some392 ], [ %t1111, %cabi_optlist_none393 ]
  %t1113 = select i1 %t1105, i64 0, i64 1
  %t1114 = insertvalue %T.COptionList undef, i64 %t1113, 0
  %t1115 = insertvalue %T.COptionList %t1114, %T.CList %t1112, 1
  ret %T.COptionList %t1115
}
define i64 @wasm_opt_str_list_len(%T.COptionList %arg0) "wasm-export-name"="wasm_opt_str_list_len" {
entry:
  %t1116 = extractvalue %T.COptionList %arg0, 0
  %t1117 = extractvalue %T.COptionList %arg0, 1
  %t1118 = icmp eq i64 %t1116, 0
  br i1 %t1118, label %snake_optlist_some395, label %snake_optlist_none396
snake_optlist_some395:
  %t1119 = extractvalue %T.CList %t1117, 0
  %t1120 = extractvalue %T.CList %t1117, 1
  %t1121 = getelementptr %T.Str, ptr null, i64 %t1120
  %t1122 = ptrtoint ptr %t1121 to i64
  %t1123 = call ptr @snake_alloc(i64 %t1122)
  br label %snake_list_pre398
snake_list_pre398:
  br label %snake_list_loop399
snake_list_loop399:
  %t1124 = phi i64 [ 0, %snake_list_pre398 ], [ %t1125, %snake_list_merge402 ]
  %t1126 = icmp slt i64 %t1124, %t1120
  br i1 %t1126, label %snake_list_body400, label %snake_list_done401
snake_list_body400:
  %t1127 = getelementptr %T.CStr, ptr %t1119, i64 %t1124
  %t1128 = load %T.CStr, ptr %t1127
  %t1129 = extractvalue %T.CStr %t1128, 0
  %t1130 = extractvalue %T.CStr %t1128, 1
  %t1131 = insertvalue %T.Str undef, ptr %t1129, 0
  %t1132 = insertvalue %T.Str %t1131, i64 %t1130, 1
  %t1133 = insertvalue %T.Str %t1132, i1 true, 2
  br label %snake_list_merge402
snake_list_merge402:
  %t1134 = getelementptr %T.Str, ptr %t1123, i64 %t1124
  store %T.Str %t1133, ptr %t1134
  %t1125 = add i64 %t1124, 1
  br label %snake_list_loop399
snake_list_done401:
  call void @snake_free(ptr %t1119)
  %t1135 = insertvalue %T.L_Str undef, ptr %t1123, 0
  %t1136 = insertvalue %T.L_Str %t1135, i64 %t1120, 1
  br label %snake_optlist_merge397
snake_optlist_none396:
  br label %snake_optlist_merge397
snake_optlist_merge397:
  %t1137 = phi %T.L_Str [ %t1136, %snake_list_done401 ], [ zeroinitializer, %snake_optlist_none396 ]
  %t1138 = select i1 %t1118, i64 0, i64 1
  %t1139 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %t1137, 0
  %t1140 = insertvalue %T.O_L_Str undef, i64 %t1138, 0
  %t1141 = insertvalue %T.O_L_Str %t1140, %T.P_O_L_Str_0 %t1139, 1
  %t1142 = call i64 @snake_fn_wasm_opt_str_list_len(%T.O_L_Str %t1141)
  ret i64 %t1142
}
