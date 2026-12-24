//! Typed-HIR trace/oracle interpreter.
//!
//! The interpreter consumes the same typed HIR as LLVM codegen and performs
//! the same runtime checks (trapping `Int` arithmetic, division/remainder by
//! zero and `INT64_MIN / -1`). Trap messages are formatted with the shared
//! [`Trap::message`] helper, so native and interpreted failures match exactly.
//!
//! Native execution is authoritative. The interpreter exists for `--trace`
//! (the `snake trace` subcommand) and differential oracle tests.

use crate::hir::{self, BinOp, Callee, Expr, ExprKind, Function, FunctionId, Stmt, Ty, UnaryOp};
use crate::trap::{Trap, TrapKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    None,
}

impl Value {
    fn display_trace(&self) -> String {
        match self {
            Value::Int(value) => value.to_string(),
            Value::Bool(value) => {
                if *value {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            Value::Str(value) => format!("{value:?}"),
            Value::None => "None".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunResult {
    Ok { stdout: String },
    Trap { stdout: String, trap: Trap },
}

impl RunResult {
    pub fn stdout(&self) -> &str {
        match self {
            RunResult::Ok { stdout } | RunResult::Trap { stdout, .. } => stdout,
        }
    }

    pub fn trap(&self) -> Option<&Trap> {
        match self {
            RunResult::Ok { .. } => None,
            RunResult::Trap { trap, .. } => Some(trap),
        }
    }
}

/// Run the program silently, capturing program stdout and any runtime trap.
pub fn run(program: &hir::Program) -> RunResult {
    let mut interpreter = Interpreter {
        program,
        stdout: String::new(),
        trap: None,
        trace: None,
    };
    interpreter.execute();
    interpreter.finish()
}

/// Run the program and also return the trace text (events + locals).
pub fn run_with_trace(program: &hir::Program) -> (RunResult, String) {
    let mut interpreter = Interpreter {
        program,
        stdout: String::new(),
        trap: None,
        trace: Some(String::new()),
    };
    interpreter.execute();
    let trace = interpreter.trace.take().unwrap_or_default();
    (interpreter.finish(), trace)
}

impl Interpreter<'_> {
    fn finish(self) -> RunResult {
        if let Some(trap) = self.trap {
            RunResult::Trap {
                stdout: self.stdout,
                trap,
            }
        } else {
            RunResult::Ok {
                stdout: self.stdout,
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Flow {
    Normal,
    Return(Value),
    Break,
    Continue,
}

struct Interpreter<'a> {
    program: &'a hir::Program,
    stdout: String,
    trap: Option<Trap>,
    trace: Option<String>,
}

impl<'a> Interpreter<'a> {
    fn execute(&mut self) {
        let main = self.program.main;
        if let Err(trap) = self.call_function(main, Vec::new(), 0) {
            self.trap = Some(trap);
        }
    }

    fn trace_line(&mut self, line: &str) {
        if let Some(trace) = &mut self.trace {
            trace.push_str(line);
            trace.push('\n');
        }
    }

    fn indent(depth: usize) -> String {
        "  ".repeat(depth)
    }

    fn format_locals(function: &Function, env: &[Option<Value>]) -> String {
        let mut parts = Vec::new();
        for (id, local) in function.locals.iter().enumerate() {
            if let Some(value) = env.get(id).and_then(|slot| slot.as_ref()) {
                parts.push(format!("{}={}", local.name, value.display_trace()));
            }
        }
        if parts.is_empty() {
            "(none)".to_string()
        } else {
            parts.join(", ")
        }
    }

    fn log_assign(&mut self, function: &Function, env: &[Option<Value>], local: u32, depth: usize) {
        let name = function.locals[local as usize].name.clone();
        let value = env[local as usize]
            .as_ref()
            .map(Value::display_trace)
            .unwrap_or_else(|| "?".to_string());
        let locals = Self::format_locals(function, env);
        let line = format!(
            "{}assign {name} = {value} | locals: {locals}",
            Self::indent(depth)
        );
        self.trace_line(&line);
    }

    fn call_function(
        &mut self,
        function_id: FunctionId,
        args: Vec<Value>,
        depth: usize,
    ) -> Result<Value, Trap> {
        let program = self.program;
        let function = &program.functions[function_id as usize];
        let mut env: Vec<Option<Value>> = vec![None; function.locals.len()];
        for (param, arg) in function.params.iter().zip(args.iter()) {
            env[*param as usize] = Some(arg.clone());
        }

        let args_text = args
            .iter()
            .map(Value::display_trace)
            .collect::<Vec<_>>()
            .join(", ");
        let locals = Self::format_locals(function, &env);
        let call_line = format!(
            "{}call {}({args_text}) | locals: {locals}",
            Self::indent(depth),
            function.name
        );
        self.trace_line(&call_line);

        let flow = self.exec_stmts(&function.body, function, &mut env, depth)?;
        let result = match flow {
            Flow::Return(value) => value,
            Flow::Normal => Value::None,
            Flow::Break | Flow::Continue => Value::None,
        };

        let locals = Self::format_locals(function, &env);
        let return_line = if result == Value::None {
            format!("{}return | locals: {locals}", Self::indent(depth))
        } else {
            format!(
                "{}return {} | locals: {locals}",
                Self::indent(depth),
                result.display_trace()
            )
        };
        self.trace_line(&return_line);
        Ok(result)
    }

    fn exec_stmts(
        &mut self,
        stmts: &'a [Stmt],
        function: &'a Function,
        env: &mut Vec<Option<Value>>,
        depth: usize,
    ) -> Result<Flow, Trap> {
        for stmt in stmts {
            match self.exec_stmt(stmt, function, env, depth)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_stmt(
        &mut self,
        stmt: &'a Stmt,
        function: &'a Function,
        env: &mut Vec<Option<Value>>,
        depth: usize,
    ) -> Result<Flow, Trap> {
        match stmt {
            Stmt::Assign { local, expr } => {
                let value = self.eval_expr(expr, function, env, depth)?;
                env[*local as usize] = Some(value);
                if self.trace.is_some() {
                    self.log_assign(function, env, *local, depth);
                }
                Ok(Flow::Normal)
            }
            Stmt::Expr(expr) => {
                let _ = self.eval_expr(expr, function, env, depth)?;
                Ok(Flow::Normal)
            }
            Stmt::Return { value, .. } => {
                let result = match value {
                    Some(expr) => self.eval_expr(expr, function, env, depth)?,
                    None => Value::None,
                };
                Ok(Flow::Return(result))
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let condition = self.eval_expr(cond, function, env, depth)?;
                match condition {
                    Value::Bool(true) => self.exec_stmts(then_body, function, env, depth),
                    Value::Bool(false) => match else_body {
                        Some(body) => self.exec_stmts(body, function, env, depth),
                        None => Ok(Flow::Normal),
                    },
                    _ => Ok(Flow::Normal),
                }
            }
            Stmt::While { cond, body } => {
                loop {
                    let condition = self.eval_expr(cond, function, env, depth)?;
                    match condition {
                        Value::Bool(true) => {}
                        _ => break,
                    }
                    match self.exec_stmts(body, function, env, depth)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::For {
                var,
                start,
                end,
                body,
                ..
            } => {
                let start_value = self.eval_expr(start, function, env, depth)?;
                let end_value = self.eval_expr(end, function, env, depth)?;
                let (Value::Int(mut index), Value::Int(end)) = (start_value, end_value) else {
                    return Ok(Flow::Normal);
                };
                while index < end {
                    env[*var as usize] = Some(Value::Int(index));
                    if self.trace.is_some() {
                        self.log_assign(function, env, *var, depth);
                    }
                    match self.exec_stmts(body, function, env, depth)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                    index += 1;
                }
                Ok(Flow::Normal)
            }
            Stmt::Break(_) => Ok(Flow::Break),
            Stmt::Continue(_) => Ok(Flow::Continue),
        }
    }

    fn eval_expr(
        &mut self,
        expr: &'a Expr,
        function: &'a Function,
        env: &mut Vec<Option<Value>>,
        depth: usize,
    ) -> Result<Value, Trap> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(value) => Ok(Value::Int(*value)),
            ExprKind::Bool(value) => Ok(Value::Bool(*value)),
            ExprKind::Str(value) => Ok(Value::Str(value.clone())),
            ExprKind::Local(local) => Ok(env[*local as usize].clone().unwrap_or(Value::None)),
            ExprKind::Unary { op, expr: inner } => {
                let value = self.eval_expr(inner, function, env, depth)?;
                match (op, value) {
                    (UnaryOp::Not, Value::Bool(flag)) => Ok(Value::Bool(!flag)),
                    (UnaryOp::Neg, Value::Int(number)) => number
                        .checked_neg()
                        .map(Value::Int)
                        .ok_or_else(|| Trap::new(TrapKind::OverflowNeg, span)),
                    _ => Ok(Value::None),
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                self.eval_binary(*op, lhs, rhs, span, function, env, depth)
            }
            ExprKind::Call { callee, args } => match callee {
                Callee::Print => {
                    let value = self.eval_expr(&args[0], function, env, depth)?;
                    match &value {
                        Value::Int(number) => {
                            self.stdout.push_str(&number.to_string());
                        }
                        Value::Bool(flag) => {
                            self.stdout.push_str(if *flag { "true" } else { "false" });
                        }
                        Value::Str(text) => self.stdout.push_str(text),
                        Value::None => {}
                    }
                    self.stdout.push('\n');
                    let line = format!("{}print {}", Self::indent(depth), value.display_trace());
                    self.trace_line(&line);
                    Ok(Value::None)
                }
                Callee::Function(function_id) => {
                    let mut call_args = Vec::with_capacity(args.len());
                    for arg in args {
                        call_args.push(self.eval_expr(arg, function, env, depth)?);
                    }
                    self.call_function(*function_id, call_args, depth + 1)
                }
            },
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_binary(
        &mut self,
        op: BinOp,
        lhs: &'a Expr,
        rhs: &'a Expr,
        span: crate::diag::Span,
        function: &'a Function,
        env: &mut Vec<Option<Value>>,
        depth: usize,
    ) -> Result<Value, Trap> {
        // Short-circuit operators evaluate the right side conditionally.
        match op {
            BinOp::And => {
                let left = self.eval_expr(lhs, function, env, depth)?;
                return match left {
                    Value::Bool(false) => Ok(Value::Bool(false)),
                    Value::Bool(true) => {
                        let right = self.eval_expr(rhs, function, env, depth)?;
                        Ok(right)
                    }
                    _ => Ok(Value::Bool(false)),
                };
            }
            BinOp::Or => {
                let left = self.eval_expr(lhs, function, env, depth)?;
                return match left {
                    Value::Bool(true) => Ok(Value::Bool(true)),
                    Value::Bool(false) => {
                        let right = self.eval_expr(rhs, function, env, depth)?;
                        Ok(right)
                    }
                    _ => Ok(Value::Bool(false)),
                };
            }
            _ => {}
        }

        let left = self.eval_expr(lhs, function, env, depth)?;
        let right = self.eval_expr(rhs, function, env, depth)?;
        match op {
            BinOp::Add => match (left, right) {
                (Value::Int(a), Value::Int(b)) => a
                    .checked_add(b)
                    .map(Value::Int)
                    .ok_or_else(|| Trap::new(TrapKind::OverflowAdd, span)),
                (Value::Str(a), Value::Str(b)) => {
                    let mut combined = a;
                    combined.push_str(&b);
                    Ok(Value::Str(combined))
                }
                _ => Ok(Value::None),
            },
            BinOp::Sub => match (left, right) {
                (Value::Int(a), Value::Int(b)) => a
                    .checked_sub(b)
                    .map(Value::Int)
                    .ok_or_else(|| Trap::new(TrapKind::OverflowSub, span)),
                _ => Ok(Value::None),
            },
            BinOp::Mul => match (left, right) {
                (Value::Int(a), Value::Int(b)) => a
                    .checked_mul(b)
                    .map(Value::Int)
                    .ok_or_else(|| Trap::new(TrapKind::OverflowMul, span)),
                _ => Ok(Value::None),
            },
            BinOp::Div => match (left, right) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(Trap::new(TrapKind::DivByZero, span));
                    }
                    a.checked_div(b)
                        .map(Value::Int)
                        .ok_or_else(|| Trap::new(TrapKind::OverflowDiv, span))
                }
                _ => Ok(Value::None),
            },
            BinOp::Mod => match (left, right) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(Trap::new(TrapKind::RemByZero, span));
                    }
                    a.checked_rem(b)
                        .map(Value::Int)
                        .ok_or_else(|| Trap::new(TrapKind::OverflowRem, span))
                }
                _ => Ok(Value::None),
            },
            BinOp::Eq => Ok(Value::Bool(left == right)),
            BinOp::Ne => Ok(Value::Bool(left != right)),
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(match op {
                    BinOp::Lt => a < b,
                    BinOp::Le => a <= b,
                    BinOp::Gt => a > b,
                    BinOp::Ge => a >= b,
                    _ => unreachable!(),
                })),
                _ => Ok(Value::Bool(false)),
            },
            BinOp::And | BinOp::Or => unreachable!(),
        }
    }
}

#[allow(dead_code)]
fn _ty_marker(_: Ty) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;
    use crate::resolve;

    fn compile(source: &str) -> hir::Program {
        let tokens = lexer::lex(source).unwrap();
        let program = parser::parse(&tokens).unwrap();
        resolve::resolve(&program, "<test>").unwrap()
    }

    #[test]
    fn interprets_arithmetic_and_calls() {
        let program = compile(
            "def add(a: Int, b: Int) -> Int:\n    return a + b\n\ndef main():\n    print(add(2, 3) * 4)\n",
        );
        let result = run(&program);
        assert_eq!(
            result,
            RunResult::Ok {
                stdout: "20\n".to_string()
            }
        );
    }

    #[test]
    fn short_circuits_and_avoids_trap() {
        let program = compile(
            "def main():\n    x = 0\n    if x != 0 and 10 / x > 0:\n        print(\"bad\")\n    if x == 0 or 10 / x > 0:\n        print(\"ok\")\n",
        );
        let result = run(&program);
        assert_eq!(result.stdout(), "ok\n");
        assert!(result.trap().is_none());
    }

    #[test]
    fn traps_match_shared_messages() {
        let program = compile(
            "def main():\n    print(\"before\")\n    x = 9223372036854775807\n    print(x + 1)\n",
        );
        let result = run(&program);
        assert_eq!(result.stdout(), "before\n");
        let trap = result.trap().expect("overflow trap");
        assert_eq!(trap.kind, TrapKind::OverflowAdd);
        assert_eq!(trap.span, crate::diag::Span::new(4, 13));
        assert_eq!(
            trap.message("<test>"),
            "<test>:4:13: runtime error: integer overflow in `+`"
        );

        let program = compile("def main():\n    print(1 % 0)\n");
        let result = run(&program);
        assert_eq!(result.trap().unwrap().kind, TrapKind::RemByZero);
    }

    #[test]
    fn interprets_loops_break_continue_and_strings() {
        let program = compile(
            "def main():\n    total = 0\n    for i in 0..10:\n        if i % 2 == 0:\n            continue\n        if i > 7:\n            break\n        total = total + i\n    print(total)\n    print(\"a\" + \"b\" == \"ab\")\n    print(not False)\n",
        );
        let result = run(&program);
        assert_eq!(result.stdout(), "16\ntrue\ntrue\n");
        assert!(result.trap().is_none());
    }

    #[test]
    fn trace_records_events_and_locals() {
        let program = compile(
            "def add(a: Int, b: Int) -> Int:\n    return a + b\n\ndef main():\n    x = add(2, 3)\n    print(x)\n",
        );
        let (result, trace) = run_with_trace(&program);
        assert_eq!(result.stdout(), "5\n");
        assert!(trace.contains("call main() | locals: (none)"));
        assert!(trace.contains("call add(2, 3) | locals: a=2, b=3"));
        assert!(trace.contains("assign x = 5 | locals: x=5"));
        assert!(trace.contains("print 5"));
        assert!(trace.contains("return 5 | locals: a=2, b=3"));
    }
}
