; ModuleID = 'snake'
source_filename = "snake"

target triple = "wasm32-unknown-unknown"

%T.Str = type { ptr, i64, i1 }
%T.CStr = type { ptr, i64 }
%T.CList = type { ptr, i64 }
%T.COption = type { i64, i64 }
%T.COptionStr = type { i64, %T.CStr }
%T.COptionList = type { i64, %T.CList }
%T.CResult = type { i64, i64 }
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
%T.P_R_Bool_Bool_0 = type { i1 }
%T.P_R_Bool_Bool_1 = type { i1 }
%T.R_Bool_Bool = type { i64, %T.P_R_Bool_Bool_0, %T.P_R_Bool_Bool_1 }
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
@.trap.22 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:136:25: runtime error: integer overflow in `+`", align 1
@.trap.23 = private unnamed_addr constant [71 x i8] c"tests/wasm/library.snake:143:25: runtime error: integer overflow in `*`", align 1

@llvm.used = appending global [29 x ptr] [ptr @wasm_add, ptr @wasm_flag, ptr @wasm_greet, ptr @wasm_lit, ptr @wasm_eq, ptr @wasm_overflow, ptr @wasm_sum, ptr @wasm_twice, ptr @wasm_count_true, ptr @wasm_invert, ptr @wasm_join_strs, ptr @wasm_echo_strs, ptr @wasm_make_strs, ptr @wasm_nested_sum, ptr @wasm_nested_make, ptr @wasm_nested_str_make, ptr @wasm_nested_str_join, ptr @wasm_opt_inc, ptr @wasm_opt_not, ptr @wasm_opt_str_len, ptr @wasm_opt_str_wrap, ptr @wasm_opt_str_lit, ptr @wasm_opt_list_sum, ptr @wasm_opt_list_make, ptr @wasm_opt_list_none, ptr @wasm_opt_str_list_len, ptr @wasm_result_inc, ptr @wasm_result_mixed, ptr @wasm_result_bool], section "llvm.metadata"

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
define internal %T.R_Int_Int @snake_fn_wasm_result_inc(%T.R_Int_Int %arg0) {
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
  %t713 = load %T.R_Int_Int, ptr %l0
  store %T.R_Int_Int %t713, ptr %l3
  %t714 = load %T.R_Int_Int, ptr %l3
  %t715 = extractvalue %T.R_Int_Int %t714, 0
  %t716 = icmp eq i64 %t715, 0
  br i1 %t716, label %match_arm309, label %match_next310
match_arm309:
  %t717 = extractvalue %T.R_Int_Int %t714, 1
  %t718 = extractvalue %T.P_R_Int_Int_0 %t717, 0
  store i64 %t718, ptr %l1
  %t719 = load i64, ptr %l1
  %t720 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t719, i64 1)
  %t721 = extractvalue { i64, i1 } %t720, 0
  %t722 = extractvalue { i64, i1 } %t720, 1
  br i1 %t722, label %trap311, label %ok312
trap311:
  call void @snake_abort(ptr @.trap.22, i64 71)
  unreachable
ok312:
  store i64 %t721, ptr %l4
  %t723 = load i64, ptr %l4
  %t724 = insertvalue %T.P_R_Int_Int_0 undef, i64 %t723, 0
  %t725 = insertvalue %T.R_Int_Int undef, i64 0, 0
  %t726 = insertvalue %T.R_Int_Int %t725, %T.P_R_Int_Int_0 %t724, 1
  store %T.R_Int_Int %t726, ptr %l5
  %t727 = load %T.R_Int_Int, ptr %l5
  store %T.R_Int_Int %t727, ptr %l6
  %t728 = load %T.R_Int_Int, ptr %l6
  ret %T.R_Int_Int %t728
match_next310:
  br label %match_arm313
match_arm313:
  %t729 = extractvalue %T.R_Int_Int %t714, 2
  %t730 = extractvalue %T.P_R_Int_Int_1 %t729, 0
  store i64 %t730, ptr %l2
  %t731 = load i64, ptr %l2
  %t732 = insertvalue %T.P_R_Int_Int_1 undef, i64 %t731, 0
  %t733 = insertvalue %T.R_Int_Int undef, i64 1, 0
  %t734 = insertvalue %T.R_Int_Int %t733, %T.P_R_Int_Int_1 %t732, 2
  store %T.R_Int_Int %t734, ptr %l7
  %t735 = load %T.R_Int_Int, ptr %l7
  store %T.R_Int_Int %t735, ptr %l8
  %t736 = load %T.R_Int_Int, ptr %l8
  ret %T.R_Int_Int %t736
}
define internal %T.R_Int_Bool @snake_fn_wasm_result_mixed(%T.R_Int_Bool %arg0) {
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
  %t737 = load %T.R_Int_Bool, ptr %l0
  store %T.R_Int_Bool %t737, ptr %l3
  %t738 = load %T.R_Int_Bool, ptr %l3
  %t739 = extractvalue %T.R_Int_Bool %t738, 0
  %t740 = icmp eq i64 %t739, 0
  br i1 %t740, label %match_arm315, label %match_next316
match_arm315:
  %t741 = extractvalue %T.R_Int_Bool %t738, 1
  %t742 = extractvalue %T.P_R_Int_Bool_0 %t741, 0
  store i64 %t742, ptr %l1
  %t743 = load i64, ptr %l1
  %t744 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t743, i64 2)
  %t745 = extractvalue { i64, i1 } %t744, 0
  %t746 = extractvalue { i64, i1 } %t744, 1
  br i1 %t746, label %trap317, label %ok318
trap317:
  call void @snake_abort(ptr @.trap.23, i64 71)
  unreachable
ok318:
  store i64 %t745, ptr %l4
  %t747 = load i64, ptr %l4
  %t748 = insertvalue %T.P_R_Int_Bool_0 undef, i64 %t747, 0
  %t749 = insertvalue %T.R_Int_Bool undef, i64 0, 0
  %t750 = insertvalue %T.R_Int_Bool %t749, %T.P_R_Int_Bool_0 %t748, 1
  store %T.R_Int_Bool %t750, ptr %l5
  %t751 = load %T.R_Int_Bool, ptr %l5
  store %T.R_Int_Bool %t751, ptr %l6
  %t752 = load %T.R_Int_Bool, ptr %l6
  ret %T.R_Int_Bool %t752
match_next316:
  br label %match_arm319
match_arm319:
  %t753 = extractvalue %T.R_Int_Bool %t738, 2
  %t754 = extractvalue %T.P_R_Int_Bool_1 %t753, 0
  store i1 %t754, ptr %l2
  %t755 = load i1, ptr %l2
  %t756 = xor i1 %t755, true
  store i1 %t756, ptr %l7
  %t757 = load i1, ptr %l7
  %t758 = insertvalue %T.P_R_Int_Bool_1 undef, i1 %t757, 0
  %t759 = insertvalue %T.R_Int_Bool undef, i64 1, 0
  %t760 = insertvalue %T.R_Int_Bool %t759, %T.P_R_Int_Bool_1 %t758, 2
  store %T.R_Int_Bool %t760, ptr %l8
  %t761 = load %T.R_Int_Bool, ptr %l8
  store %T.R_Int_Bool %t761, ptr %l9
  %t762 = load %T.R_Int_Bool, ptr %l9
  ret %T.R_Int_Bool %t762
}
define internal %T.R_Bool_Bool @snake_fn_wasm_result_bool(%T.R_Bool_Bool %arg0) {
entry:
  %l0 = alloca %T.R_Bool_Bool
  %l1 = alloca i1
  %l2 = alloca i1
  %l3 = alloca %T.R_Bool_Bool
  %l4 = alloca i1
  %l5 = alloca %T.R_Bool_Bool
  %l6 = alloca %T.R_Bool_Bool
  %l7 = alloca %T.R_Bool_Bool
  %l8 = alloca %T.R_Bool_Bool
  store %T.R_Bool_Bool %arg0, ptr %l0
  %t763 = load %T.R_Bool_Bool, ptr %l0
  store %T.R_Bool_Bool %t763, ptr %l3
  %t764 = load %T.R_Bool_Bool, ptr %l3
  %t765 = extractvalue %T.R_Bool_Bool %t764, 0
  %t766 = icmp eq i64 %t765, 0
  br i1 %t766, label %match_arm321, label %match_next322
match_arm321:
  %t767 = extractvalue %T.R_Bool_Bool %t764, 1
  %t768 = extractvalue %T.P_R_Bool_Bool_0 %t767, 0
  store i1 %t768, ptr %l1
  %t769 = load i1, ptr %l1
  %t770 = xor i1 %t769, true
  store i1 %t770, ptr %l4
  %t771 = load i1, ptr %l4
  %t772 = insertvalue %T.P_R_Bool_Bool_0 undef, i1 %t771, 0
  %t773 = insertvalue %T.R_Bool_Bool undef, i64 0, 0
  %t774 = insertvalue %T.R_Bool_Bool %t773, %T.P_R_Bool_Bool_0 %t772, 1
  store %T.R_Bool_Bool %t774, ptr %l5
  %t775 = load %T.R_Bool_Bool, ptr %l5
  store %T.R_Bool_Bool %t775, ptr %l6
  %t776 = load %T.R_Bool_Bool, ptr %l6
  ret %T.R_Bool_Bool %t776
match_next322:
  br label %match_arm323
match_arm323:
  %t777 = extractvalue %T.R_Bool_Bool %t764, 2
  %t778 = extractvalue %T.P_R_Bool_Bool_1 %t777, 0
  store i1 %t778, ptr %l2
  %t779 = load i1, ptr %l2
  %t780 = insertvalue %T.P_R_Bool_Bool_1 undef, i1 %t779, 0
  %t781 = insertvalue %T.R_Bool_Bool undef, i64 1, 0
  %t782 = insertvalue %T.R_Bool_Bool %t781, %T.P_R_Bool_Bool_1 %t780, 2
  store %T.R_Bool_Bool %t782, ptr %l7
  %t783 = load %T.R_Bool_Bool, ptr %l7
  store %T.R_Bool_Bool %t783, ptr %l8
  %t784 = load %T.R_Bool_Bool, ptr %l8
  ret %T.R_Bool_Bool %t784
}
define internal void @snake_fn_main() {
entry:
  ret void
}
define i64 @wasm_add(i64 %arg0, i64 %arg1) "wasm-export-name"="wasm_add" {
entry:
  %t785 = call i64 @snake_fn_wasm_add(i64 %arg0, i64 %arg1)
  ret i64 %t785
}
define zeroext i1 @wasm_flag(i1 zeroext %arg0) "wasm-export-name"="wasm_flag" {
entry:
  %t786 = call zeroext i1 @snake_fn_wasm_flag(i1 %arg0)
  ret i1 %t786
}
define %T.CStr @wasm_greet(%T.CStr %arg0) "wasm-export-name"="wasm_greet" {
entry:
  %t787 = extractvalue %T.CStr %arg0, 0
  %t788 = extractvalue %T.CStr %arg0, 1
  %t789 = insertvalue %T.Str undef, ptr %t787, 0
  %t790 = insertvalue %T.Str %t789, i64 %t788, 1
  %t791 = insertvalue %T.Str %t790, i1 false, 2
  %t792 = call %T.Str @snake_fn_wasm_greet(%T.Str %t791)
  %t793 = extractvalue %T.Str %t792, 0
  %t794 = extractvalue %T.Str %t792, 1
  %t795 = extractvalue %T.Str %t792, 2
  br i1 %t795, label %export_owned324, label %export_clone325
export_owned324:
  br label %export_done326
export_clone325:
  %t796 = call ptr @snake_str_clone(ptr %t793, i64 %t794)
  br label %export_done326
export_done326:
  %t797 = phi ptr [ %t793, %export_owned324 ], [ %t796, %export_clone325 ]
  %t798 = insertvalue %T.CStr undef, ptr %t797, 0
  %t799 = insertvalue %T.CStr %t798, i64 %t794, 1
  ret %T.CStr %t799
}
define %T.CStr @wasm_lit() "wasm-export-name"="wasm_lit" {
entry:
  %t800 = call %T.Str @snake_fn_wasm_lit()
  %t801 = extractvalue %T.Str %t800, 0
  %t802 = extractvalue %T.Str %t800, 1
  %t803 = extractvalue %T.Str %t800, 2
  br i1 %t803, label %export_owned327, label %export_clone328
export_owned327:
  br label %export_done329
export_clone328:
  %t804 = call ptr @snake_str_clone(ptr %t801, i64 %t802)
  br label %export_done329
export_done329:
  %t805 = phi ptr [ %t801, %export_owned327 ], [ %t804, %export_clone328 ]
  %t806 = insertvalue %T.CStr undef, ptr %t805, 0
  %t807 = insertvalue %T.CStr %t806, i64 %t802, 1
  ret %T.CStr %t807
}
define zeroext i1 @wasm_eq(%T.CStr %arg0, %T.CStr %arg1) "wasm-export-name"="wasm_eq" {
entry:
  %t808 = extractvalue %T.CStr %arg0, 0
  %t809 = extractvalue %T.CStr %arg0, 1
  %t810 = insertvalue %T.Str undef, ptr %t808, 0
  %t811 = insertvalue %T.Str %t810, i64 %t809, 1
  %t812 = insertvalue %T.Str %t811, i1 false, 2
  %t813 = extractvalue %T.CStr %arg1, 0
  %t814 = extractvalue %T.CStr %arg1, 1
  %t815 = insertvalue %T.Str undef, ptr %t813, 0
  %t816 = insertvalue %T.Str %t815, i64 %t814, 1
  %t817 = insertvalue %T.Str %t816, i1 false, 2
  %t818 = call zeroext i1 @snake_fn_wasm_eq(%T.Str %t812, %T.Str %t817)
  ret i1 %t818
}
define i64 @wasm_overflow(i64 %arg0) "wasm-export-name"="wasm_overflow" {
entry:
  %t819 = call i64 @snake_fn_wasm_overflow(i64 %arg0)
  ret i64 %t819
}
define i64 @wasm_sum(%T.CList %arg0) "wasm-export-name"="wasm_sum" {
entry:
  %t820 = extractvalue %T.CList %arg0, 0
  %t821 = extractvalue %T.CList %arg0, 1
  %t822 = insertvalue %T.L_Int undef, ptr %t820, 0
  %t823 = insertvalue %T.L_Int %t822, i64 %t821, 1
  %t824 = call i64 @snake_fn_wasm_sum(%T.L_Int %t823)
  ret i64 %t824
}
define %T.CList @wasm_twice(%T.CList %arg0) "wasm-export-name"="wasm_twice" {
entry:
  %t825 = extractvalue %T.CList %arg0, 0
  %t826 = extractvalue %T.CList %arg0, 1
  %t827 = insertvalue %T.L_Int undef, ptr %t825, 0
  %t828 = insertvalue %T.L_Int %t827, i64 %t826, 1
  %t829 = call %T.L_Int @snake_fn_wasm_twice(%T.L_Int %t828)
  %t830 = extractvalue %T.L_Int %t829, 0
  %t831 = extractvalue %T.L_Int %t829, 1
  %t832 = insertvalue %T.CList undef, ptr %t830, 0
  %t833 = insertvalue %T.CList %t832, i64 %t831, 1
  ret %T.CList %t833
}
define i64 @wasm_count_true(%T.CList %arg0) "wasm-export-name"="wasm_count_true" {
entry:
  %t834 = extractvalue %T.CList %arg0, 0
  %t835 = extractvalue %T.CList %arg0, 1
  %t836 = insertvalue %T.L_Bool undef, ptr %t834, 0
  %t837 = insertvalue %T.L_Bool %t836, i64 %t835, 1
  %t838 = call i64 @snake_fn_wasm_count_true(%T.L_Bool %t837)
  ret i64 %t838
}
define %T.CList @wasm_invert(%T.CList %arg0) "wasm-export-name"="wasm_invert" {
entry:
  %t839 = extractvalue %T.CList %arg0, 0
  %t840 = extractvalue %T.CList %arg0, 1
  %t841 = insertvalue %T.L_Bool undef, ptr %t839, 0
  %t842 = insertvalue %T.L_Bool %t841, i64 %t840, 1
  %t843 = call %T.L_Bool @snake_fn_wasm_invert(%T.L_Bool %t842)
  %t844 = extractvalue %T.L_Bool %t843, 0
  %t845 = extractvalue %T.L_Bool %t843, 1
  %t846 = insertvalue %T.CList undef, ptr %t844, 0
  %t847 = insertvalue %T.CList %t846, i64 %t845, 1
  ret %T.CList %t847
}
define %T.CStr @wasm_join_strs(%T.CList %arg0) "wasm-export-name"="wasm_join_strs" {
entry:
  %t848 = extractvalue %T.CList %arg0, 0
  %t849 = extractvalue %T.CList %arg0, 1
  %t850 = getelementptr %T.Str, ptr null, i64 %t849
  %t851 = ptrtoint ptr %t850 to i64
  %t852 = call ptr @snake_alloc(i64 %t851)
  br label %snake_list_pre330
snake_list_pre330:
  br label %snake_list_loop331
snake_list_loop331:
  %t853 = phi i64 [ 0, %snake_list_pre330 ], [ %t854, %snake_list_merge334 ]
  %t855 = icmp slt i64 %t853, %t849
  br i1 %t855, label %snake_list_body332, label %snake_list_done333
snake_list_body332:
  %t856 = getelementptr %T.CStr, ptr %t848, i64 %t853
  %t857 = load %T.CStr, ptr %t856
  %t858 = extractvalue %T.CStr %t857, 0
  %t859 = extractvalue %T.CStr %t857, 1
  %t860 = insertvalue %T.Str undef, ptr %t858, 0
  %t861 = insertvalue %T.Str %t860, i64 %t859, 1
  %t862 = insertvalue %T.Str %t861, i1 true, 2
  br label %snake_list_merge334
snake_list_merge334:
  %t863 = getelementptr %T.Str, ptr %t852, i64 %t853
  store %T.Str %t862, ptr %t863
  %t854 = add i64 %t853, 1
  br label %snake_list_loop331
snake_list_done333:
  call void @snake_free(ptr %t848)
  %t864 = insertvalue %T.L_Str undef, ptr %t852, 0
  %t865 = insertvalue %T.L_Str %t864, i64 %t849, 1
  %t866 = call %T.Str @snake_fn_wasm_join_strs(%T.L_Str %t865)
  %t867 = extractvalue %T.Str %t866, 0
  %t868 = extractvalue %T.Str %t866, 1
  %t869 = extractvalue %T.Str %t866, 2
  br i1 %t869, label %export_owned335, label %export_clone336
export_owned335:
  br label %export_done337
export_clone336:
  %t870 = call ptr @snake_str_clone(ptr %t867, i64 %t868)
  br label %export_done337
export_done337:
  %t871 = phi ptr [ %t867, %export_owned335 ], [ %t870, %export_clone336 ]
  %t872 = insertvalue %T.CStr undef, ptr %t871, 0
  %t873 = insertvalue %T.CStr %t872, i64 %t868, 1
  ret %T.CStr %t873
}
define %T.CList @wasm_echo_strs(%T.CList %arg0) "wasm-export-name"="wasm_echo_strs" {
entry:
  %t874 = extractvalue %T.CList %arg0, 0
  %t875 = extractvalue %T.CList %arg0, 1
  %t876 = getelementptr %T.Str, ptr null, i64 %t875
  %t877 = ptrtoint ptr %t876 to i64
  %t878 = call ptr @snake_alloc(i64 %t877)
  br label %snake_list_pre338
snake_list_pre338:
  br label %snake_list_loop339
snake_list_loop339:
  %t879 = phi i64 [ 0, %snake_list_pre338 ], [ %t880, %snake_list_merge342 ]
  %t881 = icmp slt i64 %t879, %t875
  br i1 %t881, label %snake_list_body340, label %snake_list_done341
snake_list_body340:
  %t882 = getelementptr %T.CStr, ptr %t874, i64 %t879
  %t883 = load %T.CStr, ptr %t882
  %t884 = extractvalue %T.CStr %t883, 0
  %t885 = extractvalue %T.CStr %t883, 1
  %t886 = insertvalue %T.Str undef, ptr %t884, 0
  %t887 = insertvalue %T.Str %t886, i64 %t885, 1
  %t888 = insertvalue %T.Str %t887, i1 true, 2
  br label %snake_list_merge342
snake_list_merge342:
  %t889 = getelementptr %T.Str, ptr %t878, i64 %t879
  store %T.Str %t888, ptr %t889
  %t880 = add i64 %t879, 1
  br label %snake_list_loop339
snake_list_done341:
  call void @snake_free(ptr %t874)
  %t890 = insertvalue %T.L_Str undef, ptr %t878, 0
  %t891 = insertvalue %T.L_Str %t890, i64 %t875, 1
  %t892 = call %T.L_Str @snake_fn_wasm_echo_strs(%T.L_Str %t891)
  %t893 = extractvalue %T.L_Str %t892, 0
  %t894 = extractvalue %T.L_Str %t892, 1
  %t895 = getelementptr %T.CStr, ptr null, i64 %t894
  %t896 = ptrtoint ptr %t895 to i64
  %t897 = call ptr @snake_alloc(i64 %t896)
  br label %cabi_list_pre343
cabi_list_pre343:
  br label %cabi_list_loop344
cabi_list_loop344:
  %t898 = phi i64 [ 0, %cabi_list_pre343 ], [ %t899, %cabi_list_merge347 ]
  %t900 = icmp slt i64 %t898, %t894
  br i1 %t900, label %cabi_list_body345, label %cabi_list_done346
cabi_list_body345:
  %t901 = getelementptr %T.Str, ptr %t893, i64 %t898
  %t902 = load %T.Str, ptr %t901
  %t903 = extractvalue %T.Str %t902, 0
  %t904 = extractvalue %T.Str %t902, 1
  %t905 = extractvalue %T.Str %t902, 2
  br i1 %t905, label %cabi_str_owned348, label %cabi_str_clone349
cabi_str_owned348:
  br label %cabi_list_merge347
cabi_str_clone349:
  %t906 = call ptr @snake_str_clone(ptr %t903, i64 %t904)
  br label %cabi_list_merge347
cabi_list_merge347:
  %t907 = phi ptr [ %t903, %cabi_str_owned348 ], [ %t906, %cabi_str_clone349 ]
  %t908 = insertvalue %T.CStr undef, ptr %t907, 0
  %t909 = insertvalue %T.CStr %t908, i64 %t904, 1
  %t910 = getelementptr %T.CStr, ptr %t897, i64 %t898
  store %T.CStr %t909, ptr %t910
  %t899 = add i64 %t898, 1
  br label %cabi_list_loop344
cabi_list_done346:
  call void @snake_free(ptr %t893)
  %t911 = insertvalue %T.CList undef, ptr %t897, 0
  %t912 = insertvalue %T.CList %t911, i64 %t894, 1
  ret %T.CList %t912
}
define %T.CList @wasm_make_strs(%T.CStr %arg0) "wasm-export-name"="wasm_make_strs" {
entry:
  %t913 = extractvalue %T.CStr %arg0, 0
  %t914 = extractvalue %T.CStr %arg0, 1
  %t915 = insertvalue %T.Str undef, ptr %t913, 0
  %t916 = insertvalue %T.Str %t915, i64 %t914, 1
  %t917 = insertvalue %T.Str %t916, i1 false, 2
  %t918 = call %T.L_Str @snake_fn_wasm_make_strs(%T.Str %t917)
  %t919 = extractvalue %T.L_Str %t918, 0
  %t920 = extractvalue %T.L_Str %t918, 1
  %t921 = getelementptr %T.CStr, ptr null, i64 %t920
  %t922 = ptrtoint ptr %t921 to i64
  %t923 = call ptr @snake_alloc(i64 %t922)
  br label %cabi_list_pre350
cabi_list_pre350:
  br label %cabi_list_loop351
cabi_list_loop351:
  %t924 = phi i64 [ 0, %cabi_list_pre350 ], [ %t925, %cabi_list_merge354 ]
  %t926 = icmp slt i64 %t924, %t920
  br i1 %t926, label %cabi_list_body352, label %cabi_list_done353
cabi_list_body352:
  %t927 = getelementptr %T.Str, ptr %t919, i64 %t924
  %t928 = load %T.Str, ptr %t927
  %t929 = extractvalue %T.Str %t928, 0
  %t930 = extractvalue %T.Str %t928, 1
  %t931 = extractvalue %T.Str %t928, 2
  br i1 %t931, label %cabi_str_owned355, label %cabi_str_clone356
cabi_str_owned355:
  br label %cabi_list_merge354
cabi_str_clone356:
  %t932 = call ptr @snake_str_clone(ptr %t929, i64 %t930)
  br label %cabi_list_merge354
cabi_list_merge354:
  %t933 = phi ptr [ %t929, %cabi_str_owned355 ], [ %t932, %cabi_str_clone356 ]
  %t934 = insertvalue %T.CStr undef, ptr %t933, 0
  %t935 = insertvalue %T.CStr %t934, i64 %t930, 1
  %t936 = getelementptr %T.CStr, ptr %t923, i64 %t924
  store %T.CStr %t935, ptr %t936
  %t925 = add i64 %t924, 1
  br label %cabi_list_loop351
cabi_list_done353:
  call void @snake_free(ptr %t919)
  %t937 = insertvalue %T.CList undef, ptr %t923, 0
  %t938 = insertvalue %T.CList %t937, i64 %t920, 1
  ret %T.CList %t938
}
define i64 @wasm_nested_sum(%T.CList %arg0) "wasm-export-name"="wasm_nested_sum" {
entry:
  %t939 = extractvalue %T.CList %arg0, 0
  %t940 = extractvalue %T.CList %arg0, 1
  %t941 = getelementptr %T.L_Int, ptr null, i64 %t940
  %t942 = ptrtoint ptr %t941 to i64
  %t943 = call ptr @snake_alloc(i64 %t942)
  br label %snake_list_pre357
snake_list_pre357:
  br label %snake_list_loop358
snake_list_loop358:
  %t944 = phi i64 [ 0, %snake_list_pre357 ], [ %t945, %snake_list_merge361 ]
  %t946 = icmp slt i64 %t944, %t940
  br i1 %t946, label %snake_list_body359, label %snake_list_done360
snake_list_body359:
  %t947 = getelementptr %T.CList, ptr %t939, i64 %t944
  %t948 = load %T.CList, ptr %t947
  %t949 = extractvalue %T.CList %t948, 0
  %t950 = extractvalue %T.CList %t948, 1
  %t951 = insertvalue %T.L_Int undef, ptr %t949, 0
  %t952 = insertvalue %T.L_Int %t951, i64 %t950, 1
  br label %snake_list_merge361
snake_list_merge361:
  %t953 = getelementptr %T.L_Int, ptr %t943, i64 %t944
  store %T.L_Int %t952, ptr %t953
  %t945 = add i64 %t944, 1
  br label %snake_list_loop358
snake_list_done360:
  call void @snake_free(ptr %t939)
  %t954 = insertvalue %T.L_L_Int undef, ptr %t943, 0
  %t955 = insertvalue %T.L_L_Int %t954, i64 %t940, 1
  %t956 = call i64 @snake_fn_wasm_nested_sum(%T.L_L_Int %t955)
  ret i64 %t956
}
define %T.CList @wasm_nested_make() "wasm-export-name"="wasm_nested_make" {
entry:
  %t957 = call %T.L_L_Int @snake_fn_wasm_nested_make()
  %t958 = extractvalue %T.L_L_Int %t957, 0
  %t959 = extractvalue %T.L_L_Int %t957, 1
  %t960 = getelementptr %T.CList, ptr null, i64 %t959
  %t961 = ptrtoint ptr %t960 to i64
  %t962 = call ptr @snake_alloc(i64 %t961)
  br label %cabi_list_pre362
cabi_list_pre362:
  br label %cabi_list_loop363
cabi_list_loop363:
  %t963 = phi i64 [ 0, %cabi_list_pre362 ], [ %t964, %cabi_list_merge366 ]
  %t965 = icmp slt i64 %t963, %t959
  br i1 %t965, label %cabi_list_body364, label %cabi_list_done365
cabi_list_body364:
  %t966 = getelementptr %T.L_Int, ptr %t958, i64 %t963
  %t967 = load %T.L_Int, ptr %t966
  %t968 = extractvalue %T.L_Int %t967, 0
  %t969 = extractvalue %T.L_Int %t967, 1
  %t970 = insertvalue %T.CList undef, ptr %t968, 0
  %t971 = insertvalue %T.CList %t970, i64 %t969, 1
  br label %cabi_list_merge366
cabi_list_merge366:
  %t972 = getelementptr %T.CList, ptr %t962, i64 %t963
  store %T.CList %t971, ptr %t972
  %t964 = add i64 %t963, 1
  br label %cabi_list_loop363
cabi_list_done365:
  call void @snake_free(ptr %t958)
  %t973 = insertvalue %T.CList undef, ptr %t962, 0
  %t974 = insertvalue %T.CList %t973, i64 %t959, 1
  ret %T.CList %t974
}
define %T.CList @wasm_nested_str_make() "wasm-export-name"="wasm_nested_str_make" {
entry:
  %t975 = call %T.L_L_Str @snake_fn_wasm_nested_str_make()
  %t976 = extractvalue %T.L_L_Str %t975, 0
  %t977 = extractvalue %T.L_L_Str %t975, 1
  %t978 = getelementptr %T.CList, ptr null, i64 %t977
  %t979 = ptrtoint ptr %t978 to i64
  %t980 = call ptr @snake_alloc(i64 %t979)
  br label %cabi_list_pre367
cabi_list_pre367:
  br label %cabi_list_loop368
cabi_list_loop368:
  %t981 = phi i64 [ 0, %cabi_list_pre367 ], [ %t982, %cabi_list_merge371 ]
  %t983 = icmp slt i64 %t981, %t977
  br i1 %t983, label %cabi_list_body369, label %cabi_list_done370
cabi_list_body369:
  %t984 = getelementptr %T.L_Str, ptr %t976, i64 %t981
  %t985 = load %T.L_Str, ptr %t984
  %t986 = extractvalue %T.L_Str %t985, 0
  %t987 = extractvalue %T.L_Str %t985, 1
  %t988 = getelementptr %T.CStr, ptr null, i64 %t987
  %t989 = ptrtoint ptr %t988 to i64
  %t990 = call ptr @snake_alloc(i64 %t989)
  br label %cabi_list_pre372
cabi_list_pre372:
  br label %cabi_list_loop373
cabi_list_loop373:
  %t991 = phi i64 [ 0, %cabi_list_pre372 ], [ %t992, %cabi_list_merge376 ]
  %t993 = icmp slt i64 %t991, %t987
  br i1 %t993, label %cabi_list_body374, label %cabi_list_done375
cabi_list_body374:
  %t994 = getelementptr %T.Str, ptr %t986, i64 %t991
  %t995 = load %T.Str, ptr %t994
  %t996 = extractvalue %T.Str %t995, 0
  %t997 = extractvalue %T.Str %t995, 1
  %t998 = extractvalue %T.Str %t995, 2
  br i1 %t998, label %cabi_str_owned377, label %cabi_str_clone378
cabi_str_owned377:
  br label %cabi_list_merge376
cabi_str_clone378:
  %t999 = call ptr @snake_str_clone(ptr %t996, i64 %t997)
  br label %cabi_list_merge376
cabi_list_merge376:
  %t1000 = phi ptr [ %t996, %cabi_str_owned377 ], [ %t999, %cabi_str_clone378 ]
  %t1001 = insertvalue %T.CStr undef, ptr %t1000, 0
  %t1002 = insertvalue %T.CStr %t1001, i64 %t997, 1
  %t1003 = getelementptr %T.CStr, ptr %t990, i64 %t991
  store %T.CStr %t1002, ptr %t1003
  %t992 = add i64 %t991, 1
  br label %cabi_list_loop373
cabi_list_done375:
  call void @snake_free(ptr %t986)
  %t1004 = insertvalue %T.CList undef, ptr %t990, 0
  %t1005 = insertvalue %T.CList %t1004, i64 %t987, 1
  br label %cabi_list_merge371
cabi_list_merge371:
  %t1006 = getelementptr %T.CList, ptr %t980, i64 %t981
  store %T.CList %t1005, ptr %t1006
  %t982 = add i64 %t981, 1
  br label %cabi_list_loop368
cabi_list_done370:
  call void @snake_free(ptr %t976)
  %t1007 = insertvalue %T.CList undef, ptr %t980, 0
  %t1008 = insertvalue %T.CList %t1007, i64 %t977, 1
  ret %T.CList %t1008
}
define %T.CStr @wasm_nested_str_join(%T.CList %arg0) "wasm-export-name"="wasm_nested_str_join" {
entry:
  %t1009 = extractvalue %T.CList %arg0, 0
  %t1010 = extractvalue %T.CList %arg0, 1
  %t1011 = getelementptr %T.L_Str, ptr null, i64 %t1010
  %t1012 = ptrtoint ptr %t1011 to i64
  %t1013 = call ptr @snake_alloc(i64 %t1012)
  br label %snake_list_pre379
snake_list_pre379:
  br label %snake_list_loop380
snake_list_loop380:
  %t1014 = phi i64 [ 0, %snake_list_pre379 ], [ %t1015, %snake_list_merge383 ]
  %t1016 = icmp slt i64 %t1014, %t1010
  br i1 %t1016, label %snake_list_body381, label %snake_list_done382
snake_list_body381:
  %t1017 = getelementptr %T.CList, ptr %t1009, i64 %t1014
  %t1018 = load %T.CList, ptr %t1017
  %t1019 = extractvalue %T.CList %t1018, 0
  %t1020 = extractvalue %T.CList %t1018, 1
  %t1021 = getelementptr %T.Str, ptr null, i64 %t1020
  %t1022 = ptrtoint ptr %t1021 to i64
  %t1023 = call ptr @snake_alloc(i64 %t1022)
  br label %snake_list_pre384
snake_list_pre384:
  br label %snake_list_loop385
snake_list_loop385:
  %t1024 = phi i64 [ 0, %snake_list_pre384 ], [ %t1025, %snake_list_merge388 ]
  %t1026 = icmp slt i64 %t1024, %t1020
  br i1 %t1026, label %snake_list_body386, label %snake_list_done387
snake_list_body386:
  %t1027 = getelementptr %T.CStr, ptr %t1019, i64 %t1024
  %t1028 = load %T.CStr, ptr %t1027
  %t1029 = extractvalue %T.CStr %t1028, 0
  %t1030 = extractvalue %T.CStr %t1028, 1
  %t1031 = insertvalue %T.Str undef, ptr %t1029, 0
  %t1032 = insertvalue %T.Str %t1031, i64 %t1030, 1
  %t1033 = insertvalue %T.Str %t1032, i1 true, 2
  br label %snake_list_merge388
snake_list_merge388:
  %t1034 = getelementptr %T.Str, ptr %t1023, i64 %t1024
  store %T.Str %t1033, ptr %t1034
  %t1025 = add i64 %t1024, 1
  br label %snake_list_loop385
snake_list_done387:
  call void @snake_free(ptr %t1019)
  %t1035 = insertvalue %T.L_Str undef, ptr %t1023, 0
  %t1036 = insertvalue %T.L_Str %t1035, i64 %t1020, 1
  br label %snake_list_merge383
snake_list_merge383:
  %t1037 = getelementptr %T.L_Str, ptr %t1013, i64 %t1014
  store %T.L_Str %t1036, ptr %t1037
  %t1015 = add i64 %t1014, 1
  br label %snake_list_loop380
snake_list_done382:
  call void @snake_free(ptr %t1009)
  %t1038 = insertvalue %T.L_L_Str undef, ptr %t1013, 0
  %t1039 = insertvalue %T.L_L_Str %t1038, i64 %t1010, 1
  %t1040 = call %T.Str @snake_fn_wasm_nested_str_join(%T.L_L_Str %t1039)
  %t1041 = extractvalue %T.Str %t1040, 0
  %t1042 = extractvalue %T.Str %t1040, 1
  %t1043 = extractvalue %T.Str %t1040, 2
  br i1 %t1043, label %export_owned389, label %export_clone390
export_owned389:
  br label %export_done391
export_clone390:
  %t1044 = call ptr @snake_str_clone(ptr %t1041, i64 %t1042)
  br label %export_done391
export_done391:
  %t1045 = phi ptr [ %t1041, %export_owned389 ], [ %t1044, %export_clone390 ]
  %t1046 = insertvalue %T.CStr undef, ptr %t1045, 0
  %t1047 = insertvalue %T.CStr %t1046, i64 %t1042, 1
  ret %T.CStr %t1047
}
define %T.COption @wasm_opt_inc(%T.COption %arg0) "wasm-export-name"="wasm_opt_inc" {
entry:
  %t1048 = extractvalue %T.COption %arg0, 0
  %t1049 = extractvalue %T.COption %arg0, 1
  %t1050 = icmp eq i64 %t1048, 0
  %t1051 = select i1 %t1050, i64 0, i64 1
  %t1052 = select i1 %t1050, i64 %t1049, i64 0
  %t1053 = insertvalue %T.P_O_Int_0 undef, i64 %t1052, 0
  %t1054 = insertvalue %T.O_Int undef, i64 %t1051, 0
  %t1055 = insertvalue %T.O_Int %t1054, %T.P_O_Int_0 %t1053, 1
  %t1056 = call %T.O_Int @snake_fn_wasm_opt_inc(%T.O_Int %t1055)
  %t1057 = extractvalue %T.O_Int %t1056, 0
  %t1058 = extractvalue %T.O_Int %t1056, 1
  %t1059 = extractvalue %T.P_O_Int_0 %t1058, 0
  %t1060 = icmp eq i64 %t1057, 0
  %t1061 = select i1 %t1060, i64 0, i64 1
  %t1062 = select i1 %t1060, i64 %t1059, i64 0
  %t1063 = insertvalue %T.COption undef, i64 %t1061, 0
  %t1064 = insertvalue %T.COption %t1063, i64 %t1062, 1
  ret %T.COption %t1064
}
define %T.COption @wasm_opt_not(%T.COption %arg0) "wasm-export-name"="wasm_opt_not" {
entry:
  %t1065 = extractvalue %T.COption %arg0, 0
  %t1066 = extractvalue %T.COption %arg0, 1
  %t1067 = icmp eq i64 %t1065, 0
  %t1068 = select i1 %t1067, i64 0, i64 1
  %t1069 = select i1 %t1067, i64 %t1066, i64 0
  %t1070 = icmp ne i64 %t1069, 0
  %t1071 = insertvalue %T.P_O_Bool_0 undef, i1 %t1070, 0
  %t1072 = insertvalue %T.O_Bool undef, i64 %t1068, 0
  %t1073 = insertvalue %T.O_Bool %t1072, %T.P_O_Bool_0 %t1071, 1
  %t1074 = call %T.O_Bool @snake_fn_wasm_opt_not(%T.O_Bool %t1073)
  %t1075 = extractvalue %T.O_Bool %t1074, 0
  %t1076 = extractvalue %T.O_Bool %t1074, 1
  %t1077 = extractvalue %T.P_O_Bool_0 %t1076, 0
  %t1078 = zext i1 %t1077 to i64
  %t1079 = icmp eq i64 %t1075, 0
  %t1080 = select i1 %t1079, i64 0, i64 1
  %t1081 = select i1 %t1079, i64 %t1078, i64 0
  %t1082 = insertvalue %T.COption undef, i64 %t1080, 0
  %t1083 = insertvalue %T.COption %t1082, i64 %t1081, 1
  ret %T.COption %t1083
}
define i64 @wasm_opt_str_len(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_len" {
entry:
  %t1084 = extractvalue %T.COptionStr %arg0, 0
  %t1085 = extractvalue %T.COptionStr %arg0, 1
  %t1086 = extractvalue %T.CStr %t1085, 0
  %t1087 = extractvalue %T.CStr %t1085, 1
  %t1088 = icmp eq i64 %t1084, 0
  %t1089 = select i1 %t1088, i64 0, i64 1
  %t1090 = select i1 %t1088, ptr %t1086, ptr null
  %t1091 = select i1 %t1088, i64 %t1087, i64 0
  %t1092 = insertvalue %T.Str undef, ptr %t1090, 0
  %t1093 = insertvalue %T.Str %t1092, i64 %t1091, 1
  %t1094 = insertvalue %T.Str %t1093, i1 %t1088, 2
  %t1095 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1094, 0
  %t1096 = insertvalue %T.O_Str undef, i64 %t1089, 0
  %t1097 = insertvalue %T.O_Str %t1096, %T.P_O_Str_0 %t1095, 1
  %t1098 = call i64 @snake_fn_wasm_opt_str_len(%T.O_Str %t1097)
  ret i64 %t1098
}
define %T.COptionStr @wasm_opt_str_wrap(%T.COptionStr %arg0) "wasm-export-name"="wasm_opt_str_wrap" {
entry:
  %t1099 = extractvalue %T.COptionStr %arg0, 0
  %t1100 = extractvalue %T.COptionStr %arg0, 1
  %t1101 = extractvalue %T.CStr %t1100, 0
  %t1102 = extractvalue %T.CStr %t1100, 1
  %t1103 = icmp eq i64 %t1099, 0
  %t1104 = select i1 %t1103, i64 0, i64 1
  %t1105 = select i1 %t1103, ptr %t1101, ptr null
  %t1106 = select i1 %t1103, i64 %t1102, i64 0
  %t1107 = insertvalue %T.Str undef, ptr %t1105, 0
  %t1108 = insertvalue %T.Str %t1107, i64 %t1106, 1
  %t1109 = insertvalue %T.Str %t1108, i1 %t1103, 2
  %t1110 = insertvalue %T.P_O_Str_0 undef, %T.Str %t1109, 0
  %t1111 = insertvalue %T.O_Str undef, i64 %t1104, 0
  %t1112 = insertvalue %T.O_Str %t1111, %T.P_O_Str_0 %t1110, 1
  %t1113 = call %T.O_Str @snake_fn_wasm_opt_str_wrap(%T.O_Str %t1112)
  %t1114 = extractvalue %T.O_Str %t1113, 0
  %t1115 = extractvalue %T.O_Str %t1113, 1
  %t1116 = extractvalue %T.P_O_Str_0 %t1115, 0
  %t1117 = extractvalue %T.Str %t1116, 0
  %t1118 = extractvalue %T.Str %t1116, 1
  %t1119 = extractvalue %T.Str %t1116, 2
  %t1120 = icmp eq i64 %t1114, 0
  br i1 %t1120, label %cabi_optstr_some392, label %cabi_optstr_none393
cabi_optstr_some392:
  br i1 %t1119, label %cabi_optstr_owned394, label %cabi_optstr_clone395
cabi_optstr_owned394:
  br label %cabi_optstr_merge396
cabi_optstr_clone395:
  %t1121 = call ptr @snake_str_clone(ptr %t1117, i64 %t1118)
  br label %cabi_optstr_merge396
cabi_optstr_none393:
  br label %cabi_optstr_merge396
cabi_optstr_merge396:
  %t1122 = phi ptr [ %t1117, %cabi_optstr_owned394 ], [ %t1121, %cabi_optstr_clone395 ], [ null, %cabi_optstr_none393 ]
  %t1123 = select i1 %t1120, i64 %t1118, i64 0
  %t1124 = insertvalue %T.CStr undef, ptr %t1122, 0
  %t1125 = insertvalue %T.CStr %t1124, i64 %t1123, 1
  %t1126 = select i1 %t1120, i64 0, i64 1
  %t1127 = insertvalue %T.COptionStr undef, i64 %t1126, 0
  %t1128 = insertvalue %T.COptionStr %t1127, %T.CStr %t1125, 1
  ret %T.COptionStr %t1128
}
define %T.COptionStr @wasm_opt_str_lit() "wasm-export-name"="wasm_opt_str_lit" {
entry:
  %t1129 = call %T.O_Str @snake_fn_wasm_opt_str_lit()
  %t1130 = extractvalue %T.O_Str %t1129, 0
  %t1131 = extractvalue %T.O_Str %t1129, 1
  %t1132 = extractvalue %T.P_O_Str_0 %t1131, 0
  %t1133 = extractvalue %T.Str %t1132, 0
  %t1134 = extractvalue %T.Str %t1132, 1
  %t1135 = extractvalue %T.Str %t1132, 2
  %t1136 = icmp eq i64 %t1130, 0
  br i1 %t1136, label %cabi_optstr_some397, label %cabi_optstr_none398
cabi_optstr_some397:
  br i1 %t1135, label %cabi_optstr_owned399, label %cabi_optstr_clone400
cabi_optstr_owned399:
  br label %cabi_optstr_merge401
cabi_optstr_clone400:
  %t1137 = call ptr @snake_str_clone(ptr %t1133, i64 %t1134)
  br label %cabi_optstr_merge401
cabi_optstr_none398:
  br label %cabi_optstr_merge401
cabi_optstr_merge401:
  %t1138 = phi ptr [ %t1133, %cabi_optstr_owned399 ], [ %t1137, %cabi_optstr_clone400 ], [ null, %cabi_optstr_none398 ]
  %t1139 = select i1 %t1136, i64 %t1134, i64 0
  %t1140 = insertvalue %T.CStr undef, ptr %t1138, 0
  %t1141 = insertvalue %T.CStr %t1140, i64 %t1139, 1
  %t1142 = select i1 %t1136, i64 0, i64 1
  %t1143 = insertvalue %T.COptionStr undef, i64 %t1142, 0
  %t1144 = insertvalue %T.COptionStr %t1143, %T.CStr %t1141, 1
  ret %T.COptionStr %t1144
}
define i64 @wasm_opt_list_sum(%T.COptionList %arg0) "wasm-export-name"="wasm_opt_list_sum" {
entry:
  %t1145 = extractvalue %T.COptionList %arg0, 0
  %t1146 = extractvalue %T.COptionList %arg0, 1
  %t1147 = icmp eq i64 %t1145, 0
  br i1 %t1147, label %snake_optlist_some402, label %snake_optlist_none403
snake_optlist_some402:
  %t1148 = extractvalue %T.CList %t1146, 0
  %t1149 = extractvalue %T.CList %t1146, 1
  %t1150 = insertvalue %T.L_Int undef, ptr %t1148, 0
  %t1151 = insertvalue %T.L_Int %t1150, i64 %t1149, 1
  br label %snake_optlist_merge404
snake_optlist_none403:
  br label %snake_optlist_merge404
snake_optlist_merge404:
  %t1152 = phi %T.L_Int [ %t1151, %snake_optlist_some402 ], [ zeroinitializer, %snake_optlist_none403 ]
  %t1153 = select i1 %t1147, i64 0, i64 1
  %t1154 = insertvalue %T.P_O_L_Int_0 undef, %T.L_Int %t1152, 0
  %t1155 = insertvalue %T.O_L_Int undef, i64 %t1153, 0
  %t1156 = insertvalue %T.O_L_Int %t1155, %T.P_O_L_Int_0 %t1154, 1
  %t1157 = call i64 @snake_fn_wasm_opt_list_sum(%T.O_L_Int %t1156)
  ret i64 %t1157
}
define %T.COptionList @wasm_opt_list_make() "wasm-export-name"="wasm_opt_list_make" {
entry:
  %t1158 = call %T.O_L_Int @snake_fn_wasm_opt_list_make()
  %t1159 = extractvalue %T.O_L_Int %t1158, 0
  %t1160 = extractvalue %T.O_L_Int %t1158, 1
  %t1161 = extractvalue %T.P_O_L_Int_0 %t1160, 0
  %t1162 = icmp eq i64 %t1159, 0
  br i1 %t1162, label %cabi_optlist_some405, label %cabi_optlist_none406
cabi_optlist_some405:
  %t1163 = extractvalue %T.L_Int %t1161, 0
  %t1164 = extractvalue %T.L_Int %t1161, 1
  %t1165 = insertvalue %T.CList undef, ptr %t1163, 0
  %t1166 = insertvalue %T.CList %t1165, i64 %t1164, 1
  br label %cabi_optlist_merge407
cabi_optlist_none406:
  %t1167 = insertvalue %T.CList undef, ptr null, 0
  %t1168 = insertvalue %T.CList %t1167, i64 0, 1
  br label %cabi_optlist_merge407
cabi_optlist_merge407:
  %t1169 = phi %T.CList [ %t1166, %cabi_optlist_some405 ], [ %t1168, %cabi_optlist_none406 ]
  %t1170 = select i1 %t1162, i64 0, i64 1
  %t1171 = insertvalue %T.COptionList undef, i64 %t1170, 0
  %t1172 = insertvalue %T.COptionList %t1171, %T.CList %t1169, 1
  ret %T.COptionList %t1172
}
define %T.COptionList @wasm_opt_list_none() "wasm-export-name"="wasm_opt_list_none" {
entry:
  %t1173 = call %T.O_L_Int @snake_fn_wasm_opt_list_none()
  %t1174 = extractvalue %T.O_L_Int %t1173, 0
  %t1175 = extractvalue %T.O_L_Int %t1173, 1
  %t1176 = extractvalue %T.P_O_L_Int_0 %t1175, 0
  %t1177 = icmp eq i64 %t1174, 0
  br i1 %t1177, label %cabi_optlist_some408, label %cabi_optlist_none409
cabi_optlist_some408:
  %t1178 = extractvalue %T.L_Int %t1176, 0
  %t1179 = extractvalue %T.L_Int %t1176, 1
  %t1180 = insertvalue %T.CList undef, ptr %t1178, 0
  %t1181 = insertvalue %T.CList %t1180, i64 %t1179, 1
  br label %cabi_optlist_merge410
cabi_optlist_none409:
  %t1182 = insertvalue %T.CList undef, ptr null, 0
  %t1183 = insertvalue %T.CList %t1182, i64 0, 1
  br label %cabi_optlist_merge410
cabi_optlist_merge410:
  %t1184 = phi %T.CList [ %t1181, %cabi_optlist_some408 ], [ %t1183, %cabi_optlist_none409 ]
  %t1185 = select i1 %t1177, i64 0, i64 1
  %t1186 = insertvalue %T.COptionList undef, i64 %t1185, 0
  %t1187 = insertvalue %T.COptionList %t1186, %T.CList %t1184, 1
  ret %T.COptionList %t1187
}
define i64 @wasm_opt_str_list_len(%T.COptionList %arg0) "wasm-export-name"="wasm_opt_str_list_len" {
entry:
  %t1188 = extractvalue %T.COptionList %arg0, 0
  %t1189 = extractvalue %T.COptionList %arg0, 1
  %t1190 = icmp eq i64 %t1188, 0
  br i1 %t1190, label %snake_optlist_some411, label %snake_optlist_none412
snake_optlist_some411:
  %t1191 = extractvalue %T.CList %t1189, 0
  %t1192 = extractvalue %T.CList %t1189, 1
  %t1193 = getelementptr %T.Str, ptr null, i64 %t1192
  %t1194 = ptrtoint ptr %t1193 to i64
  %t1195 = call ptr @snake_alloc(i64 %t1194)
  br label %snake_list_pre414
snake_list_pre414:
  br label %snake_list_loop415
snake_list_loop415:
  %t1196 = phi i64 [ 0, %snake_list_pre414 ], [ %t1197, %snake_list_merge418 ]
  %t1198 = icmp slt i64 %t1196, %t1192
  br i1 %t1198, label %snake_list_body416, label %snake_list_done417
snake_list_body416:
  %t1199 = getelementptr %T.CStr, ptr %t1191, i64 %t1196
  %t1200 = load %T.CStr, ptr %t1199
  %t1201 = extractvalue %T.CStr %t1200, 0
  %t1202 = extractvalue %T.CStr %t1200, 1
  %t1203 = insertvalue %T.Str undef, ptr %t1201, 0
  %t1204 = insertvalue %T.Str %t1203, i64 %t1202, 1
  %t1205 = insertvalue %T.Str %t1204, i1 true, 2
  br label %snake_list_merge418
snake_list_merge418:
  %t1206 = getelementptr %T.Str, ptr %t1195, i64 %t1196
  store %T.Str %t1205, ptr %t1206
  %t1197 = add i64 %t1196, 1
  br label %snake_list_loop415
snake_list_done417:
  call void @snake_free(ptr %t1191)
  %t1207 = insertvalue %T.L_Str undef, ptr %t1195, 0
  %t1208 = insertvalue %T.L_Str %t1207, i64 %t1192, 1
  br label %snake_optlist_merge413
snake_optlist_none412:
  br label %snake_optlist_merge413
snake_optlist_merge413:
  %t1209 = phi %T.L_Str [ %t1208, %snake_list_done417 ], [ zeroinitializer, %snake_optlist_none412 ]
  %t1210 = select i1 %t1190, i64 0, i64 1
  %t1211 = insertvalue %T.P_O_L_Str_0 undef, %T.L_Str %t1209, 0
  %t1212 = insertvalue %T.O_L_Str undef, i64 %t1210, 0
  %t1213 = insertvalue %T.O_L_Str %t1212, %T.P_O_L_Str_0 %t1211, 1
  %t1214 = call i64 @snake_fn_wasm_opt_str_list_len(%T.O_L_Str %t1213)
  ret i64 %t1214
}
define %T.CResult @wasm_result_inc(%T.CResult %arg0) "wasm-export-name"="wasm_result_inc" {
entry:
  %t1215 = extractvalue %T.CResult %arg0, 0
  %t1216 = extractvalue %T.CResult %arg0, 1
  %t1217 = icmp eq i64 %t1215, 0
  %t1218 = select i1 %t1217, i64 0, i64 1
  %t1219 = insertvalue %T.P_R_Int_Int_0 undef, i64 %t1216, 0
  %t1220 = insertvalue %T.P_R_Int_Int_1 undef, i64 %t1216, 0
  %t1221 = insertvalue %T.R_Int_Int undef, i64 %t1218, 0
  %t1222 = insertvalue %T.R_Int_Int %t1221, %T.P_R_Int_Int_0 %t1219, 1
  %t1223 = insertvalue %T.R_Int_Int %t1222, %T.P_R_Int_Int_1 %t1220, 2
  %t1224 = call %T.R_Int_Int @snake_fn_wasm_result_inc(%T.R_Int_Int %t1223)
  %t1225 = extractvalue %T.R_Int_Int %t1224, 0
  %t1226 = extractvalue %T.R_Int_Int %t1224, 1
  %t1227 = extractvalue %T.R_Int_Int %t1224, 2
  %t1228 = extractvalue %T.P_R_Int_Int_0 %t1226, 0
  %t1229 = extractvalue %T.P_R_Int_Int_1 %t1227, 0
  %t1230 = icmp eq i64 %t1225, 0
  %t1231 = select i1 %t1230, i64 0, i64 1
  %t1232 = select i1 %t1230, i64 %t1228, i64 %t1229
  %t1233 = insertvalue %T.CResult undef, i64 %t1231, 0
  %t1234 = insertvalue %T.CResult %t1233, i64 %t1232, 1
  ret %T.CResult %t1234
}
define %T.CResult @wasm_result_mixed(%T.CResult %arg0) "wasm-export-name"="wasm_result_mixed" {
entry:
  %t1235 = extractvalue %T.CResult %arg0, 0
  %t1236 = extractvalue %T.CResult %arg0, 1
  %t1237 = icmp eq i64 %t1235, 0
  %t1238 = select i1 %t1237, i64 0, i64 1
  %t1239 = icmp ne i64 %t1236, 0
  %t1240 = insertvalue %T.P_R_Int_Bool_0 undef, i64 %t1236, 0
  %t1241 = insertvalue %T.P_R_Int_Bool_1 undef, i1 %t1239, 0
  %t1242 = insertvalue %T.R_Int_Bool undef, i64 %t1238, 0
  %t1243 = insertvalue %T.R_Int_Bool %t1242, %T.P_R_Int_Bool_0 %t1240, 1
  %t1244 = insertvalue %T.R_Int_Bool %t1243, %T.P_R_Int_Bool_1 %t1241, 2
  %t1245 = call %T.R_Int_Bool @snake_fn_wasm_result_mixed(%T.R_Int_Bool %t1244)
  %t1246 = extractvalue %T.R_Int_Bool %t1245, 0
  %t1247 = extractvalue %T.R_Int_Bool %t1245, 1
  %t1248 = extractvalue %T.R_Int_Bool %t1245, 2
  %t1249 = extractvalue %T.P_R_Int_Bool_0 %t1247, 0
  %t1250 = extractvalue %T.P_R_Int_Bool_1 %t1248, 0
  %t1251 = zext i1 %t1250 to i64
  %t1252 = icmp eq i64 %t1246, 0
  %t1253 = select i1 %t1252, i64 0, i64 1
  %t1254 = select i1 %t1252, i64 %t1249, i64 %t1251
  %t1255 = insertvalue %T.CResult undef, i64 %t1253, 0
  %t1256 = insertvalue %T.CResult %t1255, i64 %t1254, 1
  ret %T.CResult %t1256
}
define %T.CResult @wasm_result_bool(%T.CResult %arg0) "wasm-export-name"="wasm_result_bool" {
entry:
  %t1257 = extractvalue %T.CResult %arg0, 0
  %t1258 = extractvalue %T.CResult %arg0, 1
  %t1259 = icmp eq i64 %t1257, 0
  %t1260 = select i1 %t1259, i64 0, i64 1
  %t1261 = icmp ne i64 %t1258, 0
  %t1262 = icmp ne i64 %t1258, 0
  %t1263 = insertvalue %T.P_R_Bool_Bool_0 undef, i1 %t1261, 0
  %t1264 = insertvalue %T.P_R_Bool_Bool_1 undef, i1 %t1262, 0
  %t1265 = insertvalue %T.R_Bool_Bool undef, i64 %t1260, 0
  %t1266 = insertvalue %T.R_Bool_Bool %t1265, %T.P_R_Bool_Bool_0 %t1263, 1
  %t1267 = insertvalue %T.R_Bool_Bool %t1266, %T.P_R_Bool_Bool_1 %t1264, 2
  %t1268 = call %T.R_Bool_Bool @snake_fn_wasm_result_bool(%T.R_Bool_Bool %t1267)
  %t1269 = extractvalue %T.R_Bool_Bool %t1268, 0
  %t1270 = extractvalue %T.R_Bool_Bool %t1268, 1
  %t1271 = extractvalue %T.R_Bool_Bool %t1268, 2
  %t1272 = extractvalue %T.P_R_Bool_Bool_0 %t1270, 0
  %t1273 = extractvalue %T.P_R_Bool_Bool_1 %t1271, 0
  %t1274 = zext i1 %t1272 to i64
  %t1275 = zext i1 %t1273 to i64
  %t1276 = icmp eq i64 %t1269, 0
  %t1277 = select i1 %t1276, i64 0, i64 1
  %t1278 = select i1 %t1276, i64 %t1274, i64 %t1275
  %t1279 = insertvalue %T.CResult undef, i64 %t1277, 0
  %t1280 = insertvalue %T.CResult %t1279, i64 %t1278, 1
  ret %T.CResult %t1280
}
