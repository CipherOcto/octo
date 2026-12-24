//! Textual LLVM IR emitter for M1 typed HIR.
//!
//! The emitted module is deterministic and uses opaque pointers (LLVM 15+).
//! The target triple matches the host Clang 19 default
//! (`x86_64-pc-linux-gnu`), so Clang does not warn about overriding the
//! module triple when it compiles the `.ll` file.
//!
//! Value representation:
//! - `Int` -> `i64`
//! - `Bool` -> `i1`
//! - `Str` -> `%Str = type { ptr, i64 }` (pointer to bytes plus byte length)
//! - `None` -> no value
//!
//! Arithmetic uses `llvm.*.with.overflow.i64` intrinsics so overflow traps
//! deterministically with a source-located `snake_abort` call. Division and
//! remainder check zero first, then `INT64_MIN / -1` (or `% -1`). Every trap
//! message is formed by the shared `trap::trap_message` helper so the HIR
//! interpreter reports the same text and location.

use std::fmt::Write as _;

use crate::hir::{self, BinOp, Callee, ExprKind, FunctionId, LocalId, Stmt, Ty, UnaryOp};
use crate::trap::{TrapKind, trap_message};

const TARGET_TRIPLE: &str = "x86_64-pc-linux-gnu";
const INT64_MIN: &str = "-9223372036854775808";

pub fn emit(program: &hir::Program) -> String {
    let mut codegen = Codegen {
        program,
        strings: Vec::new(),
        traps: Vec::new(),
        code: String::new(),
        label_counter: 0,
        temp_counter: 0,
        current_block: String::new(),
        is_main: false,
        ret_ty: Ty::None,
        loop_stack: Vec::new(),
    };

    for (index, function) in program.functions.iter().enumerate() {
        let is_main = index == program.main as usize;
        codegen.emit_function(function, is_main);
    }

    let mut out = String::new();
    out.push_str("; ModuleID = 'snake'\n");
    out.push_str("source_filename = \"snake\"\n");
    let _ = writeln!(out, "\ntarget triple = \"{TARGET_TRIPLE}\"\n");
    out.push_str("%Str = type { ptr, i64 }\n\n");
    out.push_str("declare void @snake_print(ptr, i64)\n");
    out.push_str("declare void @snake_print_int(i64)\n");
    out.push_str("declare void @snake_print_bool(i8)\n");
    out.push_str("declare ptr @snake_str_concat(ptr, i64, ptr, i64)\n");
    out.push_str("declare i8 @snake_str_eq(ptr, i64, ptr, i64)\n");
    out.push_str("declare void @snake_abort(ptr, i64) noreturn\n");
    out.push_str("declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)\n");
    out.push_str("declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)\n");
    out.push_str("declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)\n");

    if !codegen.strings.is_empty() {
        out.push('\n');
        for (index, value) in codegen.strings.iter().enumerate() {
            let len = value.len();
            if len == 0 {
                let _ = writeln!(
                    out,
                    "@.str.{index} = private unnamed_addr constant [0 x i8] zeroinitializer, align 1"
                );
            } else {
                let _ = writeln!(
                    out,
                    "@.str.{index} = private unnamed_addr constant [{len} x i8] c\"{}\", align 1",
                    escape_bytes(value)
                );
            }
            let _ = writeln!(
                out,
                "@.str.val.{index} = private unnamed_addr constant %Str {{ ptr @.str.{index}, i64 {len} }}, align 8"
            );
        }
    }

    if !codegen.traps.is_empty() {
        out.push('\n');
        for (index, message) in codegen.traps.iter().enumerate() {
            let _ = writeln!(
                out,
                "@.trap.{index} = private unnamed_addr constant [{} x i8] c\"{}\", align 1",
                message.len(),
                escape_bytes(message)
            );
        }
    }

    out.push_str(&codegen.code);
    out
}

#[derive(Clone, Debug)]
struct Operand {
    ty: Ty,
    value: String,
}

struct LoopTargets {
    break_label: String,
    continue_label: String,
}

struct Codegen<'a> {
    program: &'a hir::Program,
    strings: Vec<String>,
    traps: Vec<String>,
    code: String,
    label_counter: u64,
    temp_counter: u64,
    current_block: String,
    is_main: bool,
    ret_ty: Ty,
    loop_stack: Vec<LoopTargets>,
}

impl Codegen<'_> {
    fn new_label(&mut self, prefix: &str) -> String {
        let n = self.label_counter;
        self.label_counter += 1;
        format!("{prefix}{n}")
    }

    fn new_temp(&mut self) -> String {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format!("%t{n}")
    }

    fn begin_block(&mut self, label: &str) {
        let _ = writeln!(self.code, "{label}:");
        self.current_block = label.to_string();
    }

    fn ins(&mut self, instruction: &str) {
        self.code.push_str("  ");
        self.code.push_str(instruction);
        self.code.push('\n');
    }

    fn typed(&self, operand: &Operand) -> String {
        format!("{} {}", llvm_ty(operand.ty), operand.value)
    }

    fn intern_string(&mut self, value: &str) -> usize {
        if let Some(index) = self.strings.iter().position(|s| s == value) {
            index
        } else {
            self.strings.push(value.to_string());
            self.strings.len() - 1
        }
    }

    fn intern_trap(&mut self, message: &str) -> usize {
        if let Some(index) = self.traps.iter().position(|s| s == message) {
            index
        } else {
            self.traps.push(message.to_string());
            self.traps.len() - 1
        }
    }

    fn emit_function(&mut self, function: &hir::Function, is_main: bool) {
        self.is_main = is_main;
        self.ret_ty = function.ret_ty;
        self.loop_stack.clear();

        let llvm_name = if is_main {
            "main".to_string()
        } else {
            format!("snake_fn_{}", function.name)
        };
        let return_ty = if is_main {
            "i32".to_string()
        } else {
            llvm_ty(function.ret_ty).to_string()
        };

        let mut params = String::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            if index > 0 {
                params.push_str(", ");
            }
            let ty = llvm_ty(function.locals[local_id as usize].ty);
            let _ = write!(params, "{ty} %arg{index}");
        }
        let _ = writeln!(self.code, "define {return_ty} @{llvm_name}({params}) {{");
        self.begin_block("entry");

        for (id, local) in function.locals.iter().enumerate() {
            let _ = writeln!(self.code, "  %l{id} = alloca {}", llvm_ty(local.ty));
        }
        let mut loop_ids = Vec::new();
        collect_loop_ids(&function.body, &mut loop_ids);
        for id in &loop_ids {
            let _ = writeln!(self.code, "  %for{id} = alloca i64");
        }
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = llvm_ty(function.locals[local_id as usize].ty);
            let _ = writeln!(self.code, "  store {ty} %arg{index}, ptr %l{local_id}");
        }

        let terminated = self.emit_stmts(&function.body, function);
        if !terminated {
            if is_main {
                self.ins("ret i32 0");
            } else if function.ret_ty == Ty::None {
                self.ins("ret void");
            } else {
                self.ins("unreachable");
            }
        }
        self.code.push_str("}\n");
    }

    fn emit_stmts(&mut self, stmts: &[Stmt], function: &hir::Function) -> bool {
        for stmt in stmts {
            if self.emit_stmt(stmt, function) {
                return true;
            }
        }
        false
    }

    /// Emit one statement. Returns `true` if the current block was terminated
    /// (later statements in this block are unreachable and must not be
    /// emitted).
    fn emit_stmt(&mut self, stmt: &Stmt, function: &hir::Function) -> bool {
        match stmt {
            Stmt::Assign { local, expr } => {
                let value = self.emit_expr(expr, function);
                let ty = llvm_ty(expr.ty);
                self.ins(&format!("store {ty} {}, ptr %l{local}", value.value));
                false
            }
            Stmt::Expr(expr) => {
                let _ = self.emit_expr(expr, function);
                false
            }
            Stmt::Return { value, .. } => {
                if self.is_main {
                    self.ins("ret i32 0");
                } else if let Some(expr) = value {
                    let value = self.emit_expr(expr, function);
                    let ty = llvm_ty(expr.ty);
                    self.ins(&format!("ret {ty} {}", value.value));
                } else {
                    self.ins("ret void");
                }
                true
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_value = self.emit_expr(cond, function);
                let then_label = self.new_label("if_then");
                let else_label = self.new_label("if_else");
                let merge_label = self.new_label("if_end");
                self.ins(&format!(
                    "br i1 {}, label %{then_label}, label %{else_label}",
                    cond_value.value
                ));

                self.begin_block(&then_label);
                let then_terminated = self.emit_stmts(then_body, function);
                if !then_terminated {
                    self.ins(&format!("br label %{merge_label}"));
                }

                self.begin_block(&else_label);
                let else_terminated = match else_body {
                    Some(body) => self.emit_stmts(body, function),
                    None => false,
                };
                if !else_terminated {
                    self.ins(&format!("br label %{merge_label}"));
                }

                if then_terminated && else_terminated {
                    true
                } else {
                    self.begin_block(&merge_label);
                    false
                }
            }
            Stmt::While { cond, body } => {
                let cond_label = self.new_label("while_cond");
                let body_label = self.new_label("while_body");
                let end_label = self.new_label("while_end");
                self.ins(&format!("br label %{cond_label}"));

                self.begin_block(&cond_label);
                let cond_value = self.emit_expr(cond, function);
                self.ins(&format!(
                    "br i1 {}, label %{body_label}, label %{end_label}",
                    cond_value.value
                ));

                self.begin_block(&body_label);
                self.loop_stack.push(LoopTargets {
                    break_label: end_label.clone(),
                    continue_label: cond_label.clone(),
                });
                let body_terminated = self.emit_stmts(body, function);
                self.loop_stack.pop();
                if !body_terminated {
                    self.ins(&format!("br label %{cond_label}"));
                }

                self.begin_block(&end_label);
                false
            }
            Stmt::For {
                var,
                start,
                end,
                body,
                loop_id,
            } => {
                let start_value = self.emit_expr(start, function);
                let end_value = self.emit_expr(end, function);
                self.ins(&format!("store i64 {}, ptr %l{var}", start_value.value));
                self.ins(&format!(
                    "store i64 {}, ptr %for{loop_id}",
                    start_value.value
                ));

                let cond_label = self.new_label("for_cond");
                let body_label = self.new_label("for_body");
                let step_label = self.new_label("for_step");
                let end_label = self.new_label("for_end");
                self.ins(&format!("br label %{cond_label}"));

                self.begin_block(&cond_label);
                let current = self.new_temp();
                self.ins(&format!("{current} = load i64, ptr %for{loop_id}"));
                let keep_going = self.new_temp();
                self.ins(&format!(
                    "{keep_going} = icmp slt i64 {current}, {}",
                    end_value.value
                ));
                self.ins(&format!(
                    "br i1 {keep_going}, label %{body_label}, label %{end_label}"
                ));

                self.begin_block(&body_label);
                self.ins(&format!("store i64 {current}, ptr %l{var}"));
                self.loop_stack.push(LoopTargets {
                    break_label: end_label.clone(),
                    continue_label: step_label.clone(),
                });
                let body_terminated = self.emit_stmts(body, function);
                self.loop_stack.pop();
                if !body_terminated {
                    self.ins(&format!("br label %{step_label}"));
                }

                self.begin_block(&step_label);
                let old = self.new_temp();
                self.ins(&format!("{old} = load i64, ptr %for{loop_id}"));
                let next = self.new_temp();
                self.ins(&format!("{next} = add i64 {old}, 1"));
                self.ins(&format!("store i64 {next}, ptr %for{loop_id}"));
                self.ins(&format!("br label %{cond_label}"));

                self.begin_block(&end_label);
                false
            }
            Stmt::Break(_) => {
                let target = self
                    .loop_stack
                    .last()
                    .expect("resolver guarantees break is inside a loop")
                    .break_label
                    .clone();
                self.ins(&format!("br label %{target}"));
                true
            }
            Stmt::Continue(_) => {
                let target = self
                    .loop_stack
                    .last()
                    .expect("resolver guarantees continue is inside a loop")
                    .continue_label
                    .clone();
                self.ins(&format!("br label %{target}"));
                true
            }
        }
    }

    fn emit_expr(&mut self, expr: &hir::Expr, function: &hir::Function) -> Operand {
        match &expr.kind {
            ExprKind::Int(value) => Operand {
                ty: Ty::Int,
                value: value.to_string(),
            },
            ExprKind::Bool(value) => Operand {
                ty: Ty::Bool,
                value: if *value { "true" } else { "false" }.to_string(),
            },
            ExprKind::Str(value) => {
                let index = self.intern_string(value);
                let temp = self.new_temp();
                self.ins(&format!("{temp} = load %Str, ptr @.str.val.{index}"));
                Operand {
                    ty: Ty::Str,
                    value: temp,
                }
            }
            ExprKind::Local(local) => {
                let ty = expr.ty;
                let temp = self.new_temp();
                self.ins(&format!("{temp} = load {}, ptr %l{local}", llvm_ty(ty)));
                Operand { ty, value: temp }
            }
            ExprKind::Unary { op, expr: inner } => {
                let inner_value = self.emit_expr(inner, function);
                match op {
                    UnaryOp::Not => {
                        let temp = self.new_temp();
                        self.ins(&format!("{temp} = xor i1 {}, true", inner_value.value));
                        Operand {
                            ty: Ty::Bool,
                            value: temp,
                        }
                    }
                    UnaryOp::Neg => self.emit_checked_arith(
                        "ssub",
                        &Operand {
                            ty: Ty::Int,
                            value: "0".to_string(),
                        },
                        &inner_value,
                        TrapKind::OverflowNeg,
                        expr.span,
                    ),
                }
            }
            ExprKind::Binary { op, lhs, rhs } => self.emit_binary(*op, lhs, rhs, expr, function),
            ExprKind::Call { callee, args } => self.emit_call(callee, args, function),
        }
    }

    fn emit_binary(
        &mut self,
        op: BinOp,
        lhs: &hir::Expr,
        rhs: &hir::Expr,
        expr: &hir::Expr,
        function: &hir::Function,
    ) -> Operand {
        match op {
            BinOp::And | BinOp::Or => self.emit_short_circuit(op, lhs, rhs, function),
            BinOp::Add => {
                if expr.ty == Ty::Str {
                    self.emit_string_concat(lhs, rhs, function)
                } else {
                    let lhs_value = self.emit_expr(lhs, function);
                    let rhs_value = self.emit_expr(rhs, function);
                    self.emit_checked_arith(
                        "sadd",
                        &lhs_value,
                        &rhs_value,
                        TrapKind::OverflowAdd,
                        expr.span,
                    )
                }
            }
            BinOp::Sub | BinOp::Mul => {
                let lhs_value = self.emit_expr(lhs, function);
                let rhs_value = self.emit_expr(rhs, function);
                let (intrinsic, kind) = if op == BinOp::Sub {
                    ("ssub", TrapKind::OverflowSub)
                } else {
                    ("smul", TrapKind::OverflowMul)
                };
                self.emit_checked_arith(intrinsic, &lhs_value, &rhs_value, kind, expr.span)
            }
            BinOp::Div | BinOp::Mod => {
                let lhs_value = self.emit_expr(lhs, function);
                let rhs_value = self.emit_expr(rhs, function);
                self.emit_div_mod(op == BinOp::Mod, &lhs_value, &rhs_value, expr.span)
            }
            BinOp::Eq | BinOp::Ne => {
                let lhs_value = self.emit_expr(lhs, function);
                let rhs_value = self.emit_expr(rhs, function);
                self.emit_equality(op == BinOp::Ne, &lhs_value, &rhs_value)
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let lhs_value = self.emit_expr(lhs, function);
                let rhs_value = self.emit_expr(rhs, function);
                let predicate = match op {
                    BinOp::Lt => "slt",
                    BinOp::Le => "sle",
                    BinOp::Gt => "sgt",
                    BinOp::Ge => "sge",
                    _ => unreachable!(),
                };
                let temp = self.new_temp();
                self.ins(&format!(
                    "{temp} = icmp {predicate} i64 {}, {}",
                    lhs_value.value, rhs_value.value
                ));
                Operand {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
        }
    }

    fn emit_short_circuit(
        &mut self,
        op: BinOp,
        lhs: &hir::Expr,
        rhs: &hir::Expr,
        function: &hir::Function,
    ) -> Operand {
        let lhs_value = self.emit_expr(lhs, function);
        let is_and = op == BinOp::And;
        let rhs_label = self.new_label(if is_and { "and_rhs" } else { "or_rhs" });
        let short_label = self.new_label(if is_and { "and_short" } else { "or_short" });
        let end_label = self.new_label(if is_and { "and_end" } else { "or_end" });

        if is_and {
            self.ins(&format!(
                "br i1 {}, label %{rhs_label}, label %{short_label}",
                lhs_value.value
            ));
        } else {
            self.ins(&format!(
                "br i1 {}, label %{short_label}, label %{rhs_label}",
                lhs_value.value
            ));
        }

        self.begin_block(&rhs_label);
        let rhs_value = self.emit_expr(rhs, function);
        let rhs_block = self.current_block.clone();
        self.ins(&format!("br label %{end_label}"));

        self.begin_block(&short_label);
        let short_value = if is_and { "false" } else { "true" };
        self.ins(&format!("br label %{end_label}"));

        self.begin_block(&end_label);
        let temp = self.new_temp();
        self.ins(&format!(
            "{temp} = phi i1 [ {short_value}, %{short_label} ], [ {}, %{rhs_block} ]",
            rhs_value.value
        ));
        Operand {
            ty: Ty::Bool,
            value: temp,
        }
    }

    fn emit_checked_arith(
        &mut self,
        intrinsic: &str,
        lhs: &Operand,
        rhs: &Operand,
        kind: TrapKind,
        span: crate::diag::Span,
    ) -> Operand {
        let pair = self.new_temp();
        self.ins(&format!(
            "{pair} = call {{ i64, i1 }} @llvm.{intrinsic}.with.overflow.i64({}, {})",
            self.typed(lhs),
            self.typed(rhs)
        ));
        let value = self.new_temp();
        self.ins(&format!("{value} = extractvalue {{ i64, i1 }} {pair}, 0"));
        let overflow = self.new_temp();
        self.ins(&format!(
            "{overflow} = extractvalue {{ i64, i1 }} {pair}, 1"
        ));
        let trap_label = self.new_label("trap");
        let ok_label = self.new_label("ok");
        self.ins(&format!(
            "br i1 {overflow}, label %{trap_label}, label %{ok_label}"
        ));
        self.begin_block(&trap_label);
        self.emit_trap(kind, span);
        self.ins("unreachable");
        self.begin_block(&ok_label);
        Operand { ty: Ty::Int, value }
    }

    fn emit_div_mod(
        &mut self,
        is_mod: bool,
        lhs: &Operand,
        rhs: &Operand,
        span: crate::diag::Span,
    ) -> Operand {
        let (zero_kind, overflow_kind, instruction) = if is_mod {
            (TrapKind::RemByZero, TrapKind::OverflowRem, "srem")
        } else {
            (TrapKind::DivByZero, TrapKind::OverflowDiv, "sdiv")
        };

        let is_zero = self.new_temp();
        self.ins(&format!("{is_zero} = icmp eq i64 {}, 0", rhs.value));
        let zero_label = self.new_label("zero");
        let check_label = self.new_label("div_check");
        self.ins(&format!(
            "br i1 {is_zero}, label %{zero_label}, label %{check_label}"
        ));
        self.begin_block(&zero_label);
        self.emit_trap(zero_kind, span);
        self.ins("unreachable");

        self.begin_block(&check_label);
        let lhs_is_min = self.new_temp();
        self.ins(&format!(
            "{lhs_is_min} = icmp eq i64 {}, {INT64_MIN}",
            lhs.value
        ));
        let rhs_is_neg_one = self.new_temp();
        self.ins(&format!("{rhs_is_neg_one} = icmp eq i64 {}, -1", rhs.value));
        let is_overflow = self.new_temp();
        self.ins(&format!(
            "{is_overflow} = and i1 {lhs_is_min}, {rhs_is_neg_one}"
        ));
        let overflow_label = self.new_label("div_overflow");
        let calc_label = self.new_label("div_calc");
        self.ins(&format!(
            "br i1 {is_overflow}, label %{overflow_label}, label %{calc_label}"
        ));
        self.begin_block(&overflow_label);
        self.emit_trap(overflow_kind, span);
        self.ins("unreachable");

        self.begin_block(&calc_label);
        let result = self.new_temp();
        self.ins(&format!(
            "{result} = {instruction} i64 {}, {}",
            lhs.value, rhs.value
        ));
        Operand {
            ty: Ty::Int,
            value: result,
        }
    }

    fn emit_equality(&mut self, negate: bool, lhs: &Operand, rhs: &Operand) -> Operand {
        match lhs.ty {
            Ty::Int => {
                let temp = self.new_temp();
                let predicate = if negate { "ne" } else { "eq" };
                self.ins(&format!(
                    "{temp} = icmp {predicate} i64 {}, {}",
                    lhs.value, rhs.value
                ));
                Operand {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Bool => {
                let temp = self.new_temp();
                let predicate = if negate { "ne" } else { "eq" };
                self.ins(&format!(
                    "{temp} = icmp {predicate} i1 {}, {}",
                    lhs.value, rhs.value
                ));
                Operand {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Str => {
                let lptr = self.new_temp();
                self.ins(&format!("{lptr} = extractvalue %Str {}, 0", lhs.value));
                let llen = self.new_temp();
                self.ins(&format!("{llen} = extractvalue %Str {}, 1", lhs.value));
                let rptr = self.new_temp();
                self.ins(&format!("{rptr} = extractvalue %Str {}, 0", rhs.value));
                let rlen = self.new_temp();
                self.ins(&format!("{rlen} = extractvalue %Str {}, 1", rhs.value));
                let eq = self.new_temp();
                self.ins(&format!(
                    "{eq} = call i8 @snake_str_eq(ptr {lptr}, i64 {llen}, ptr {rptr}, i64 {rlen})"
                ));
                let result = self.new_temp();
                let predicate = if negate { "eq" } else { "ne" };
                self.ins(&format!("{result} = icmp {predicate} i8 {eq}, 0"));
                Operand {
                    ty: Ty::Bool,
                    value: result,
                }
            }
            Ty::None => unreachable!("resolver rejects None operands"),
        }
    }

    fn emit_string_concat(
        &mut self,
        lhs: &hir::Expr,
        rhs: &hir::Expr,
        function: &hir::Function,
    ) -> Operand {
        let lhs_value = self.emit_expr(lhs, function);
        let rhs_value = self.emit_expr(rhs, function);
        let lptr = self.new_temp();
        self.ins(&format!(
            "{lptr} = extractvalue %Str {}, 0",
            lhs_value.value
        ));
        let llen = self.new_temp();
        self.ins(&format!(
            "{llen} = extractvalue %Str {}, 1",
            lhs_value.value
        ));
        let rptr = self.new_temp();
        self.ins(&format!(
            "{rptr} = extractvalue %Str {}, 0",
            rhs_value.value
        ));
        let rlen = self.new_temp();
        self.ins(&format!(
            "{rlen} = extractvalue %Str {}, 1",
            rhs_value.value
        ));
        let total = self.new_temp();
        self.ins(&format!("{total} = add i64 {llen}, {rlen}"));
        let bytes = self.new_temp();
        self.ins(&format!(
            "{bytes} = call ptr @snake_str_concat(ptr {lptr}, i64 {llen}, ptr {rptr}, i64 {rlen})"
        ));
        let with_ptr = self.new_temp();
        self.ins(&format!(
            "{with_ptr} = insertvalue %Str undef, ptr {bytes}, 0"
        ));
        let result = self.new_temp();
        self.ins(&format!(
            "{result} = insertvalue %Str {with_ptr}, i64 {total}, 1"
        ));
        Operand {
            ty: Ty::Str,
            value: result,
        }
    }

    fn emit_call(
        &mut self,
        callee: &Callee,
        args: &[hir::Expr],
        function: &hir::Function,
    ) -> Operand {
        match callee {
            Callee::Print => {
                let arg = &args[0];
                if arg.ty == Ty::Str
                    && let ExprKind::Str(value) = &arg.kind
                {
                    let index = self.intern_string(value);
                    self.ins(&format!(
                        "call void @snake_print(ptr @.str.{index}, i64 {})",
                        value.len()
                    ));
                } else {
                    let value = self.emit_expr(arg, function);
                    match arg.ty {
                        Ty::Str => {
                            let ptr = self.new_temp();
                            self.ins(&format!("{ptr} = extractvalue %Str {}, 0", value.value));
                            let len = self.new_temp();
                            self.ins(&format!("{len} = extractvalue %Str {}, 1", value.value));
                            self.ins(&format!("call void @snake_print(ptr {ptr}, i64 {len})"));
                        }
                        Ty::Int => {
                            self.ins(&format!("call void @snake_print_int(i64 {})", value.value));
                        }
                        Ty::Bool => {
                            let byte = self.new_temp();
                            self.ins(&format!("{byte} = zext i1 {} to i8", value.value));
                            self.ins(&format!("call void @snake_print_bool(i8 {byte})"));
                        }
                        Ty::None => unreachable!("resolver rejects print(None)"),
                    }
                }
                Operand {
                    ty: Ty::None,
                    value: String::new(),
                }
            }
            Callee::Function(function_id) => {
                let function_id: FunctionId = *function_id;
                let (callee_name, ret_ty) = {
                    let callee = &self.program.functions[function_id as usize];
                    (callee.name.clone(), callee.ret_ty)
                };
                let mut arg_operands = Vec::with_capacity(args.len());
                for arg in args {
                    arg_operands.push(self.emit_expr(arg, function));
                }
                let args_text = arg_operands
                    .iter()
                    .map(|operand| self.typed(operand))
                    .collect::<Vec<_>>()
                    .join(", ");
                if ret_ty == Ty::None {
                    self.ins(&format!("call void @snake_fn_{callee_name}({args_text})"));
                    Operand {
                        ty: Ty::None,
                        value: String::new(),
                    }
                } else {
                    let temp = self.new_temp();
                    let ret_ll = llvm_ty(ret_ty);
                    self.ins(&format!(
                        "{temp} = call {ret_ll} @snake_fn_{callee_name}({args_text})"
                    ));
                    Operand {
                        ty: ret_ty,
                        value: temp,
                    }
                }
            }
        }
    }

    fn emit_trap(&mut self, kind: TrapKind, span: crate::diag::Span) {
        let message = trap_message(&self.program.source_name, span, kind);
        let len = message.len();
        let index = self.intern_trap(&message);
        self.ins(&format!(
            "call void @snake_abort(ptr @.trap.{index}, i64 {len})"
        ));
    }
}

fn collect_loop_ids(stmts: &[Stmt], out: &mut Vec<u32>) {
    for stmt in stmts {
        match stmt {
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_loop_ids(then_body, out);
                if let Some(body) = else_body {
                    collect_loop_ids(body, out);
                }
            }
            Stmt::While { body, .. } => collect_loop_ids(body, out),
            Stmt::For { body, loop_id, .. } => {
                out.push(*loop_id);
                collect_loop_ids(body, out);
            }
            _ => {}
        }
    }
}

fn llvm_ty(ty: Ty) -> &'static str {
    match ty {
        Ty::Int => "i64",
        Ty::Bool => "i1",
        Ty::Str => "%Str",
        Ty::None => "void",
    }
}

fn escape_bytes(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for byte in value.bytes() {
        if (0x20..=0x7e).contains(&byte) && byte != b'"' && byte != b'\\' {
            escaped.push(byte as char);
        } else {
            let _ = write!(escaped, "\\{byte:02X}");
        }
    }
    escaped
}

#[allow(dead_code)]
fn _local_id_marker(_: LocalId) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_non_printable_bytes() {
        assert_eq!(escape_bytes("a\"b\\c\n"), "a\\22b\\5Cc\\0A");
        assert_eq!(escape_bytes("é"), "\\C3\\A9");
    }
}
