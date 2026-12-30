//! MIR trace/oracle interpreter.
//!
//! The interpreter consumes the same ownership-lowered MIR as LLVM codegen and
//! performs the same runtime checks (trapping `Int` arithmetic, division and
//! remainder by zero, `INT64_MIN / -1`, and list bounds). Trap messages are
//! formatted with the shared [`Trap::message`] helper, so native and
//! interpreted failures match exactly.
//!
//! Native execution is authoritative. The interpreter exists for `--trace`
//! (the `octo trace` subcommand) and differential oracle tests. It does not
//! reproduce the native runtime's allocation-leak check; ownership correctness
//! is validated by the native leak test instead.

use std::cell::RefCell;
use std::rc::Rc;

use crate::hir::{BinOp, Callee, FunctionId, LocalKind, Ty, TypeDefs, UnaryOp};
use crate::mir::{self, Arm, CallArg, Check, Init, Operand, OwnedVal, Place, RValue, Stmt};
use crate::trap::{Trap, TrapKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    List(Vec<Value>),
    /// Structural tuple value (D204).
    Tuple(Vec<Value>),
    Struct {
        name: String,
        fields: Vec<Value>,
    },
    Enum {
        ty: Ty,
        variant: u32,
        fields: Vec<Value>,
    },
    /// Fixed-width vector value (D114).
    Vector {
        elem: Ty,
        values: Vec<Value>,
    },
    None,
}

impl Value {
    fn display_trace(&self, defs: TypeDefs<'_>) -> String {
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
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.display_trace(defs)).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Tuple(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.display_trace(defs)).collect();
                format!("({})", parts.join(", "))
            }
            Value::Struct { name, fields } => {
                let parts: Vec<String> = fields.iter().map(|v| v.display_trace(defs)).collect();
                format!("{name}({})", parts.join(", "))
            }
            Value::Enum {
                ty,
                variant,
                fields,
            } => {
                let variant_name = defs
                    .variants(ty)
                    .and_then(|variants| variants.get(*variant as usize).map(|v| v.0.clone()))
                    .unwrap_or_else(|| format!("?{variant}"));
                let parts: Vec<String> = fields.iter().map(|v| v.display_trace(defs)).collect();
                match ty {
                    Ty::Option(_) | Ty::Result(_, _) => {
                        if parts.is_empty() {
                            variant_name
                        } else {
                            format!("{variant_name}({})", parts.join(", "))
                        }
                    }
                    _ => {
                        if parts.is_empty() {
                            format!("{}.{}", ty.display(), variant_name)
                        } else {
                            format!("{}.{}({})", ty.display(), variant_name, parts.join(", "))
                        }
                    }
                }
            }
            Value::Vector { elem, values } => {
                let parts: Vec<String> = values.iter().map(|v| v.display_trace(defs)).collect();
                format!(
                    "Vector[{}, {}]({})",
                    elem.display(),
                    values.len(),
                    parts.join(", ")
                )
            }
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

/// Run a specific function (used by the deterministic test runner).
pub fn run_function(program: &mir::Program, function: FunctionId) -> RunResult {
    let mut interpreter = Interpreter {
        program,
        defs: program.defs(),
        stdout: String::new(),
        trap: None,
        trace: None,
    };
    interpreter.execute_function(function);
    interpreter.finish()
}

/// Run the program silently, capturing program stdout and any runtime trap.
pub fn run(program: &mir::Program) -> RunResult {
    let mut interpreter = Interpreter {
        program,
        defs: program.defs(),
        stdout: String::new(),
        trap: None,
        trace: None,
    };
    interpreter.execute();
    interpreter.finish()
}

/// Run the program and also return the trace text (events + locals).
pub fn run_with_trace(program: &mir::Program) -> (RunResult, String) {
    let mut interpreter = Interpreter {
        program,
        defs: program.defs(),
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

type Slot = Rc<RefCell<Option<Value>>>;

enum RuntimeArg {
    Value(Value),
    Slot(Slot),
}

struct Interpreter<'a> {
    program: &'a mir::Program,
    defs: TypeDefs<'a>,
    stdout: String,
    trap: Option<Trap>,
    trace: Option<String>,
}

impl<'a> Interpreter<'a> {
    fn execute(&mut self) {
        let main = self.program.main;
        self.execute_function(main);
    }

    fn execute_function(&mut self, function: FunctionId) {
        if let Err(trap) = self.call_function(function, Vec::new(), 0) {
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

    fn format_locals(&self, function: &mir::Function, env: &[Slot]) -> String {
        let mut parts = Vec::new();
        for (id, local) in function.locals.iter().enumerate() {
            if local.hidden {
                continue;
            }
            let value = env.get(id).and_then(|slot| slot.borrow().clone());
            if let Some(value) = value {
                parts.push(format!("{}={}", local.name, value.display_trace(self.defs)));
            }
        }
        if parts.is_empty() {
            "(none)".to_string()
        } else {
            parts.join(", ")
        }
    }

    fn vector_print_text(values: &[Value]) -> String {
        let mut out = String::from("[");
        for (index, lane) in values.iter().enumerate() {
            if index > 0 {
                out.push_str(", ");
            }
            match lane {
                Value::Int(number) => out.push_str(&number.to_string()),
                Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
                _ => {}
            }
        }
        out.push(']');
        out
    }

    fn place_text(&self, place: &Place, function: &mir::Function, env: &[Slot]) -> String {
        match place {
            Place::Local(id) => function.locals[*id as usize].name.clone(),
            Place::Field {
                base,
                base_ty,
                field,
            } => {
                let base_text = self.place_text(base, function, env);
                let field_name = match base_ty {
                    Ty::Struct(name) => self
                        .defs
                        .struct_def(name)
                        .and_then(|def| def.fields.get(*field))
                        .map(|f| f.name.clone())
                        .unwrap_or_else(|| format!("?{field}")),
                    Ty::Tuple(_) => field.to_string(),
                    _ => format!("?{field}"),
                };
                format!("{base_text}.{field_name}")
            }
            Place::Index { base, index, .. } | Place::Lane { base, index, .. } => {
                let base_text = self.place_text(base, function, env);
                let index_text = match index {
                    Operand::Int(value) => value.to_string(),
                    Operand::Bool(value) => value.to_string(),
                    Operand::StrLit(value) => format!("{value:?}"),
                    Operand::Local(id) => self.read_local(env, *id).display_trace(self.defs),
                    Operand::Unit => "None".to_string(),
                };
                format!("{base_text}[{index_text}]")
            }
        }
    }

    fn log_place_assign(
        &mut self,
        function: &mir::Function,
        place: &Place,
        env: &[Slot],
        depth: usize,
        value_text: &str,
    ) {
        let name = self.place_text(place, function, env);
        let locals = self.format_locals(function, env);
        let line = format!(
            "{}assign {name} = {value_text} | locals: {locals}",
            Self::indent(depth)
        );
        self.trace_line(&line);
    }

    fn with_place_mut(
        &mut self,
        place: &Place,
        env: &[Slot],
        f: &mut dyn FnMut(&mut Value) -> Result<(), Trap>,
    ) -> Result<(), Trap> {
        match place {
            Place::Local(id) => {
                let mut slot = env[*id as usize].borrow_mut();
                match slot.as_mut() {
                    Some(value) => f(value),
                    None => Ok(()),
                }
            }
            Place::Field { base, field, .. } => {
                let field = *field;
                let mut inner = |base_value: &mut Value| -> Result<(), Trap> {
                    match base_value {
                        Value::Struct { fields, .. } => match fields.get_mut(field) {
                            Some(value) => f(value),
                            None => Ok(()),
                        },
                        Value::Tuple(items) => match items.get_mut(field) {
                            Some(value) => f(value),
                            None => Ok(()),
                        },
                        _ => Ok(()),
                    }
                };
                self.with_place_mut(base, env, &mut inner)
            }
            Place::Index {
                base, index, span, ..
            } => {
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                };
                let span = *span;
                let mut inner = |base_value: &mut Value| -> Result<(), Trap> {
                    match base_value {
                        Value::List(items) => {
                            if index < 0 || (index as usize) >= items.len() {
                                return Err(Trap::new(TrapKind::IndexOutOfBounds, span));
                            }
                            f(&mut items[index as usize])
                        }
                        _ => Err(Trap::new(TrapKind::IndexOutOfBounds, span)),
                    }
                };
                self.with_place_mut(base, env, &mut inner)
            }
            Place::Lane {
                base,
                index,
                elem_ty,
                lanes,
                span,
                ..
            } => {
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                if index < 0 || index >= i64::from(*lanes) {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                }
                let span = *span;
                let elem_ty = elem_ty.clone();
                let lanes = *lanes;
                let lane = index as usize;
                let mut inner = |base_value: &mut Value| -> Result<(), Trap> {
                    match base_value {
                        Value::Vector { elem, values }
                            if *elem == elem_ty && values.len() == lanes as usize =>
                        {
                            if lane >= values.len() {
                                return Err(Trap::new(TrapKind::LaneOutOfBounds, span));
                            }
                            f(&mut values[lane])
                        }
                        _ => Err(Trap::new(TrapKind::LaneOutOfBounds, span)),
                    }
                };
                self.with_place_mut(base, env, &mut inner)
            }
        }
    }

    fn assign_place(&mut self, place: &Place, value: Value, env: &[Slot]) -> Result<(), Trap> {
        let mut pending = Some(value);
        let mut set = |slot: &mut Value| -> Result<(), Trap> {
            if let Some(value) = pending.take() {
                *slot = value;
            }
            Ok(())
        };
        self.with_place_mut(place, env, &mut set)
    }

    fn log_assign(&mut self, function: &mir::Function, env: &[Slot], local: u32, depth: usize) {
        let local_def = &function.locals[local as usize];
        if local_def.hidden {
            return;
        }
        let name = local_def.name.clone();
        let value = env[local as usize]
            .borrow()
            .as_ref()
            .map(|v| v.display_trace(self.defs))
            .unwrap_or_else(|| "?".to_string());
        let locals = self.format_locals(function, env);
        let line = format!(
            "{}assign {name} = {value} | locals: {locals}",
            Self::indent(depth)
        );
        self.trace_line(&line);
    }

    fn read_local(&self, env: &[Slot], id: u32) -> Value {
        env[id as usize].borrow().clone().unwrap_or(Value::None)
    }

    fn take_local(&mut self, env: &[Slot], id: u32) -> Value {
        env[id as usize].borrow_mut().take().unwrap_or(Value::None)
    }

    fn call_function(
        &mut self,
        function_id: FunctionId,
        args: Vec<RuntimeArg>,
        depth: usize,
    ) -> Result<Value, Trap> {
        let program = self.program;
        let function = &program.functions[function_id as usize];
        let mut env: Vec<Slot> = (0..function.locals.len())
            .map(|_| Rc::new(RefCell::new(None)))
            .collect();
        let mut arg_display = Vec::with_capacity(args.len());
        for arg in &args {
            match arg {
                RuntimeArg::Value(value) => arg_display.push(value.clone()),
                RuntimeArg::Slot(slot) => {
                    arg_display.push(slot.borrow().clone().unwrap_or(Value::None))
                }
            }
        }
        for (param, param_def_id) in function.params.iter().enumerate() {
            let Some(arg) = args.get(param) else {
                break;
            };
            let _ = param_def_id;
            match arg {
                RuntimeArg::Slot(slot) => {
                    env[param as usize] = slot.clone();
                }
                RuntimeArg::Value(value) => {
                    env[param as usize] = Rc::new(RefCell::new(Some(value.clone())));
                }
            }
        }

        let args_text = arg_display
            .iter()
            .map(|v| v.display_trace(self.defs))
            .collect::<Vec<_>>()
            .join(", ");
        let locals = self.format_locals(function, &env);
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

        let locals = self.format_locals(function, &env);
        let return_line = if result == Value::None {
            format!("{}return | locals: {locals}", Self::indent(depth))
        } else {
            format!(
                "{}return {} | locals: {locals}",
                Self::indent(depth),
                result.display_trace(self.defs)
            )
        };
        self.trace_line(&return_line);
        Ok(result)
    }

    fn exec_stmts(
        &mut self,
        stmts: &'a [Stmt],
        function: &'a mir::Function,
        env: &mut Vec<Slot>,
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
        function: &'a mir::Function,
        env: &mut Vec<Slot>,
        depth: usize,
    ) -> Result<Flow, Trap> {
        match stmt {
            Stmt::Assign { local, value } => {
                let result = self.eval_rvalue(value, function, env, depth)?;
                *env[*local as usize].borrow_mut() = Some(result);
                if self.trace.is_some() {
                    self.log_assign(function, env, *local, depth);
                }
                Ok(Flow::Normal)
            }
            Stmt::AssignPlace { place, value, .. } => {
                let result = self.eval_rvalue(value, function, env, depth)?;
                let value_text = result.display_trace(self.defs);
                self.assign_place(place, result, env)?;
                if self.trace.is_some() {
                    self.log_place_assign(function, place, env, depth, &value_text);
                }
                Ok(Flow::Normal)
            }
            Stmt::Swap { left, right, .. } => {
                let left_value = self.eval_place(left, env)?;
                let right_value = self.eval_place(right, env)?;
                self.assign_place(left, right_value, env)?;
                self.assign_place(right, left_value, env)?;
                if self.trace.is_some() {
                    let left_text = self.place_text(left, function, env);
                    let right_text = self.place_text(right, function, env);
                    let locals = self.format_locals(function, env);
                    let line = format!(
                        "{}swap {left_text} <-> {right_text} | locals: {locals}",
                        Self::indent(depth)
                    );
                    self.trace_line(&line);
                }
                Ok(Flow::Normal)
            }
            Stmt::Destructure { value, targets, .. } => {
                let result = self.eval_rvalue(value, function, env, depth)?;
                for target in targets {
                    let leaf = tuple_leaf(&result, &target.path)
                        .cloned()
                        .unwrap_or(Value::None);
                    if let Some(local) = target.local {
                        *env[local as usize].borrow_mut() = Some(leaf);
                        if self.trace.is_some() {
                            self.log_assign(function, env, local, depth);
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::CompoundAssign {
                place,
                op,
                value,
                span,
                ..
            } => {
                let rhs = self.eval_rvalue(value, function, env, depth)?;
                let old = self.eval_place(place, env)?;
                let result =
                    if matches!(old, Value::Vector { .. }) || matches!(rhs, Value::Vector { .. }) {
                        self.eval_vector_binary(*op, old, rhs, *span)?
                    } else {
                        self.eval_binary(*op, old, rhs, *span)?
                    };
                let value_text = result.display_trace(self.defs);
                self.assign_place(place, result, env)?;
                if self.trace.is_some() {
                    match place {
                        Place::Local(id) => self.log_assign(function, env, *id, depth),
                        _ => self.log_place_assign(function, place, env, depth, &value_text),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Expr(value) => {
                let _ = self.eval_rvalue(value, function, env, depth)?;
                Ok(Flow::Normal)
            }
            Stmt::Drop(local) => {
                let dropped = env[*local as usize].borrow_mut().take();
                let _ = dropped;
                Ok(Flow::Normal)
            }
            Stmt::Return { value, span } => {
                let result = match value {
                    Some(operand) => {
                        let ret_ty = function.ret_ty.clone();
                        if self.defs.is_copy(&ret_ty) {
                            self.eval_operand(operand, env)?
                        } else {
                            match operand {
                                Operand::Local(id) => self.take_local(env, *id),
                                other => self.eval_operand(other, env)?,
                            }
                        }
                    }
                    None => Value::None,
                };
                let _ = span;
                Ok(Flow::Return(result))
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let condition = self.eval_operand(cond, env)?;
                match condition {
                    Value::Bool(true) => self.exec_stmts(then_body, function, env, depth),
                    Value::Bool(false) => self.exec_stmts(else_body, function, env, depth),
                    _ => Ok(Flow::Normal),
                }
            }
            Stmt::Loop { body } => loop {
                match self.exec_stmts(body, function, env, depth)? {
                    Flow::Normal | Flow::Continue => {}
                    Flow::Break => return Ok(Flow::Normal),
                    Flow::Return(value) => return Ok(Flow::Return(value)),
                }
            },
            Stmt::ForRange {
                var,
                start,
                end,
                body,
                ..
            } => {
                let start_value = self.eval_operand(start, env)?;
                let end_value = self.eval_operand(end, env)?;
                let (Value::Int(mut index), Value::Int(end)) = (start_value, end_value) else {
                    return Ok(Flow::Normal);
                };
                while index < end {
                    *env[*var as usize].borrow_mut() = Some(Value::Int(index));
                    if self.trace.is_some() {
                        self.log_assign(function, env, *var, depth);
                    }
                    match self.exec_stmts(body, function, env, depth)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                    index = index.wrapping_add(1);
                }
                Ok(Flow::Normal)
            }
            Stmt::ForList {
                var, list, body, ..
            } => {
                let list_value = self.read_local(env, *list);
                let Value::List(items) = list_value else {
                    return Ok(Flow::Normal);
                };
                for item in items {
                    *env[*var as usize].borrow_mut() = Some(item);
                    if self.trace.is_some() {
                        self.log_assign(function, env, *var, depth);
                    }
                    match self.exec_stmts(body, function, env, depth)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Match {
                scrutinee,
                ty,
                arms,
                span,
            } => {
                let value = self.read_local(env, *scrutinee);
                let Value::Enum {
                    variant, fields, ..
                } = value
                else {
                    let _ = (ty, span);
                    return Ok(Flow::Normal);
                };
                let Some(arm) = arms.iter().find(|arm| arm.variant == variant) else {
                    let _ = span;
                    return Ok(Flow::Normal);
                };
                for (binding, field) in arm.bindings.iter().zip(fields.into_iter()) {
                    *env[*binding as usize].borrow_mut() = Some(field);
                    if self.trace.is_some() {
                        self.log_assign(function, env, *binding, depth);
                    }
                }
                self.exec_arm(arm, function, env, depth)
            }
            Stmt::Break(_) => Ok(Flow::Break),
            Stmt::Continue(_) => Ok(Flow::Continue),
            Stmt::Check(check) => self.exec_check(check, env),
        }
    }

    fn exec_check(&mut self, check: &Check, env: &[Slot]) -> Result<Flow, Trap> {
        let value = self.eval_operand(&check.cond, env)?;
        match value {
            Value::Bool(true) => Ok(Flow::Normal),
            Value::Bool(false) => Err(Trap::check(
                check.kind,
                check.span,
                &check.function,
                &check.clause,
            )),
            _ => Ok(Flow::Normal),
        }
    }

    fn exec_arm(
        &mut self,
        arm: &'a Arm,
        function: &'a mir::Function,
        env: &mut Vec<Slot>,
        depth: usize,
    ) -> Result<Flow, Trap> {
        self.exec_stmts(&arm.body, function, env, depth)
    }

    fn eval_operand(&mut self, operand: &Operand, env: &[Slot]) -> Result<Value, Trap> {
        match operand {
            Operand::Int(value) => Ok(Value::Int(*value)),
            Operand::Bool(value) => Ok(Value::Bool(*value)),
            Operand::StrLit(value) => Ok(Value::Str(value.clone())),
            Operand::Local(id) => Ok(self.read_local(env, *id)),
            Operand::Unit => Ok(Value::None),
        }
    }

    fn eval_owned(&mut self, owned: &OwnedVal, env: &[Slot]) -> Value {
        match owned {
            OwnedVal::Local(id) => self.take_local(env, *id),
            OwnedVal::StrLit(value) => Value::Str(value.clone()),
        }
    }

    fn eval_init(&mut self, init: &Init, env: &[Slot]) -> Result<Value, Trap> {
        match init {
            Init::Copy(operand) => self.eval_operand(operand, env),
            Init::Owned(owned) => Ok(self.eval_owned(owned, env)),
        }
    }

    fn eval_place(&mut self, place: &Place, env: &[Slot]) -> Result<Value, Trap> {
        match place {
            Place::Local(id) => Ok(self.read_local(env, *id)),
            Place::Field { base, field, .. } => {
                let base_value = self.eval_place(base, env)?;
                match base_value {
                    Value::Struct { fields, .. } => {
                        Ok(fields.get(*field).cloned().unwrap_or(Value::None))
                    }
                    Value::Tuple(items) => Ok(items.get(*field).cloned().unwrap_or(Value::None)),
                    other => Ok(other),
                }
            }
            Place::Index {
                base,
                index,
                elem_ty,
                span,
                ..
            } => {
                let base_value = self.eval_place(base, env)?;
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                };
                let Value::List(items) = base_value else {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                };
                if index < 0 || (index as usize) >= items.len() {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                }
                let _ = elem_ty;
                Ok(items[index as usize].clone())
            }
            Place::Lane {
                base,
                index,
                elem_ty,
                lanes,
                span,
                ..
            } => {
                let base_value = self.eval_place(base, env)?;
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                let Value::Vector { values, .. } = base_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                let _ = elem_ty;
                if index < 0 || index >= i64::from(*lanes) || index as usize >= values.len() {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                }
                Ok(values[index as usize].clone())
            }
        }
    }

    fn eval_rvalue(
        &mut self,
        rv: &'a RValue,
        function: &'a mir::Function,
        env: &mut Vec<Slot>,
        depth: usize,
    ) -> Result<Value, Trap> {
        match rv {
            RValue::Copy(operand) => self.eval_operand(operand, env),
            RValue::StrLit(value) => Ok(Value::Str(value.clone())),
            RValue::MoveLocal(id) => Ok(self.take_local(env, *id)),
            RValue::Clone { place, .. } => self.eval_place(place, env),
            RValue::Unary { op, operand, span } => {
                let value = self.eval_operand(operand, env)?;
                match (op, value) {
                    (UnaryOp::Not, Value::Bool(flag)) => Ok(Value::Bool(!flag)),
                    (UnaryOp::Neg, Value::Int(number)) => number
                        .checked_neg()
                        .map(Value::Int)
                        .ok_or_else(|| Trap::new(TrapKind::OverflowNeg, *span)),
                    (UnaryOp::Not, Value::Vector { elem, values }) if elem == Ty::Bool => {
                        let mut out = Vec::with_capacity(values.len());
                        for lane in values {
                            let Value::Bool(flag) = lane else {
                                return Ok(Value::None);
                            };
                            out.push(Value::Bool(!flag));
                        }
                        Ok(Value::Vector {
                            elem: Ty::Bool,
                            values: out,
                        })
                    }
                    (UnaryOp::Neg, Value::Vector { elem, values }) if elem == Ty::Int => {
                        let mut out = Vec::with_capacity(values.len());
                        for lane in values {
                            let Value::Int(number) = lane else {
                                return Ok(Value::None);
                            };
                            out.push(Value::Int(
                                number
                                    .checked_neg()
                                    .ok_or_else(|| Trap::new(TrapKind::OverflowNeg, *span))?,
                            ));
                        }
                        Ok(Value::Vector {
                            elem: Ty::Int,
                            values: out,
                        })
                    }
                    _ => Ok(Value::None),
                }
            }
            RValue::Binary {
                op, lhs, rhs, span, ..
            } => {
                let left = self.eval_operand(lhs, env)?;
                let right = self.eval_operand(rhs, env)?;
                if matches!(left, Value::Vector { .. }) || matches!(right, Value::Vector { .. }) {
                    self.eval_vector_binary(*op, left, right, *span)
                } else {
                    self.eval_binary(*op, left, right, *span)
                }
            }
            RValue::VectorLit {
                elem_ty,
                lanes,
                elems,
            } => {
                let mut values = Vec::with_capacity(elems.len());
                for elem in elems {
                    values.push(self.eval_operand(elem, env)?);
                }
                if values.len() != *lanes as usize {
                    return Ok(Value::None);
                }
                Ok(Value::Vector {
                    elem: elem_ty.clone(),
                    values,
                })
            }
            RValue::VectorSplat {
                elem_ty,
                lanes,
                value,
            } => {
                let scalar = self.eval_operand(value, env)?;
                Ok(Value::Vector {
                    elem: elem_ty.clone(),
                    values: vec![scalar; *lanes as usize],
                })
            }
            RValue::LaneExtract {
                vector,
                index,
                lanes,
                span,
                ..
            } => {
                let vector_value = self.eval_operand(vector, env)?;
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                let Value::Vector { values, .. } = vector_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                if index < 0 || index >= i64::from(*lanes) || index as usize >= values.len() {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                }
                Ok(values[index as usize].clone())
            }
            RValue::LaneInsert {
                vector,
                index,
                value,
                elem_ty,
                lanes,
                span,
            } => {
                let vector_value = self.eval_operand(vector, env)?;
                let index_value = self.eval_operand(index, env)?;
                let new_value = self.eval_operand(value, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                let Value::Vector { values, .. } = vector_value else {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                };
                if index < 0 || index >= i64::from(*lanes) || index as usize >= values.len() {
                    return Err(Trap::new(TrapKind::LaneOutOfBounds, *span));
                }
                let mut values = values;
                values[index as usize] = new_value;
                Ok(Value::Vector {
                    elem: elem_ty.clone(),
                    values,
                })
            }
            RValue::VectorSelect {
                mask,
                if_true,
                if_false,
                elem_ty,
                lanes,
            } => {
                let mask_value = self.eval_operand(mask, env)?;
                let true_value = self.eval_operand(if_true, env)?;
                let false_value = self.eval_operand(if_false, env)?;
                let (
                    Value::Vector {
                        values: mask_lanes, ..
                    },
                    Value::Vector {
                        values: true_lanes, ..
                    },
                    Value::Vector {
                        values: false_lanes,
                        ..
                    },
                ) = (mask_value, true_value, false_value)
                else {
                    return Ok(Value::None);
                };
                if mask_lanes.len() != *lanes as usize
                    || true_lanes.len() != *lanes as usize
                    || false_lanes.len() != *lanes as usize
                {
                    return Ok(Value::None);
                }
                let mut values = Vec::with_capacity(*lanes as usize);
                for ((flag, t), f) in mask_lanes
                    .iter()
                    .zip(true_lanes.iter())
                    .zip(false_lanes.iter())
                {
                    let Value::Bool(flag) = flag else {
                        return Ok(Value::None);
                    };
                    values.push(if *flag { t.clone() } else { f.clone() });
                }
                Ok(Value::Vector {
                    elem: elem_ty.clone(),
                    values,
                })
            }
            RValue::VectorAny { mask, .. } => {
                let mask_value = self.eval_operand(mask, env)?;
                let Value::Vector { values, .. } = mask_value else {
                    return Ok(Value::None);
                };
                for lane in &values {
                    let Value::Bool(flag) = lane else {
                        return Ok(Value::None);
                    };
                    if *flag {
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            RValue::VectorAll { mask, .. } => {
                let mask_value = self.eval_operand(mask, env)?;
                let Value::Vector { values, .. } = mask_value else {
                    return Ok(Value::None);
                };
                for lane in &values {
                    let Value::Bool(flag) = lane else {
                        return Ok(Value::None);
                    };
                    if !*flag {
                        return Ok(Value::Bool(false));
                    }
                }
                Ok(Value::Bool(true))
            }
            RValue::VectorReduceAdd { vector, span, .. } => {
                let vector_value = self.eval_operand(vector, env)?;
                let Value::Vector { values, .. } = vector_value else {
                    return Ok(Value::None);
                };
                let mut total: i64 = 0;
                for (index, lane) in values.iter().enumerate() {
                    let Value::Int(number) = lane else {
                        return Ok(Value::None);
                    };
                    if index == 0 {
                        total = *number;
                    } else {
                        total = total
                            .checked_add(*number)
                            .ok_or_else(|| Trap::new(TrapKind::OverflowAdd, *span))?;
                    }
                }
                Ok(Value::Int(total))
            }
            RValue::VectorReduceMin { vector, .. } => {
                let vector_value = self.eval_operand(vector, env)?;
                let Value::Vector { values, .. } = vector_value else {
                    return Ok(Value::None);
                };
                let mut best = None;
                for lane in &values {
                    let Value::Int(number) = lane else {
                        return Ok(Value::None);
                    };
                    best = Some(match best {
                        Some(current) if current <= *number => current,
                        _ => *number,
                    });
                }
                match best {
                    Some(value) => Ok(Value::Int(value)),
                    None => Ok(Value::None),
                }
            }
            RValue::VectorReduceMax { vector, .. } => {
                let vector_value = self.eval_operand(vector, env)?;
                let Value::Vector { values, .. } = vector_value else {
                    return Ok(Value::None);
                };
                let mut best = None;
                for lane in &values {
                    let Value::Int(number) = lane else {
                        return Ok(Value::None);
                    };
                    best = Some(match best {
                        Some(current) if current >= *number => current,
                        _ => *number,
                    });
                }
                match best {
                    Some(value) => Ok(Value::Int(value)),
                    None => Ok(Value::None),
                }
            }
            RValue::VectorMin { lhs, rhs, lanes } => {
                let lhs_value = self.eval_operand(lhs, env)?;
                let rhs_value = self.eval_operand(rhs, env)?;
                let (
                    Value::Vector {
                        values: lhs_lanes, ..
                    },
                    Value::Vector {
                        values: rhs_lanes, ..
                    },
                ) = (lhs_value, rhs_value)
                else {
                    return Ok(Value::None);
                };
                if lhs_lanes.len() != *lanes as usize || rhs_lanes.len() != *lanes as usize {
                    return Ok(Value::None);
                }
                let mut values = Vec::with_capacity(*lanes as usize);
                for (a, b) in lhs_lanes.iter().zip(rhs_lanes.iter()) {
                    let (Value::Int(a), Value::Int(b)) = (a, b) else {
                        return Ok(Value::None);
                    };
                    values.push(Value::Int((*a).min(*b)));
                }
                Ok(Value::Vector {
                    elem: Ty::Int,
                    values,
                })
            }
            RValue::VectorMax { lhs, rhs, lanes } => {
                let lhs_value = self.eval_operand(lhs, env)?;
                let rhs_value = self.eval_operand(rhs, env)?;
                let (
                    Value::Vector {
                        values: lhs_lanes, ..
                    },
                    Value::Vector {
                        values: rhs_lanes, ..
                    },
                ) = (lhs_value, rhs_value)
                else {
                    return Ok(Value::None);
                };
                if lhs_lanes.len() != *lanes as usize || rhs_lanes.len() != *lanes as usize {
                    return Ok(Value::None);
                }
                let mut values = Vec::with_capacity(*lanes as usize);
                for (a, b) in lhs_lanes.iter().zip(rhs_lanes.iter()) {
                    let (Value::Int(a), Value::Int(b)) = (a, b) else {
                        return Ok(Value::None);
                    };
                    values.push(Value::Int((*a).max(*b)));
                }
                Ok(Value::Vector {
                    elem: Ty::Int,
                    values,
                })
            }
            RValue::VectorReverse {
                vector,
                elem_ty,
                lanes,
            } => {
                let vector_value = self.eval_operand(vector, env)?;
                let Value::Vector { mut values, .. } = vector_value else {
                    return Ok(Value::None);
                };
                if values.len() != *lanes as usize {
                    return Ok(Value::None);
                }
                values.reverse();
                Ok(Value::Vector {
                    elem: elem_ty.clone(),
                    values,
                })
            }
            RValue::Call { callee, args, .. } => self.eval_call(callee, args, function, env, depth),
            RValue::Print { arg } => {
                let value = self.eval_operand(arg, env)?;
                match &value {
                    Value::Int(number) => self.stdout.push_str(&number.to_string()),
                    Value::Bool(flag) => self.stdout.push_str(if *flag { "true" } else { "false" }),
                    Value::Str(text) => self.stdout.push_str(text),
                    Value::Vector { values, .. } => {
                        self.stdout.push_str(&Self::vector_print_text(values));
                    }
                    _ => {}
                }
                self.stdout.push('\n');
                let line = format!(
                    "{}print {}",
                    Self::indent(depth),
                    value.display_trace(self.defs)
                );
                self.trace_line(&line);
                Ok(Value::None)
            }
            RValue::IsVariant { value, variant, .. } => {
                let inner = self.eval_operand(value, env)?;
                Ok(Value::Bool(
                    matches!(inner, Value::Enum { variant: v, .. } if v == *variant),
                ))
            }
            RValue::Len { operand } => {
                let value = self.eval_operand(operand, env)?;
                match value {
                    Value::Str(text) => Ok(Value::Int(text.len() as i64)),
                    Value::List(items) => Ok(Value::Int(items.len() as i64)),
                    _ => Ok(Value::Int(0)),
                }
            }
            RValue::ParallelMap {
                worker,
                count,
                context,
                span,
            } => {
                let count_value = self.eval_operand(count, env)?;
                let context_value = match context {
                    Some(context) => Some(self.eval_operand(context, env)?),
                    None => None,
                };
                let Value::Int(count) = count_value else {
                    return Err(Trap::new(TrapKind::ParallelCount, *span));
                };
                if count < 0 || count > i64::MAX / 8 {
                    return Err(Trap::new(TrapKind::ParallelCount, *span));
                }
                let mut items = Vec::with_capacity(count as usize);
                for index in 0..count {
                    let mut args = vec![RuntimeArg::Value(Value::Int(index))];
                    if let Some(context_value) = &context_value {
                        args.push(RuntimeArg::Value(context_value.clone()));
                    }
                    let value = self.call_function(*worker, args, depth + 1)?;
                    let Value::Int(value) = value else {
                        return Ok(Value::None);
                    };
                    items.push(Value::Int(value));
                }
                Ok(Value::List(items))
            }
            RValue::ListLit { elems, .. } => {
                let mut items = Vec::with_capacity(elems.len());
                for init in elems {
                    items.push(self.eval_init(init, env)?);
                }
                Ok(Value::List(items))
            }
            RValue::TupleLit { elems, .. } => {
                let mut items = Vec::with_capacity(elems.len());
                for init in elems {
                    items.push(self.eval_init(init, env)?);
                }
                Ok(Value::Tuple(items))
            }
            RValue::StructLit {
                struct_name,
                fields,
            } => {
                let mut values = Vec::with_capacity(fields.len());
                for init in fields {
                    values.push(self.eval_init(init, env)?);
                }
                Ok(Value::Struct {
                    name: struct_name.clone(),
                    fields: values,
                })
            }
            RValue::EnumLit {
                ty,
                variant,
                fields,
            } => {
                let mut values = Vec::with_capacity(fields.len());
                for init in fields {
                    values.push(self.eval_init(init, env)?);
                }
                Ok(Value::Enum {
                    ty: ty.clone(),
                    variant: *variant,
                    fields: values,
                })
            }
            RValue::Field { base, field, .. } => {
                let base_value = self.eval_place(base, env)?;
                match base_value {
                    Value::Struct { fields, .. } => {
                        Ok(fields.get(*field).cloned().unwrap_or(Value::None))
                    }
                    Value::Tuple(items) => Ok(items.get(*field).cloned().unwrap_or(Value::None)),
                    other => Ok(other),
                }
            }
            RValue::Index {
                base, index, span, ..
            } => {
                let base_value = self.eval_place(base, env)?;
                let index_value = self.eval_operand(index, env)?;
                let Value::Int(index) = index_value else {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                };
                let Value::List(items) = base_value else {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                };
                if index < 0 || (index as usize) >= items.len() {
                    return Err(Trap::new(TrapKind::IndexOutOfBounds, *span));
                }
                Ok(items[index as usize].clone())
            }
        }
    }

    fn eval_call(
        &mut self,
        callee: &Callee,
        args: &[CallArg],
        function: &'a mir::Function,
        env: &mut Vec<Slot>,
        depth: usize,
    ) -> Result<Value, Trap> {
        match callee {
            Callee::Function(function_id) => {
                let mut runtime_args = Vec::with_capacity(args.len());
                let mut writebacks: Vec<(Place, Slot)> = Vec::new();
                for arg in args {
                    match arg {
                        CallArg::Value(operand) => {
                            runtime_args.push(RuntimeArg::Value(self.eval_operand(operand, env)?));
                        }
                        CallArg::Owned(owned) => {
                            runtime_args.push(RuntimeArg::Value(self.eval_owned(owned, env)));
                        }
                        CallArg::Ref { local, .. } => {
                            runtime_args.push(RuntimeArg::Slot(env[*local as usize].clone()));
                        }
                        CallArg::PlaceRef { place, mutable } => {
                            let value = self.eval_place(place, env)?;
                            let slot = Rc::new(RefCell::new(Some(value)));
                            runtime_args.push(RuntimeArg::Slot(slot.clone()));
                            if *mutable {
                                writebacks.push((place.clone(), slot));
                            }
                        }
                    }
                }
                let _ = function;
                let result = self.call_function(*function_id, runtime_args, depth + 1)?;
                for (place, slot) in writebacks {
                    let value = slot.borrow().clone().unwrap_or(Value::None);
                    self.assign_place(&place, value, env)?;
                }
                Ok(result)
            }
            Callee::TraitMethod { .. } => {
                unreachable!("trait method calls are monomorphized before interpretation")
            }
            Callee::Extern(extern_id) => {
                let extern_fn = &self.program.externs[*extern_id as usize];
                let name = extern_fn.name.clone();
                let span = extern_fn.span;
                // Evaluate arguments first so argument traps match native
                // evaluation order; the call itself has no interpreter body.
                for arg in args {
                    match arg {
                        CallArg::Value(operand) => {
                            let _ = self.eval_operand(operand, env)?;
                        }
                        CallArg::Owned(owned) => {
                            let _ = self.eval_owned(owned, env);
                        }
                        CallArg::Ref { local, .. } => {
                            let _ = self.read_local(env, *local);
                        }
                        CallArg::PlaceRef { .. } => {
                            unreachable!("place-ref call args only target octo functions")
                        }
                    }
                }
                Err(Trap {
                    kind: TrapKind::ExternalCall,
                    span,
                    detail: Some(format!(
                        "external function `{name}` cannot be called by the interpreter; use native execution"
                    )),
                })
            }
            Callee::Print => {
                if let Some(arg) = args.first() {
                    let value = match arg {
                        CallArg::Value(operand) => self.eval_operand(operand, env)?,
                        CallArg::Owned(owned) => self.eval_owned(owned, env),
                        CallArg::Ref { local, .. } => self.read_local(env, *local),
                        CallArg::PlaceRef { .. } => {
                            unreachable!("place-ref call args only target octo functions")
                        }
                    };
                    match &value {
                        Value::Int(number) => self.stdout.push_str(&number.to_string()),
                        Value::Bool(flag) => {
                            self.stdout.push_str(if *flag { "true" } else { "false" })
                        }
                        Value::Str(text) => self.stdout.push_str(text),
                        Value::Vector { values, .. } => {
                            self.stdout.push_str(&Self::vector_print_text(values));
                        }
                        _ => {}
                    }
                    self.stdout.push('\n');
                    let line = format!(
                        "{}print {}",
                        Self::indent(depth),
                        value.display_trace(self.defs)
                    );
                    self.trace_line(&line);
                }
                Ok(Value::None)
            }
            Callee::Len => {
                let value = match args.first() {
                    Some(CallArg::Value(operand)) => self.eval_operand(operand, env)?,
                    Some(CallArg::Owned(owned)) => self.eval_owned(owned, env),
                    Some(CallArg::Ref { local, .. }) => self.read_local(env, *local),
                    Some(CallArg::PlaceRef { .. }) => {
                        unreachable!("place-ref call args only target octo functions")
                    }
                    None => Value::None,
                };
                match value {
                    Value::Str(text) => Ok(Value::Int(text.len() as i64)),
                    Value::List(items) => Ok(Value::Int(items.len() as i64)),
                    _ => Ok(Value::Int(0)),
                }
            }
            Callee::VectorSplat
            | Callee::VectorLane
            | Callee::VectorWithLane
            | Callee::VectorSelect
            | Callee::VectorAny
            | Callee::VectorAll
            | Callee::VectorReduceAdd
            | Callee::VectorReduceMin
            | Callee::VectorReduceMax
            | Callee::VectorMin
            | Callee::VectorMax
            | Callee::VectorReverse
            | Callee::VectorLen => {
                unreachable!("vector builtins lower to dedicated MIR rvalues")
            }
            Callee::ParallelMap(_) => {
                unreachable!("parallel_map lowers to a dedicated MIR rvalue")
            }
        }
    }

    fn eval_vector_binary(
        &mut self,
        op: BinOp,
        left: Value,
        right: Value,
        span: crate::diag::Span,
    ) -> Result<Value, Trap> {
        let (
            Value::Vector {
                elem: left_elem,
                values: left_values,
            },
            Value::Vector {
                elem: right_elem,
                values: right_values,
            },
        ) = (left, right)
        else {
            return Ok(Value::None);
        };
        if left_elem != right_elem || left_values.len() != right_values.len() {
            return Ok(Value::None);
        }
        let lanes = left_values.len();
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod
                if left_elem == Ty::Int =>
            {
                let mut out = Vec::with_capacity(lanes);
                for (left_lane, right_lane) in left_values.iter().zip(right_values.iter()) {
                    let (Value::Int(a), Value::Int(b)) = (left_lane, right_lane) else {
                        return Ok(Value::None);
                    };
                    let result = match op {
                        BinOp::Add => a
                            .checked_add(*b)
                            .ok_or_else(|| Trap::new(TrapKind::OverflowAdd, span))?,
                        BinOp::Sub => a
                            .checked_sub(*b)
                            .ok_or_else(|| Trap::new(TrapKind::OverflowSub, span))?,
                        BinOp::Mul => a
                            .checked_mul(*b)
                            .ok_or_else(|| Trap::new(TrapKind::OverflowMul, span))?,
                        BinOp::Div => {
                            if *b == 0 {
                                return Err(Trap::new(TrapKind::DivByZero, span));
                            }
                            a.checked_div(*b)
                                .ok_or_else(|| Trap::new(TrapKind::OverflowDiv, span))?
                        }
                        BinOp::Mod => {
                            if *b == 0 {
                                return Err(Trap::new(TrapKind::RemByZero, span));
                            }
                            a.checked_rem(*b)
                                .ok_or_else(|| Trap::new(TrapKind::OverflowRem, span))?
                        }
                        _ => unreachable!(),
                    };
                    out.push(Value::Int(result));
                }
                Ok(Value::Vector {
                    elem: Ty::Int,
                    values: out,
                })
            }
            BinOp::And | BinOp::Or if left_elem == Ty::Bool => {
                let mut out = Vec::with_capacity(lanes);
                for (left_lane, right_lane) in left_values.iter().zip(right_values.iter()) {
                    let (Value::Bool(a), Value::Bool(b)) = (left_lane, right_lane) else {
                        return Ok(Value::None);
                    };
                    let result = match op {
                        BinOp::And => *a && *b,
                        BinOp::Or => *a || *b,
                        _ => unreachable!(),
                    };
                    out.push(Value::Bool(result));
                }
                Ok(Value::Vector {
                    elem: Ty::Bool,
                    values: out,
                })
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let mut out = Vec::with_capacity(lanes);
                for (left_lane, right_lane) in left_values.iter().zip(right_values.iter()) {
                    let result = match (&left_elem, left_lane, right_lane) {
                        (Ty::Int, Value::Int(a), Value::Int(b)) => match op {
                            BinOp::Eq => a == b,
                            BinOp::Ne => a != b,
                            BinOp::Lt => a < b,
                            BinOp::Le => a <= b,
                            BinOp::Gt => a > b,
                            BinOp::Ge => a >= b,
                            _ => return Ok(Value::None),
                        },
                        (Ty::Bool, Value::Bool(a), Value::Bool(b)) => match op {
                            BinOp::Eq => a == b,
                            BinOp::Ne => a != b,
                            _ => return Ok(Value::None),
                        },
                        _ => return Ok(Value::None),
                    };
                    out.push(Value::Bool(result));
                }
                Ok(Value::Vector {
                    elem: Ty::Bool,
                    values: out,
                })
            }
            _ => Ok(Value::None),
        }
    }

    fn eval_binary(
        &mut self,
        op: BinOp,
        left: Value,
        right: Value,
        span: crate::diag::Span,
    ) -> Result<Value, Trap> {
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
            BinOp::And | BinOp::Or => unreachable!("short-circuit ops are lowered to If"),
        }
    }
}

#[allow(dead_code)]
fn _ty_marker(_: Ty, _: LocalKind) {}

fn tuple_leaf<'a>(value: &'a Value, path: &[usize]) -> Option<&'a Value> {
    let mut current = value;
    for &index in path {
        let Value::Tuple(items) = current else {
            return None;
        };
        current = items.get(index)?;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;
    use crate::resolve;
    use crate::{borrow, lower};

    fn compile(source: &str) -> mir::Program {
        let tokens = lexer::lex(source).unwrap();
        let program = parser::parse(&tokens).unwrap();
        let hir = resolve::resolve(&program, &["<test>".to_string()]).unwrap();
        borrow::check(&hir).unwrap();
        lower::lower(&hir)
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

    #[test]
    fn interprets_lists_structs_enums_and_match() {
        let program = compile(
            "struct Point:\n    x: Int\n    y: Int\n\nenum Shape:\n    Dot\n    Line(Int, Int)\n\ndef main():\n    p = Point(1, 2)\n    print(p.x + p.y)\n    xs: List[Int] = [3, 4, 5]\n    total = 0\n    for x in xs:\n        total = total + x\n    print(total)\n    print(len(xs))\n    s = Shape.Line(7, 8)\n    match s:\n        case Shape.Dot:\n            print(0)\n        case Shape.Line(a, b):\n            print(a + b)\n    o: Option[Int] = Some(9)\n    match o:\n        case Some(v):\n            print(v)\n        case None:\n            print(0)\n",
        );
        let result = run(&program);
        assert_eq!(result.stdout(), "3\n12\n3\n15\n9\n");
        assert!(result.trap().is_none());
    }

    #[test]
    fn mut_ref_writes_through_and_clone_copies() {
        let program = compile(
            "def bump(x: mut ref Int):\n    x = x + 1\n\ndef main():\n    n = 4\n    bump(n)\n    print(n)\n    a = \"hi\"\n    b = a.clone()\n    print(a + b)\n",
        );
        let result = run(&program);
        assert_eq!(result.stdout(), "5\nhihi\n");
    }

    #[test]
    fn traps_on_list_bounds() {
        let program = compile("def main():\n    xs: List[Int] = [1, 2]\n    print(xs[2])\n");
        let result = run(&program);
        let trap = result.trap().expect("bounds trap");
        assert_eq!(trap.kind, TrapKind::IndexOutOfBounds);
    }
}
