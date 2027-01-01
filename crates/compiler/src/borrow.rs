//! M2 ownership and borrow checker v0.
//!
//! Checks move-by-default owner values, function-parameter `ref`/`mut ref`
//! aliasing, and use-after-move with simple flow-sensitive dataflow. Moves are
//! monotonically tracked; branches merge by unioning moved flags, and loops
//! are analyzed to a fixed point. Borrows are call-scoped, except that
//! `for x in xs` keeps `xs` immutably borrowed for the loop body.

use crate::dataflow::{self, Lattice};
use crate::diag::{Code, Diagnostic, Span};
use crate::hir::{
    self, BinOp, Callee, Expr, ExprKind, Function, FunctionId, LocalKind, Stmt, Ty, TypeDefs,
};

/// Run the borrow/ownership checks. On success the program can be lowered.
pub fn check(program: &hir::Program) -> Result<(), Vec<Diagnostic>> {
    let defs = program.defs();
    let mut diags = Vec::new();
    for function in &program.functions {
        let mut checker = Checker {
            program,
            function,
            defs,
            diags: &mut diags,
            emit: true,
        };
        let state = State::new(function.locals.len());
        let _ = checker.stmts_outcome(&function.body, state);
    }
    if diags.is_empty() {
        Ok(())
    } else {
        diags.sort_by_key(|d| (d.span, d.code.as_str()));
        Err(diags)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    moved: Vec<bool>,
    imm: Vec<u32>,
    mutb: Vec<u32>,
}

impl State {
    fn new(locals: usize) -> Self {
        Self {
            moved: vec![false; locals],
            imm: vec![0; locals],
            mutb: vec![0; locals],
        }
    }
}

fn merge(a: &State, b: &State) -> State {
    let n = a.moved.len();
    State {
        moved: (0..n).map(|i| a.moved[i] || b.moved[i]).collect(),
        imm: (0..n).map(|i| a.imm[i].max(b.imm[i])).collect(),
        mutb: (0..n).map(|i| a.mutb[i].max(b.mutb[i])).collect(),
    }
}

impl Lattice for State {
    fn join_from(&mut self, other: &Self) -> bool {
        let mut changed = false;
        for index in 0..self.moved.len() {
            let moved = self.moved[index] || other.moved[index];
            if moved != self.moved[index] {
                self.moved[index] = moved;
                changed = true;
            }
            let imm = self.imm[index].max(other.imm[index]);
            if imm != self.imm[index] {
                self.imm[index] = imm;
                changed = true;
            }
            let mutb = self.mutb[index].max(other.mutb[index]);
            if mutb != self.mutb[index] {
                self.mutb[index] = mutb;
                changed = true;
            }
        }
        changed
    }
}

struct Outcome {
    /// `Some` when the path can complete normally; `None` when every path
    /// terminated (return/break/continue).
    normal: Option<State>,
    breaks: Vec<State>,
    continues: Vec<State>,
}

impl Outcome {
    fn normal(state: State) -> Self {
        Self {
            normal: Some(state),
            breaks: Vec::new(),
            continues: Vec::new(),
        }
    }
}

struct Checker<'a> {
    program: &'a hir::Program,
    function: &'a Function,
    defs: TypeDefs<'a>,
    diags: &'a mut Vec<Diagnostic>,
    emit: bool,
}

impl Checker<'_> {
    fn err(&mut self, code: Code, span: Span, message: impl Into<String>, hint: &str) {
        if self.emit {
            self.diags
                .push(Diagnostic::new(code, span, message).with_hint(hint.to_string()));
        }
    }

    fn local_name(&self, id: u32) -> String {
        self.function.locals[id as usize].name.clone()
    }

    /// Read or move a local. `moving == true` consumes an affine value.
    fn check_local_read(&mut self, id: u32, state: &mut State, span: Span, moving: bool) {
        let local = self.function.locals[id as usize].clone();
        let idx = id as usize;
        if state.moved[idx] {
            self.err(
                Code::Ownership,
                span,
                format!("use of moved value `{}`", local.name),
                &format!(
                    "clone it before moving: `{}.clone()`, or pass it by reference with `ref`",
                    local.name
                ),
            );
            return;
        }
        if state.mutb[idx] > 0 {
            if moving {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot move `{}` while it is mutably borrowed", local.name),
                    "finish the mutable borrow first",
                );
            } else {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot use `{}` while it is mutably borrowed", local.name),
                    "finish the mutable borrow first",
                );
            }
            return;
        }
        if moving && !self.defs.is_copy(&local.ty) {
            if local.kind.is_ref() {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot move out of reference `{}`", local.name),
                    &format!("use `{}.clone()` or pass it by reference", local.name),
                );
                return;
            }
            if state.imm[idx] > 0 {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot move `{}` while it is borrowed", local.name),
                    "finish the borrow first, or use `.clone()`",
                );
                return;
            }
            state.moved[idx] = true;
        }
    }

    fn take_borrow(&mut self, id: u32, mutable: bool, state: &mut State, span: Span) -> bool {
        let name = self.local_name(id);
        let idx = id as usize;
        if state.moved[idx] {
            self.err(
                Code::Ownership,
                span,
                format!("use of moved value `{name}`"),
                &format!("clone it before borrowing: `{name}.clone()`, or pass it by reference"),
            );
            return false;
        }
        if mutable {
            if state.imm[idx] > 0 || state.mutb[idx] > 0 {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot borrow `{name}` as mutable while it is already borrowed"),
                    "only one mutable borrow is allowed, and not alongside a shared borrow",
                );
                return false;
            }
            state.mutb[idx] += 1;
        } else {
            if state.mutb[idx] > 0 {
                self.err(
                    Code::Ownership,
                    span,
                    format!("cannot borrow `{name}` as immutable while it is mutably borrowed"),
                    "finish the mutable borrow first",
                );
                return false;
            }
            state.imm[idx] += 1;
        }
        true
    }

    fn release_borrow(&self, id: u32, mutable: bool, state: &mut State) {
        let idx = id as usize;
        if mutable {
            if state.mutb[idx] > 0 {
                state.mutb[idx] -= 1;
            }
        } else if state.imm[idx] > 0 {
            state.imm[idx] -= 1;
        }
    }

    fn check_assign(&mut self, target: u32, expr: &Expr, span: Span, state: &mut State) {
        let local = self.function.locals[target as usize].clone();
        let idx = target as usize;
        if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
            self.err(
                Code::Ownership,
                span,
                format!(
                    "cannot assign to `{}`: it is an immutable reference",
                    local.name
                ),
                "declare the parameter as `mut ref T`",
            );
        }
        if !local.kind.is_ref() && (state.imm[idx] > 0 || state.mutb[idx] > 0) {
            self.err(
                Code::Ownership,
                span,
                format!("cannot assign to `{}` while it is borrowed", local.name),
                "finish the borrow first",
            );
        }
        let moving = !self.defs.is_copy(&local.ty);
        self.check_expr(expr, state, moving);
        if !local.kind.is_ref() {
            state.moved[idx] = false;
        }
    }

    fn check_place_target(&mut self, expr: &Expr, state: &mut State) {
        match &expr.kind {
            ExprKind::Local(id) => {
                if state.moved[*id as usize] {
                    let name = self.local_name(*id);
                    self.err(
                        Code::Ownership,
                        expr.span,
                        format!("use of moved value `{name}`"),
                        &format!(
                            "clone it before moving: `{name}.clone()`, or pass it by reference with `ref`"
                        ),
                    );
                }
            }
            ExprKind::Field { base, .. } => self.check_place_target(base, state),
            ExprKind::Index { base, index, .. } => {
                self.check_place_target(base, state);
                self.check_expr(index, state, false);
            }
            _ => {}
        }
    }

    fn check_place_assign(&mut self, target: &Expr, value: &Expr, state: &mut State) {
        self.check_place_target(target, state);
        if let Some(root) = target.place_root()
            && let ExprKind::Local(id) = &root.kind
        {
            let local = self.function.locals[*id as usize].clone();
            if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!(
                        "cannot assign to `{}`: it is an immutable reference",
                        local.name
                    ),
                    "declare the parameter as `mut ref T`",
                );
            } else if !local.kind.is_ref()
                && (state.imm[*id as usize] > 0 || state.mutb[*id as usize] > 0)
            {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!("cannot assign to `{}` while it is borrowed", local.name),
                    "finish the borrow first",
                );
            }
        }
        let moving = !self.defs.is_copy(&target.ty);
        self.check_expr(value, state, moving);
    }

    fn check_swap(&mut self, first: &Expr, second: &Expr, state: &mut State) {
        for target in [first, second] {
            self.check_place_target(target, state);
            if let Some(root) = target.place_root()
                && let ExprKind::Local(id) = &root.kind
            {
                let local = self.function.locals[*id as usize].clone();
                if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
                    self.err(
                        Code::Ownership,
                        root.span,
                        format!(
                            "cannot assign to `{}`: it is an immutable reference",
                            local.name
                        ),
                        "declare the parameter as `mut ref T`",
                    );
                } else if !local.kind.is_ref()
                    && (state.imm[*id as usize] > 0 || state.mutb[*id as usize] > 0)
                {
                    self.err(
                        Code::Ownership,
                        root.span,
                        format!("cannot assign to `{}` while it is borrowed", local.name),
                        "finish the borrow first",
                    );
                }
            }
        }
    }

    fn check_parallel_assign(&mut self, targets: &[Expr], values: &[Expr], state: &mut State) {
        // Target roots must be writable before evaluating RHS expressions.
        for target in targets {
            let Some(root) = target.place_root() else {
                continue;
            };
            if let ExprKind::Local(id) = &root.kind {
                let local = self.function.locals[*id as usize].clone();
                if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
                    self.err(
                        Code::Ownership,
                        root.span,
                        format!(
                            "cannot assign to `{}`: it is an immutable reference",
                            local.name
                        ),
                        "declare the parameter as `mut ref T`",
                    );
                } else if !local.kind.is_ref()
                    && (state.imm[*id as usize] > 0 || state.mutb[*id as usize] > 0)
                {
                    self.err(
                        Code::Ownership,
                        root.span,
                        format!("cannot assign to `{}` while it is borrowed", local.name),
                        "finish the borrow first",
                    );
                }
            }
        }
        // Evaluate all RHS expressions left-to-right before any store; each
        // affine RHS moves according to its target type.
        for (target, value) in targets.iter().zip(values.iter()) {
            let moving = !self.defs.is_copy(&target.ty);
            self.check_expr(value, state, moving);
        }
        // Target index expressions and chain roots are read after the RHS;
        // whole-local targets are then overwritten and become live again.
        for target in targets {
            if matches!(target.kind, ExprKind::Local(_)) {
                if let Some(root) = target.place_root()
                    && let ExprKind::Local(id) = &root.kind
                    && !self.function.locals[*id as usize].kind.is_ref()
                {
                    state.moved[*id as usize] = false;
                }
            } else {
                self.check_place_target(target, state);
            }
        }
    }

    fn check_compound_assign(&mut self, target: &Expr, value: &Expr, state: &mut State) {
        // The target place is read and written; a moved local cannot supply
        // the old value, and an immutable/borrowed root cannot be written.
        self.check_place_target(target, state);
        if let Some(root) = target.place_root()
            && let ExprKind::Local(id) = &root.kind
        {
            let local = self.function.locals[*id as usize].clone();
            if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!(
                        "cannot assign to `{}`: it is an immutable reference",
                        local.name
                    ),
                    "declare the parameter as `mut ref T`",
                );
            } else if !local.kind.is_ref()
                && (state.imm[*id as usize] > 0 || state.mutb[*id as usize] > 0)
            {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!("cannot assign to `{}` while it is borrowed", local.name),
                    "finish the borrow first",
                );
            }
        }
        // Compound RHS operands are read like binary-expression operands.
        self.check_expr(value, state, false);
    }

    fn check_operator_compound_place(
        &mut self,
        target: &Expr,
        value: &Expr,
        method: u32,
        shape: hir::CompoundPlaceShape,
        state: &mut State,
    ) {
        let callee_fn = &self.program.functions[method as usize];
        let params: Vec<LocalKind> = callee_fn
            .params
            .iter()
            .map(|param| callee_fn.locals[*param as usize].kind)
            .collect();
        let (value_idx, target_idx) =
            match shape {
                hir::CompoundPlaceShape::ForwardInPlace
                | hir::CompoundPlaceShape::ForwardBinary => (1, 0),
                hir::CompoundPlaceShape::ReverseInPlace
                | hir::CompoundPlaceShape::ReverseBinary => (0, 1),
            };
        let value_kind = params[value_idx];
        let target_kind = params[target_idx];
        // Runtime evaluation order: RHS expression first, then target indices.
        let mut borrowed = Vec::new();
        match value_kind {
            LocalKind::ParamValue => {
                let moving = !self.defs.is_copy(&value.ty);
                self.check_expr(value, state, moving);
            }
            LocalKind::ParamRef { mutable } => {
                if let ExprKind::Local(id) = &value.kind {
                    if self.take_borrow(*id, mutable, state, value.span) {
                        borrowed.push((*id, mutable));
                    }
                } else {
                    self.check_expr(value, state, false);
                }
            }
            LocalKind::Local => {}
        }
        if matches!(target_kind, LocalKind::ParamValue) && !self.defs.is_copy(&target.ty) {
            let (message, hint) = match &target.kind {
                ExprKind::Field { .. } => (
                    "cannot move a value out of a field",
                    "call `.clone()` on the field instead",
                ),
                ExprKind::Index { .. } => (
                    "cannot move a value out of a List element",
                    "use `xs[i].clone()` instead",
                ),
                _ => (
                    "cannot move a value out of a place",
                    "bind the value to a variable first",
                ),
            };
            self.err(Code::Ownership, target.span, message, hint);
        }
        self.check_place_target(target, state);
        if let Some(root) = target.place_root()
            && let ExprKind::Local(id) = &root.kind
        {
            let local = self.function.locals[*id as usize].clone();
            if matches!(local.kind, LocalKind::ParamRef { mutable: false }) {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!(
                        "cannot assign to `{}`: it is an immutable reference",
                        local.name
                    ),
                    "declare the parameter as `mut ref T`",
                );
            } else if !local.kind.is_ref()
                && (state.imm[*id as usize] > 0 || state.mutb[*id as usize] > 0)
            {
                self.err(
                    Code::Ownership,
                    root.span,
                    format!("cannot assign to `{}` while it is borrowed", local.name),
                    "finish the borrow first",
                );
            }
        }
        for (id, mutable) in borrowed.into_iter().rev() {
            self.release_borrow(id, mutable, state);
        }
    }

    fn check_call(&mut self, callee: &Callee, args: &[Expr], state: &mut State) {
        match callee {
            Callee::Print
            | Callee::Len
            | Callee::ParallelMap(_)
            | Callee::VectorSplat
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
                for arg in args {
                    self.check_expr(arg, state, false);
                }
            }
            Callee::TraitMethod { .. } => {
                unreachable!("trait method calls are monomorphized before borrow checking")
            }
            Callee::Extern(extern_id) => {
                // Scalars copy and `Str` crosses as a borrowed view. C-ABI list
                // arguments (D036/D095), affine options (Option[Str] D101,
                // Option[List[...]] D102), and affine `Result[Str, Str]` (D104)
                // transfer ownership to the bridge (octo's move semantics), so
                // the local is moved.
                let params = self.program.externs[*extern_id as usize].params.clone();
                for (arg, param_ty) in args.iter().zip(params.iter()) {
                    let moving = matches!(param_ty, Ty::List(_))
                        || matches!(param_ty, Ty::Option(inner)
                            if matches!(**inner, Ty::Str | Ty::List(_)))
                        || matches!(param_ty, Ty::Result(ok, err)
                            if **ok == Ty::Str && **err == Ty::Str);
                    self.check_expr(arg, state, moving);
                }
            }
            Callee::Function(function_id) => {
                let callee_fn = &self.program.functions[*function_id as usize];
                let params: Vec<(Ty, LocalKind)> = callee_fn
                    .params
                    .iter()
                    .map(|param| {
                        let local = &callee_fn.locals[*param as usize];
                        (local.ty.clone(), local.kind)
                    })
                    .collect();
                let mut borrowed = Vec::new();
                for (arg, (param_ty, param_kind)) in args.iter().zip(params.iter()) {
                    match param_kind {
                        LocalKind::ParamValue => {
                            let moving = !self.defs.is_copy(param_ty);
                            self.check_expr(arg, state, moving);
                        }
                        LocalKind::ParamRef { mutable } => {
                            if let ExprKind::Local(id) = &arg.kind {
                                if self.take_borrow(*id, *mutable, state, arg.span) {
                                    borrowed.push((*id, *mutable));
                                }
                            } else {
                                self.check_expr(arg, state, false);
                            }
                        }
                        LocalKind::Local => {}
                    }
                }
                for (id, mutable) in borrowed.into_iter().rev() {
                    self.release_borrow(id, mutable, state);
                }
            }
        }
    }

    fn check_operator_call(
        &mut self,
        callee: FunctionId,
        args: [(&Expr, usize); 2],
        state: &mut State,
    ) {
        let callee_fn = &self.program.functions[callee as usize];
        let params: Vec<(Ty, LocalKind)> = callee_fn
            .params
            .iter()
            .map(|param| {
                let local = &callee_fn.locals[*param as usize];
                (local.ty.clone(), local.kind)
            })
            .collect();
        let mut borrowed = Vec::new();
        // Arguments are checked in source evaluation order.
        for (arg, param_index) in args {
            let (param_ty, param_kind) = &params[param_index];
            match param_kind {
                LocalKind::ParamValue => {
                    let moving = !self.defs.is_copy(param_ty);
                    self.check_expr(arg, state, moving);
                }
                LocalKind::ParamRef { mutable } => {
                    if let ExprKind::Local(id) = &arg.kind {
                        if self.take_borrow(*id, *mutable, state, arg.span) {
                            borrowed.push((*id, *mutable));
                        }
                    } else {
                        self.check_expr(arg, state, false);
                    }
                }
                LocalKind::Local => {}
            }
        }
        for (id, mutable) in borrowed.into_iter().rev() {
            self.release_borrow(id, mutable, state);
        }
    }

    fn check_expr(&mut self, expr: &Expr, state: &mut State, moving: bool) {
        match &expr.kind {
            ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Str(_) => {}
            ExprKind::Local(id) => {
                self.check_local_read(*id, state, expr.span, moving);
            }
            ExprKind::Unary { expr, .. } => {
                self.check_expr(expr, state, false);
            }
            ExprKind::Binary { op, lhs, rhs } => {
                // Short-circuit operands are Bool; conservatively evaluate
                // both for move effects (calls inside can move locals).
                let _ = op;
                self.check_expr(lhs, state, false);
                self.check_expr(rhs, state, false);
            }
            ExprKind::Call { callee, args, .. } => {
                self.check_call(callee, args, state);
            }
            ExprKind::ReverseCall {
                callee,
                receiver,
                operand,
                ..
            }
            | ExprKind::ShortCircuitReverseCall {
                callee,
                receiver,
                operand,
                ..
            } => {
                // Source evaluation order is left operand first, then right
                // receiver.
                self.check_operator_call(*callee, [(operand, 1), (receiver, 0)], state);
            }
            ExprKind::ShortCircuitForwardCall {
                callee,
                receiver,
                operand,
                ..
            } => {
                // Source evaluation order is left receiver first, then right
                // operand.
                self.check_operator_call(*callee, [(receiver, 0), (operand, 1)], state);
            }
            ExprKind::Clone { expr } => {
                self.check_expr(expr, state, false);
            }
            ExprKind::IsVariant { value, .. } => {
                self.check_expr(value, state, false);
            }
            ExprKind::Field { base, .. } => {
                self.check_expr(base, state, false);
                if moving && !self.defs.is_copy(&expr.ty) {
                    self.err(
                        Code::Ownership,
                        expr.span,
                        "cannot move a value out of a field",
                        "call `.clone()` on the field instead",
                    );
                }
            }
            ExprKind::Index { base, index } => {
                self.check_expr(base, state, false);
                self.check_expr(index, state, false);
                if moving && !self.defs.is_copy(&expr.ty) {
                    self.err(
                        Code::Ownership,
                        expr.span,
                        "cannot move a value out of a List element",
                        "use `xs[i].clone()` instead",
                    );
                }
            }
            ExprKind::ListLit(items) | ExprKind::TupleLit(items) => {
                for item in items {
                    let moving = !self.defs.is_copy(&item.ty);
                    self.check_expr(item, state, moving);
                }
            }
            ExprKind::StructLit { fields, .. } | ExprKind::EnumLit { fields, .. } => {
                for field in fields {
                    let moving = !self.defs.is_copy(&field.ty);
                    self.check_expr(field, state, moving);
                }
            }
        }
    }

    fn stmts_outcome(&mut self, stmts: &[Stmt], state: State) -> Outcome {
        let mut current = Some(state);
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        for stmt in stmts {
            let Some(state) = current.take() else {
                break;
            };
            let out = self.stmt_outcome(stmt, state);
            breaks.extend(out.breaks);
            continues.extend(out.continues);
            current = out.normal;
        }
        Outcome {
            normal: current,
            breaks,
            continues,
        }
    }

    fn stmt_outcome(&mut self, stmt: &Stmt, state: State) -> Outcome {
        match stmt {
            Stmt::Block { body, .. } => self.stmts_outcome(body, state),
            Stmt::Assign { local, expr, span } => {
                let mut state = state;
                self.check_assign(*local, expr, *span, &mut state);
                Outcome::normal(state)
            }
            Stmt::AssignPlace { target, value, .. } => {
                let mut state = state;
                self.check_place_assign(target, value, &mut state);
                Outcome::normal(state)
            }
            Stmt::CompoundAssign { target, value, .. } => {
                let mut state = state;
                self.check_compound_assign(target, value, &mut state);
                Outcome::normal(state)
            }
            Stmt::OperatorCompoundPlace {
                target,
                value,
                method,
                shape,
                ..
            } => {
                let mut state = state;
                self.check_operator_compound_place(target, value, *method, *shape, &mut state);
                Outcome::normal(state)
            }
            Stmt::Swap { first, second, .. } => {
                let mut state = state;
                self.check_swap(first, second, &mut state);
                Outcome::normal(state)
            }
            Stmt::ParallelAssign {
                targets, values, ..
            } => {
                let mut state = state;
                self.check_parallel_assign(targets, values, &mut state);
                Outcome::normal(state)
            }
            Stmt::Destructure { value, targets: _ } => {
                let mut state = state;
                let moving = !self.defs.is_copy(&value.ty);
                self.check_expr(value, &mut state, moving);
                Outcome::normal(state)
            }
            Stmt::Expr(expr) => {
                let mut state = state;
                self.check_expr(expr, &mut state, false);
                Outcome::normal(state)
            }
            Stmt::Return { value, .. } => {
                let mut state = state;
                if let Some(expr) = value {
                    let moving = !self.defs.is_copy(&self.function.ret_ty);
                    self.check_expr(expr, &mut state, moving);
                }
                Outcome {
                    normal: None,
                    breaks: Vec::new(),
                    continues: Vec::new(),
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let mut state = state;
                self.check_expr(cond, &mut state, false);
                let then_out = self.stmts_outcome(then_body, state.clone());
                let else_out = match else_body {
                    Some(body) => self.stmts_outcome(body, state),
                    None => Outcome::normal(state),
                };
                let normal = match (then_out.normal, else_out.normal) {
                    (Some(a), Some(b)) => Some(merge(&a, &b)),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                let mut breaks = then_out.breaks;
                breaks.extend(else_out.breaks);
                let mut continues = then_out.continues;
                continues.extend(else_out.continues);
                Outcome {
                    normal,
                    breaks,
                    continues,
                }
            }
            Stmt::While {
                cond,
                invariants,
                body,
            } => self.check_while(cond, invariants, body, state),
            Stmt::For {
                start,
                end,
                invariants,
                body,
                ..
            } => {
                let mut state = state;
                self.check_expr(start, &mut state, false);
                self.check_expr(end, &mut state, false);
                for invariant in invariants {
                    self.check_expr(&invariant.expr, &mut state, false);
                }
                self.check_loop_body(invariants, body, state)
            }
            Stmt::ForList {
                iterable,
                invariants,
                body,
                ..
            } => self.check_for_list(iterable, invariants, body, state),
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => self.check_match(scrutinee, arms, *span, state),
            Stmt::Break(span) => {
                let _ = span;
                Outcome {
                    normal: None,
                    breaks: vec![state],
                    continues: Vec::new(),
                }
            }
            Stmt::Continue(span) => {
                let _ = span;
                Outcome {
                    normal: None,
                    breaks: Vec::new(),
                    continues: vec![state],
                }
            }
            Stmt::Assert { cond, .. } => {
                let mut state = state;
                self.check_expr(cond, &mut state, false);
                Outcome::normal(state)
            }
        }
    }

    fn check_while(
        &mut self,
        cond: &Expr,
        invariants: &[hir::Clause],
        body: &[Stmt],
        state: State,
    ) -> Outcome {
        let saved_emit = self.emit;
        self.emit = false;
        let entry = dataflow::iterate(state.clone(), |entry| {
            let mut cstate = entry.clone();
            for invariant in invariants {
                self.check_expr(&invariant.expr, &mut cstate, false);
            }
            self.check_expr(cond, &mut cstate, false);
            let body_out = self.stmts_outcome(body, cstate.clone());
            let mut next = entry.clone();
            next.join_from(&cstate);
            if let Some(s) = &body_out.normal {
                next.join_from(s);
            }
            for s in &body_out.continues {
                next.join_from(s);
            }
            next
        });
        self.emit = saved_emit;
        let mut cstate = entry.clone();
        for invariant in invariants {
            self.check_expr(&invariant.expr, &mut cstate, false);
        }
        self.check_expr(cond, &mut cstate, false);
        let body_out = self.stmts_outcome(body, cstate.clone());
        let mut after = merge(&entry, &cstate);
        if let Some(s) = &body_out.normal {
            after = merge(&after, s);
        }
        for s in &body_out.continues {
            after = merge(&after, s);
        }
        for s in &body_out.breaks {
            after = merge(&after, s);
        }
        Outcome::normal(after)
    }

    fn check_loop_body(
        &mut self,
        invariants: &[hir::Clause],
        body: &[Stmt],
        state: State,
    ) -> Outcome {
        let saved_emit = self.emit;
        self.emit = false;
        let entry = dataflow::iterate(state.clone(), |entry| {
            let mut iter_state = entry.clone();
            for invariant in invariants {
                self.check_expr(&invariant.expr, &mut iter_state, false);
            }
            let body_out = self.stmts_outcome(body, iter_state);
            let mut next = entry.clone();
            if let Some(s) = &body_out.normal {
                next.join_from(s);
            }
            for s in &body_out.continues {
                next.join_from(s);
            }
            next
        });
        self.emit = saved_emit;
        let mut iter_state = entry.clone();
        for invariant in invariants {
            self.check_expr(&invariant.expr, &mut iter_state, false);
        }
        let body_out = self.stmts_outcome(body, iter_state);
        let mut after = entry;
        if let Some(s) = &body_out.normal {
            after = merge(&after, s);
        }
        for s in &body_out.continues {
            after = merge(&after, s);
        }
        for s in &body_out.breaks {
            after = merge(&after, s);
        }
        Outcome::normal(after)
    }

    fn check_for_list(
        &mut self,
        iterable: &Expr,
        invariants: &[hir::Clause],
        body: &[Stmt],
        state: State,
    ) -> Outcome {
        let mut state = state;
        let mut borrowed_list: Option<u32> = None;
        if let ExprKind::Local(id) = &iterable.kind {
            if self.take_borrow(*id, false, &mut state, iterable.span) {
                borrowed_list = Some(*id);
            }
        } else {
            self.check_expr(iterable, &mut state, true);
        }
        let saved_emit = self.emit;
        self.emit = false;
        let entry = dataflow::iterate(state.clone(), |entry| {
            let mut iter_state = entry.clone();
            for invariant in invariants {
                self.check_expr(&invariant.expr, &mut iter_state, false);
            }
            let body_out = self.stmts_outcome(body, iter_state);
            let mut next = entry.clone();
            if let Some(s) = &body_out.normal {
                next.join_from(s);
            }
            for s in &body_out.continues {
                next.join_from(s);
            }
            next
        });
        self.emit = saved_emit;
        let mut iter_state = entry.clone();
        for invariant in invariants {
            self.check_expr(&invariant.expr, &mut iter_state, false);
        }
        let body_out = self.stmts_outcome(body, iter_state);
        let mut after = merge(&state, &entry);
        if let Some(s) = &body_out.normal {
            after = merge(&after, s);
        }
        for s in &body_out.continues {
            after = merge(&after, s);
        }
        for s in &body_out.breaks {
            after = merge(&after, s);
        }
        if let Some(id) = borrowed_list {
            self.release_borrow(id, false, &mut after);
        }
        Outcome::normal(after)
    }

    fn check_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[hir::MatchArm],
        _span: Span,
        state: State,
    ) -> Outcome {
        let mut state = state;
        let moving = !self.defs.is_copy(&scrutinee.ty);
        self.check_expr(scrutinee, &mut state, moving);
        let base = state;
        let mut normal_states = Vec::new();
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        for arm in arms {
            let mut arm_state = base.clone();
            for binding in &arm.bindings {
                let idx = *binding as usize;
                arm_state.moved[idx] = false;
                arm_state.imm[idx] = 0;
                arm_state.mutb[idx] = 0;
            }
            let out = self.stmts_outcome(&arm.body, arm_state);
            if let Some(s) = out.normal {
                normal_states.push(s);
            }
            breaks.extend(out.breaks);
            continues.extend(out.continues);
        }
        let normal = normal_states.into_iter().reduce(|a, b| merge(&a, &b));
        Outcome {
            normal,
            breaks,
            continues,
        }
    }
}

#[allow(dead_code)]
fn _binop_marker(_: BinOp) {}
