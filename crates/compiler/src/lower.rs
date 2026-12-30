//! M2 owner lowering: typed HIR -> structured MIR with explicit moves,
//! clones, temporaries, and deterministic drops.
//!
//! The borrow checker runs first. This pass assumes the program is
//! ownership-valid and follows the same rules: affine values move by default,
//! Copy values copy, `.clone()` allocates a deep copy, and every affine local
//! is dropped on scope exit (including early `return`, `break`, and
//! `continue`).

use crate::diag::Span;
use crate::hir::{
    self, BinOp, Callee, Expr, ExprKind, FunctionId, LocalId, LocalKind, Stmt as HirStmt, Ty,
    TypeDefs, UnaryOp,
};
use crate::mir::{
    self, Arm, CallArg, Check, CheckKind, Init, Operand, OwnedVal, Place, RValue, Stmt,
};

pub fn lower(program: &hir::Program) -> mir::Program {
    let functions = program
        .functions
        .iter()
        .map(|function| lower_function(function, program))
        .collect();
    mir::Program {
        sources: program.sources.clone(),
        interfaces: program.interfaces.clone(),
        structs: program.structs.clone(),
        enums: program.enums.clone(),
        functions,
        externs: program
            .externs
            .iter()
            .map(|function| mir::ExternFunction {
                name: function.name.clone(),
                abi: function.abi.clone(),
                params: function.params.clone(),
                ret_ty: function.ret_ty.clone(),
                span: function.span,
            })
            .collect(),
        main: program.main,
        tests: program
            .tests
            .iter()
            .map(|test| mir::TestDef {
                name: test.name.clone(),
                name_span: test.name_span,
                function: test.function,
            })
            .collect(),
    }
}

fn lower_function(function: &hir::Function, program: &hir::Program) -> mir::Function {
    let locals = function
        .locals
        .iter()
        .map(|local| mir::Local {
            name: local.name.clone(),
            ty: local.ty.clone(),
            span: local.span,
            hidden: local.hidden,
            kind: local.kind,
        })
        .collect();
    let mut lowerer = Lowerer {
        program,
        defs: program.defs(),
        ret_ty: function.ret_ty.clone(),
        function_name: function.name.clone(),
        ensures: function.ensures.clone(),
        result_local: function.result_local,
        locals,
        scopes: Vec::new(),
        loop_stack: Vec::new(),
    };
    let mut body = Vec::new();
    lowerer.lower_check_clauses(&function.requires, CheckKind::Requires, &mut body);
    match function.body.as_slice() {
        [
            HirStmt::Block {
                locals,
                body: stmts,
            },
        ] => {
            lowerer.push_scope_locals(locals);
            lowerer.lower_stmts(stmts, &mut body);
            lowerer.lower_ensures_checks(&mut body);
            lowerer.pop_scope_into(&mut body);
        }
        _ => {
            lowerer.lower_stmts(&function.body, &mut body);
            lowerer.lower_ensures_checks(&mut body);
        }
    }
    mir::Function {
        name: function.name.clone(),
        module: function.module.clone(),
        symbol: function.symbol.clone(),
        export_abi: function.export_abi.clone(),
        params: function.params.clone(),
        ret_ty: function.ret_ty.clone(),
        locals: lowerer.locals,
        body,
    }
}

enum Lowered {
    Copy(Operand),
    Owned(OwnedVal),
    NoneVal,
}

struct ScopeCtx {
    /// Affine owning locals in declaration order; dropped in reverse.
    drops: Vec<LocalId>,
}

struct LoopCtx {
    break_boundary: usize,
    continue_boundary: usize,
}

struct Lowerer<'a> {
    program: &'a hir::Program,
    defs: TypeDefs<'a>,
    ret_ty: Ty,
    function_name: String,
    ensures: Vec<hir::Clause>,
    result_local: Option<LocalId>,
    locals: Vec<mir::Local>,
    scopes: Vec<ScopeCtx>,
    loop_stack: Vec<LoopCtx>,
}

impl<'a> Lowerer<'a> {
    fn is_copy(&self, ty: &Ty) -> bool {
        self.defs.is_copy(ty)
    }

    fn owns(&self, ty: &Ty) -> bool {
        !self.is_copy(ty)
    }

    fn new_local(&mut self, ty: Ty, span: Span, hidden: bool, register: bool) -> LocalId {
        let id = self.locals.len() as LocalId;
        let name = format!("_t{id}");
        let owning = self.owns(&ty);
        self.locals.push(mir::Local {
            name,
            ty,
            span,
            hidden,
            kind: LocalKind::Local,
        });
        if register
            && owning
            && let Some(scope) = self.scopes.last_mut()
        {
            scope.drops.push(id);
        }
        id
    }

    fn scoped_temp(&mut self, ty: Ty, span: Span) -> LocalId {
        self.new_local(ty, span, true, true)
    }

    fn hidden_temp(&mut self, ty: Ty, span: Span) -> LocalId {
        self.new_local(ty, span, true, false)
    }

    fn push_scope_locals(&mut self, locals: &[LocalId]) {
        let mut drops = Vec::new();
        for &id in locals {
            if let Some(local) = self.locals.get(id as usize)
                && !local.kind.is_ref()
                && self.defs.is_copy(&local.ty) == false
            {
                drops.push(id);
            }
        }
        self.scopes.push(ScopeCtx { drops });
    }

    fn push_raw_scope(&mut self, drops: Vec<LocalId>) {
        self.scopes.push(ScopeCtx { drops });
    }

    fn pop_scope_into(&mut self, out: &mut Vec<Stmt>) {
        let scope = self.scopes.pop().expect("scope stack nonempty");
        for id in scope.drops.into_iter().rev() {
            out.push(Stmt::Drop(id));
        }
    }

    fn emit_drops_from(&mut self, out: &mut Vec<Stmt>, start: usize) {
        for index in (start..self.scopes.len()).rev() {
            for &id in self.scopes[index].drops.iter().rev() {
                out.push(Stmt::Drop(id));
            }
        }
    }

    fn as_operand(&self, lowered: Lowered) -> Operand {
        match lowered {
            Lowered::Copy(op) => op,
            Lowered::Owned(OwnedVal::Local(id)) => Operand::Local(id),
            Lowered::Owned(OwnedVal::StrLit(value)) => Operand::StrLit(value),
            Lowered::NoneVal => Operand::Unit,
        }
    }

    fn into_copy(&self, lowered: Lowered) -> Operand {
        self.as_operand(lowered)
    }

    fn into_owned(&self, lowered: Lowered) -> OwnedVal {
        match lowered {
            Lowered::Owned(value) => value,
            Lowered::Copy(Operand::Local(id)) => OwnedVal::Local(id),
            Lowered::Copy(Operand::StrLit(value)) => OwnedVal::StrLit(value),
            _ => OwnedVal::StrLit(String::new()),
        }
    }

    fn lowered_from_temp(&self, id: LocalId, ty: &Ty) -> Lowered {
        if self.is_copy(ty) {
            Lowered::Copy(Operand::Local(id))
        } else {
            Lowered::Owned(OwnedVal::Local(id))
        }
    }

    fn lower_place(&mut self, expr: &Expr, out: &mut Vec<Stmt>) -> Place {
        match &expr.kind {
            ExprKind::Local(id) => Place::Local(*id),
            ExprKind::Field { base, field } => {
                let base_ty = base.ty.clone();
                let lowered_base = self.lower_place(base, out);
                Place::Field {
                    base: Box::new(lowered_base),
                    base_ty,
                    field: *field,
                }
            }
            ExprKind::Index { base, index } => {
                let base_ty = base.ty.clone();
                let elem_ty = expr.ty.clone();
                let lowered_base = self.lower_place(base, out);
                let index_lowered = self.lower_expr(index, out);
                let index_operand = self.into_copy(index_lowered);
                if let Ty::Vector(_, lanes) = base_ty.clone() {
                    Place::Lane {
                        base: Box::new(lowered_base),
                        base_ty,
                        index: index_operand,
                        elem_ty,
                        lanes,
                        span: expr.span,
                    }
                } else {
                    Place::Index {
                        base: Box::new(lowered_base),
                        base_ty,
                        index: index_operand,
                        elem_ty,
                        span: expr.span,
                    }
                }
            }
            _ => unreachable!("resolver restricts places to locals, fields, and indexes"),
        }
    }

    fn lower_expr(&mut self, expr: &Expr, out: &mut Vec<Stmt>) -> Lowered {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(value) => Lowered::Copy(Operand::Int(*value)),
            ExprKind::Bool(value) => Lowered::Copy(Operand::Bool(*value)),
            ExprKind::Str(value) => Lowered::Owned(OwnedVal::StrLit(value.clone())),
            ExprKind::Local(id) => self.lowered_from_temp(*id, &expr.ty),
            ExprKind::Unary { op, expr: inner } => {
                let inner_lowered = self.lower_expr(inner, out);
                let operand = self.as_operand(inner_lowered);
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Unary {
                        op: *op,
                        operand,
                        span,
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::Binary { op, lhs, rhs } => {
                if matches!(op, BinOp::And | BinOp::Or) && expr.ty == Ty::Bool {
                    return self.lower_short_circuit(*op, lhs, rhs, expr, out);
                }
                if matches!(op, BinOp::Eq | BinOp::Ne) && matches!(lhs.ty, Ty::Tuple(_)) {
                    return self.lower_tuple_equality(*op, lhs, rhs, span, out);
                }
                if matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
                    && matches!(lhs.ty, Ty::Tuple(_))
                {
                    return self.lower_tuple_ordering(*op, lhs, rhs, span, out);
                }
                let lhs_lowered = self.lower_expr(lhs, out);
                let lhs_op = self.as_operand(lhs_lowered);
                let rhs_lowered = self.lower_expr(rhs, out);
                let rhs_op = self.as_operand(rhs_lowered);
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Binary {
                        op: *op,
                        lhs: lhs_op,
                        rhs: rhs_op,
                        span,
                        ty: ty.clone(),
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::Call { callee, args, .. } => self.lower_call(callee, args, expr, out),
            ExprKind::ReverseCall {
                callee,
                receiver,
                operand,
                ..
            } => self.lower_reverse_call(*callee, receiver, operand, expr, out),
            ExprKind::ShortCircuitReverseCall {
                callee,
                receiver,
                operand,
                op,
                ..
            } => self.lower_short_circuit_reverse_call(*callee, receiver, operand, *op, expr, out),
            ExprKind::ShortCircuitForwardCall {
                callee,
                receiver,
                operand,
                op,
                ..
            } => self.lower_short_circuit_forward_call(*callee, receiver, operand, *op, expr, out),
            ExprKind::Clone { expr: inner } => {
                let place = self.lower_place(inner, out);
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Clone {
                        place,
                        ty: ty.clone(),
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::IsVariant { value, variant } => {
                let inner = self.lower_expr(value, out);
                let operand = self.as_operand(inner);
                let ty = value.ty.clone();
                let temp = self.scoped_temp(Ty::Bool, span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::IsVariant {
                        value: operand,
                        ty,
                        variant: *variant,
                    },
                });
                self.lowered_from_temp(temp, &Ty::Bool)
            }
            ExprKind::Field { base, field } => {
                let place = self.lower_place(base, out);
                let ty = expr.ty.clone();
                // A non-copy field may only be read by non-owning expressions
                // (print/len/comparison); the borrow checker rejects moving it
                // without `.clone()`. Keep the read view unregistered so it is
                // never dropped as if it owned a copy.
                let temp = if self.is_copy(&ty) {
                    self.scoped_temp(ty.clone(), span)
                } else {
                    self.hidden_temp(ty.clone(), span)
                };
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Field {
                        base: place,
                        field: *field,
                        ty: ty.clone(),
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::Index { base, index } => {
                let place = self.lower_place(base, out);
                let index_lowered = self.lower_expr(index, out);
                let index_operand = self.into_copy(index_lowered);
                let ty = expr.ty.clone();
                let temp = if self.is_copy(&ty) {
                    self.scoped_temp(ty.clone(), span)
                } else {
                    self.hidden_temp(ty.clone(), span)
                };
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Index {
                        base: place,
                        index: index_operand,
                        elem_ty: ty.clone(),
                        span,
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::ListLit(items) => {
                if let Ty::Vector(elem_ty, lanes) = &expr.ty {
                    let mut elems = Vec::with_capacity(items.len());
                    for item in items {
                        let lowered = self.lower_expr(item, out);
                        elems.push(self.into_copy(lowered));
                    }
                    let ty = expr.ty.clone();
                    let temp = self.scoped_temp(ty.clone(), span);
                    out.push(Stmt::Assign {
                        local: temp,
                        value: RValue::VectorLit {
                            elem_ty: (**elem_ty).clone(),
                            lanes: *lanes,
                            elems,
                        },
                    });
                    return self.lowered_from_temp(temp, &ty);
                }
                let elem_ty = match &expr.ty {
                    Ty::List(inner) => (**inner).clone(),
                    _ => Ty::Int,
                };
                let mut elems = Vec::with_capacity(items.len());
                for item in items {
                    let lowered = self.lower_expr(item, out);
                    if self.is_copy(&elem_ty) {
                        elems.push(Init::Copy(self.into_copy(lowered)));
                    } else {
                        elems.push(Init::Owned(self.into_owned(lowered)));
                    }
                }
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::ListLit { elem_ty, elems },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::TupleLit(items) => {
                let elem_tys = match &expr.ty {
                    Ty::Tuple(elems) => elems.clone(),
                    _ => Vec::new(),
                };
                let mut elems = Vec::with_capacity(items.len());
                for (item, elem_ty) in items.iter().zip(elem_tys.iter()) {
                    let lowered = self.lower_expr(item, out);
                    if self.is_copy(elem_ty) {
                        elems.push(Init::Copy(self.into_copy(lowered)));
                    } else {
                        elems.push(Init::Owned(self.into_owned(lowered)));
                    }
                }
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::TupleLit {
                        ty: ty.clone(),
                        elems,
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::StructLit {
                struct_name,
                fields,
            } => {
                let field_tys: Vec<Ty> = self
                    .defs
                    .struct_def(struct_name)
                    .map(|def| def.fields.iter().map(|f| f.ty.clone()).collect())
                    .unwrap_or_default();
                let mut inits = Vec::with_capacity(fields.len());
                for (field_expr, field_ty) in fields.iter().zip(field_tys.iter()) {
                    let lowered = self.lower_expr(field_expr, out);
                    if self.is_copy(field_ty) {
                        inits.push(Init::Copy(self.into_copy(lowered)));
                    } else {
                        inits.push(Init::Owned(self.into_owned(lowered)));
                    }
                }
                let ty = expr.ty.clone();
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::StructLit {
                        struct_name: struct_name.clone(),
                        fields: inits,
                    },
                });
                self.lowered_from_temp(temp, &ty)
            }
            ExprKind::EnumLit {
                ty,
                variant,
                fields,
            } => {
                let variants = self.defs.variants(ty).unwrap_or_default();
                let field_tys: Vec<Ty> = variants
                    .get(*variant as usize)
                    .map(|v| v.1.clone())
                    .unwrap_or_default();
                let mut inits = Vec::with_capacity(fields.len());
                for (field_expr, field_ty) in fields.iter().zip(field_tys.iter()) {
                    let lowered = self.lower_expr(field_expr, out);
                    if self.is_copy(field_ty) {
                        inits.push(Init::Copy(self.into_copy(lowered)));
                    } else {
                        inits.push(Init::Owned(self.into_owned(lowered)));
                    }
                }
                let temp = self.scoped_temp(ty.clone(), span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::EnumLit {
                        ty: ty.clone(),
                        variant: *variant,
                        fields: inits,
                    },
                });
                self.lowered_from_temp(temp, ty)
            }
        }
    }

    fn lower_short_circuit(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        expr: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let result = self.scoped_temp(Ty::Bool, expr.span);
        let initial = op == BinOp::Or;
        out.push(Stmt::Assign {
            local: result,
            value: RValue::Copy(Operand::Bool(initial)),
        });
        let lhs_lowered = self.lower_expr(lhs, out);
        let lhs_op = self.into_copy(lhs_lowered);
        let mut branch = Vec::new();
        self.push_raw_scope(Vec::new());
        let rhs_lowered = self.lower_expr(rhs, &mut branch);
        let rhs_op = self.into_copy(rhs_lowered);
        branch.push(Stmt::Assign {
            local: result,
            value: RValue::Copy(rhs_op),
        });
        self.pop_scope_into(&mut branch);
        if op == BinOp::And {
            out.push(Stmt::If {
                cond: lhs_op,
                then_body: branch,
                else_body: Vec::new(),
            });
        } else {
            out.push(Stmt::If {
                cond: lhs_op,
                then_body: Vec::new(),
                else_body: branch,
            });
        }
        Lowered::Copy(Operand::Local(result))
    }

    fn tuple_operand_place(&mut self, expr: &Expr, out: &mut Vec<Stmt>) -> Place {
        match &expr.kind {
            ExprKind::Local(id) => Place::Local(*id),
            ExprKind::Field { .. } | ExprKind::Index { .. } => self.lower_place(expr, out),
            _ => match self.lower_expr(expr, out) {
                Lowered::Copy(Operand::Local(id)) | Lowered::Owned(OwnedVal::Local(id)) => {
                    Place::Local(id)
                }
                _ => unreachable!("tuple expressions lower to locals or places"),
            },
        }
    }

    fn lower_tuple_equality(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let ty = lhs.ty.clone();
        let lhs_place = self.tuple_operand_place(lhs, out);
        let rhs_place = self.tuple_operand_place(rhs, out);
        let equal = self.emit_tuple_equality(&lhs_place, &rhs_place, &ty, span, out);
        if op == BinOp::Eq {
            return Lowered::Copy(equal);
        }
        let temp = self.scoped_temp(Ty::Bool, span);
        out.push(Stmt::Assign {
            local: temp,
            value: RValue::Unary {
                op: UnaryOp::Not,
                operand: equal,
                span,
            },
        });
        self.lowered_from_temp(temp, &Ty::Bool)
    }

    fn emit_tuple_equality(
        &mut self,
        lhs: &Place,
        rhs: &Place,
        ty: &Ty,
        span: Span,
        out: &mut Vec<Stmt>,
    ) -> Operand {
        let Ty::Tuple(elems) = ty else {
            unreachable!("tuple equality requires a tuple type");
        };
        let mut equalities = Vec::with_capacity(elems.len());
        for (index, elem_ty) in elems.iter().enumerate() {
            if matches!(elem_ty, Ty::Tuple(_)) {
                let lhs_field = Place::Field {
                    base: Box::new(lhs.clone()),
                    base_ty: ty.clone(),
                    field: index,
                };
                let rhs_field = Place::Field {
                    base: Box::new(rhs.clone()),
                    base_ty: ty.clone(),
                    field: index,
                };
                equalities
                    .push(self.emit_tuple_equality(&lhs_field, &rhs_field, elem_ty, span, out));
                continue;
            }
            let lhs_temp = if self.is_copy(elem_ty) {
                self.scoped_temp(elem_ty.clone(), span)
            } else {
                self.hidden_temp(elem_ty.clone(), span)
            };
            out.push(Stmt::Assign {
                local: lhs_temp,
                value: RValue::Field {
                    base: lhs.clone(),
                    field: index,
                    ty: elem_ty.clone(),
                },
            });
            let rhs_temp = if self.is_copy(elem_ty) {
                self.scoped_temp(elem_ty.clone(), span)
            } else {
                self.hidden_temp(elem_ty.clone(), span)
            };
            out.push(Stmt::Assign {
                local: rhs_temp,
                value: RValue::Field {
                    base: rhs.clone(),
                    field: index,
                    ty: elem_ty.clone(),
                },
            });
            let eq_temp = self.scoped_temp(Ty::Bool, span);
            out.push(Stmt::Assign {
                local: eq_temp,
                value: RValue::Binary {
                    op: BinOp::Eq,
                    lhs: Operand::Local(lhs_temp),
                    rhs: Operand::Local(rhs_temp),
                    span,
                    ty: Ty::Bool,
                },
            });
            equalities.push(Operand::Local(eq_temp));
        }
        let mut iter = equalities.into_iter();
        let first = iter.next().expect("tuples have at least two elements");
        let result = self.scoped_temp(Ty::Bool, span);
        out.push(Stmt::Assign {
            local: result,
            value: RValue::Copy(first),
        });
        for next in iter {
            out.push(Stmt::If {
                cond: Operand::Local(result),
                then_body: vec![Stmt::Assign {
                    local: result,
                    value: RValue::Copy(next),
                }],
                else_body: Vec::new(),
            });
        }
        Operand::Local(result)
    }

    fn lower_tuple_ordering(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let ty = lhs.ty.clone();
        let lhs_place = self.tuple_operand_place(lhs, out);
        let rhs_place = self.tuple_operand_place(rhs, out);
        let (lt, eq) = self.emit_tuple_order(&lhs_place, &rhs_place, &ty, span, out);
        let result = match op {
            BinOp::Lt => lt,
            BinOp::Ge => self.negate_bool(lt, span, out),
            BinOp::Le => {
                let temp = self.scoped_temp(Ty::Bool, span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Copy(lt),
                });
                out.push(Stmt::If {
                    cond: Operand::Local(temp),
                    then_body: Vec::new(),
                    else_body: vec![Stmt::Assign {
                        local: temp,
                        value: RValue::Copy(eq),
                    }],
                });
                Operand::Local(temp)
            }
            BinOp::Gt => {
                let temp = self.scoped_temp(Ty::Bool, span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Copy(lt),
                });
                out.push(Stmt::If {
                    cond: Operand::Local(temp),
                    then_body: Vec::new(),
                    else_body: vec![Stmt::Assign {
                        local: temp,
                        value: RValue::Copy(eq),
                    }],
                });
                self.negate_bool(Operand::Local(temp), span, out)
            }
            _ => unreachable!("tuple ordering operator"),
        };
        Lowered::Copy(result)
    }

    fn negate_bool(&mut self, operand: Operand, span: Span, out: &mut Vec<Stmt>) -> Operand {
        let temp = self.scoped_temp(Ty::Bool, span);
        out.push(Stmt::Assign {
            local: temp,
            value: RValue::Unary {
                op: UnaryOp::Not,
                operand,
                span,
            },
        });
        Operand::Local(temp)
    }

    fn emit_tuple_order(
        &mut self,
        lhs: &Place,
        rhs: &Place,
        ty: &Ty,
        span: Span,
        out: &mut Vec<Stmt>,
    ) -> (Operand, Operand) {
        let Ty::Tuple(elems) = ty else {
            unreachable!("tuple ordering requires a tuple type");
        };
        let mut comparisons = Vec::with_capacity(elems.len());
        for (index, elem_ty) in elems.iter().enumerate() {
            if matches!(elem_ty, Ty::Tuple(_)) {
                let lhs_field = Place::Field {
                    base: Box::new(lhs.clone()),
                    base_ty: ty.clone(),
                    field: index,
                };
                let rhs_field = Place::Field {
                    base: Box::new(rhs.clone()),
                    base_ty: ty.clone(),
                    field: index,
                };
                comparisons.push(self.emit_tuple_order(&lhs_field, &rhs_field, elem_ty, span, out));
                continue;
            }
            let lhs_temp = self.scoped_temp(Ty::Int, span);
            out.push(Stmt::Assign {
                local: lhs_temp,
                value: RValue::Field {
                    base: lhs.clone(),
                    field: index,
                    ty: Ty::Int,
                },
            });
            let rhs_temp = self.scoped_temp(Ty::Int, span);
            out.push(Stmt::Assign {
                local: rhs_temp,
                value: RValue::Field {
                    base: rhs.clone(),
                    field: index,
                    ty: Ty::Int,
                },
            });
            let lt_temp = self.scoped_temp(Ty::Bool, span);
            out.push(Stmt::Assign {
                local: lt_temp,
                value: RValue::Binary {
                    op: BinOp::Lt,
                    lhs: Operand::Local(lhs_temp),
                    rhs: Operand::Local(rhs_temp),
                    span,
                    ty: Ty::Bool,
                },
            });
            let eq_temp = self.scoped_temp(Ty::Bool, span);
            out.push(Stmt::Assign {
                local: eq_temp,
                value: RValue::Binary {
                    op: BinOp::Eq,
                    lhs: Operand::Local(lhs_temp),
                    rhs: Operand::Local(rhs_temp),
                    span,
                    ty: Ty::Bool,
                },
            });
            comparisons.push((Operand::Local(lt_temp), Operand::Local(eq_temp)));
        }
        let mut iter = comparisons.into_iter();
        let (first_lt, first_eq) = iter.next().expect("tuples have at least two elements");
        let lt_result = self.scoped_temp(Ty::Bool, span);
        let eq_result = self.scoped_temp(Ty::Bool, span);
        out.push(Stmt::Assign {
            local: lt_result,
            value: RValue::Copy(first_lt),
        });
        out.push(Stmt::Assign {
            local: eq_result,
            value: RValue::Copy(first_eq),
        });
        for (next_lt, next_eq) in iter {
            out.push(Stmt::If {
                cond: Operand::Local(eq_result),
                then_body: vec![
                    Stmt::Assign {
                        local: lt_result,
                        value: RValue::Copy(next_lt),
                    },
                    Stmt::Assign {
                        local: eq_result,
                        value: RValue::Copy(next_eq),
                    },
                ],
                else_body: Vec::new(),
            });
        }
        (Operand::Local(lt_result), Operand::Local(eq_result))
    }

    fn lower_call(
        &mut self,
        callee: &Callee,
        args: &[Expr],
        expr: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        match callee {
            Callee::Print => {
                let lowered = self.lower_expr(&args[0], out);
                let arg = self.as_operand(lowered);
                out.push(Stmt::Expr(RValue::Print { arg }));
                Lowered::NoneVal
            }
            Callee::Len => {
                let lowered = self.lower_expr(&args[0], out);
                let operand = self.as_operand(lowered);
                let temp = self.scoped_temp(Ty::Int, expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Len { operand },
                });
                Lowered::Copy(Operand::Local(temp))
            }
            Callee::ParallelMap(worker) => {
                let lowered = self.lower_expr(&args[0], out);
                let count = self.as_operand(lowered);
                let context = args.get(1).map(|arg| {
                    let lowered = self.lower_expr(arg, out);
                    self.as_operand(lowered)
                });
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::ParallelMap {
                        worker: *worker,
                        count,
                        context,
                        span: expr.span,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorSplat => {
                let lowered = self.lower_expr(&args[0], out);
                let value = self.as_operand(lowered);
                let Ty::Vector(elem_ty, lanes) = expr.ty.clone() else {
                    unreachable!("resolver types Vector.splat")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::VectorSplat {
                        elem_ty: (*elem_ty).clone(),
                        lanes,
                        value,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorLane => {
                let receiver = self.lower_expr(&args[0], out);
                let vector = self.as_operand(receiver);
                let index_lowered = self.lower_expr(&args[1], out);
                let index = self.as_operand(index_lowered);
                let Ty::Vector(elem_ty, lanes) = args[0].ty.clone() else {
                    unreachable!("resolver types vector methods")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::LaneExtract {
                        vector,
                        index,
                        elem_ty: (*elem_ty).clone(),
                        lanes,
                        span: expr.span,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorWithLane => {
                let receiver = self.lower_expr(&args[0], out);
                let vector = self.as_operand(receiver);
                let index_lowered = self.lower_expr(&args[1], out);
                let index = self.as_operand(index_lowered);
                let value_lowered = self.lower_expr(&args[2], out);
                let value = self.as_operand(value_lowered);
                let Ty::Vector(elem_ty, lanes) = args[0].ty.clone() else {
                    unreachable!("resolver types vector methods")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::LaneInsert {
                        vector,
                        index,
                        value,
                        elem_ty: (*elem_ty).clone(),
                        lanes,
                        span: expr.span,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorSelect => {
                let mask_lowered = self.lower_expr(&args[0], out);
                let mask = self.as_operand(mask_lowered);
                let true_lowered = self.lower_expr(&args[1], out);
                let if_true = self.as_operand(true_lowered);
                let false_lowered = self.lower_expr(&args[2], out);
                let if_false = self.as_operand(false_lowered);
                let Ty::Vector(elem_ty, lanes) = expr.ty.clone() else {
                    unreachable!("resolver types vector select")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::VectorSelect {
                        mask,
                        if_true,
                        if_false,
                        elem_ty: (*elem_ty).clone(),
                        lanes,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorAny | Callee::VectorAll => {
                let mask_lowered = self.lower_expr(&args[0], out);
                let mask = self.as_operand(mask_lowered);
                let Ty::Vector(_, lanes) = args[0].ty.clone() else {
                    unreachable!("resolver types vector mask methods")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: if matches!(callee, Callee::VectorAny) {
                        RValue::VectorAny { mask, lanes }
                    } else {
                        RValue::VectorAll { mask, lanes }
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorLen => {
                // Evaluate the receiver/argument for its side effects, then
                // yield the compile-time lane count (D118).
                let _ = self.lower_expr(&args[0], out);
                let Ty::Vector(_, lanes) = args[0].ty.clone() else {
                    unreachable!("resolver types vector len")
                };
                Lowered::Copy(Operand::Int(i64::from(lanes)))
            }
            Callee::VectorReduceAdd | Callee::VectorReduceMin | Callee::VectorReduceMax => {
                let vector_lowered = self.lower_expr(&args[0], out);
                let vector = self.as_operand(vector_lowered);
                let Ty::Vector(_, lanes) = args[0].ty.clone() else {
                    unreachable!("resolver types vector reduction")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: match callee {
                        Callee::VectorReduceAdd => RValue::VectorReduceAdd {
                            vector,
                            lanes,
                            span: expr.span,
                        },
                        Callee::VectorReduceMin => RValue::VectorReduceMin { vector, lanes },
                        Callee::VectorReduceMax => RValue::VectorReduceMax { vector, lanes },
                        _ => unreachable!("vector reduction arm"),
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorMin | Callee::VectorMax => {
                let lhs_lowered = self.lower_expr(&args[0], out);
                let lhs = self.as_operand(lhs_lowered);
                let rhs_lowered = self.lower_expr(&args[1], out);
                let rhs = self.as_operand(rhs_lowered);
                let Ty::Vector(_, lanes) = expr.ty.clone() else {
                    unreachable!("resolver types vector min/max")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: if matches!(callee, Callee::VectorMin) {
                        RValue::VectorMin { lhs, rhs, lanes }
                    } else {
                        RValue::VectorMax { lhs, rhs, lanes }
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::VectorReverse => {
                let vector_lowered = self.lower_expr(&args[0], out);
                let vector = self.as_operand(vector_lowered);
                let Ty::Vector(elem_ty, lanes) = expr.ty.clone() else {
                    unreachable!("resolver types vector reverse")
                };
                let temp = self.scoped_temp(expr.ty.clone(), expr.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::VectorReverse {
                        vector,
                        elem_ty: (*elem_ty).clone(),
                        lanes,
                    },
                });
                self.lowered_from_temp(temp, &expr.ty)
            }
            Callee::TraitMethod { .. } => {
                unreachable!("trait method calls are monomorphized before lowering")
            }
            Callee::Extern(extern_id) => {
                let extern_fn = &self.program.externs[*extern_id as usize];
                let param_tys = extern_fn.params.clone();
                let mut call_args = Vec::with_capacity(args.len());
                for (arg, param_ty) in args.iter().zip(param_tys.iter()) {
                    let lowered = self.lower_expr(arg, out);
                    if *param_ty == Ty::Str {
                        // `Str` crosses the C ABI as a borrowed (ptr, len)
                        // view. The owning local/temporary stays in octo and
                        // drops at its normal scope exit.
                        call_args.push(CallArg::Value(self.as_operand(lowered)));
                    } else if !self.is_copy(param_ty) {
                        // C-ABI list arguments (D036), affine options
                        // (Option[Str] D101, Option[List[...]] D102), affine
                        // `Result[Str, Str]` (D104), and standalone affine
                        // user enums (D347) transfer ownership; clear the
                        // drop flag just like an octo move.
                        call_args.push(CallArg::Owned(self.into_owned(lowered)));
                    } else {
                        call_args.push(CallArg::Value(self.into_copy(lowered)));
                    }
                }
                let ty = expr.ty.clone();
                if ty == Ty::None {
                    out.push(Stmt::Expr(RValue::Call {
                        callee: callee.clone(),
                        args: call_args,
                        ret_ty: Ty::None,
                    }));
                    Lowered::NoneVal
                } else {
                    let temp = self.scoped_temp(ty.clone(), expr.span);
                    out.push(Stmt::Assign {
                        local: temp,
                        value: RValue::Call {
                            callee: callee.clone(),
                            args: call_args,
                            ret_ty: ty.clone(),
                        },
                    });
                    self.lowered_from_temp(temp, &ty)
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
                let mut call_args = Vec::with_capacity(args.len());
                for (arg, (param_ty, param_kind)) in args.iter().zip(params.iter()) {
                    match param_kind {
                        LocalKind::ParamValue => {
                            let lowered = self.lower_expr(arg, out);
                            if self.is_copy(param_ty) {
                                call_args.push(CallArg::Value(self.into_copy(lowered)));
                            } else {
                                call_args.push(CallArg::Owned(self.into_owned(lowered)));
                            }
                        }
                        LocalKind::ParamRef { mutable } => {
                            let id = match &arg.kind {
                                ExprKind::Local(id) => *id,
                                _ => unreachable!("resolver requires a variable for ref params"),
                            };
                            call_args.push(CallArg::Ref {
                                local: id,
                                mutable: *mutable,
                            });
                        }
                        LocalKind::Local => {}
                    }
                }
                let ty = expr.ty.clone();
                if ty == Ty::None {
                    out.push(Stmt::Expr(RValue::Call {
                        callee: callee.clone(),
                        args: call_args,
                        ret_ty: Ty::None,
                    }));
                    Lowered::NoneVal
                } else {
                    let temp = self.scoped_temp(ty.clone(), expr.span);
                    out.push(Stmt::Assign {
                        local: temp,
                        value: RValue::Call {
                            callee: callee.clone(),
                            args: call_args,
                            ret_ty: ty.clone(),
                        },
                    });
                    self.lowered_from_temp(temp, &ty)
                }
            }
        }
    }

    fn lower_function_arg(
        &mut self,
        arg: &Expr,
        param_ty: &Ty,
        param_kind: LocalKind,
        out: &mut Vec<Stmt>,
    ) -> Option<CallArg> {
        match param_kind {
            LocalKind::ParamValue => {
                let lowered = self.lower_expr(arg, out);
                if self.is_copy(param_ty) {
                    Some(CallArg::Value(self.into_copy(lowered)))
                } else {
                    Some(CallArg::Owned(self.into_owned(lowered)))
                }
            }
            LocalKind::ParamRef { mutable } => {
                let id = match &arg.kind {
                    ExprKind::Local(id) => *id,
                    _ => unreachable!("resolver requires a variable for ref params"),
                };
                Some(CallArg::Ref { local: id, mutable })
            }
            LocalKind::Local => None,
        }
    }

    fn lower_reverse_call(
        &mut self,
        callee: FunctionId,
        receiver: &Expr,
        operand: &Expr,
        expr: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let callee_fn = &self.program.functions[callee as usize];
        let params: Vec<(Ty, LocalKind)> = callee_fn
            .params
            .iter()
            .map(|param| {
                let local = &callee_fn.locals[*param as usize];
                (local.ty.clone(), local.kind)
            })
            .collect();
        // Preserve source order: left operand first, then right receiver.
        let operand_arg = self.lower_function_arg(operand, &params[1].0, params[1].1, out);
        let receiver_arg = self.lower_function_arg(receiver, &params[0].0, params[0].1, out);
        let mut args = Vec::with_capacity(2);
        args.push(receiver_arg.expect("receiver parameter is not a local"));
        args.push(operand_arg.expect("operand parameter is not a local"));
        let ty = expr.ty.clone();
        if ty == Ty::None {
            out.push(Stmt::Expr(RValue::Call {
                callee: Callee::Function(callee),
                args,
                ret_ty: Ty::None,
            }));
            Lowered::NoneVal
        } else {
            let temp = self.scoped_temp(ty.clone(), expr.span);
            out.push(Stmt::Assign {
                local: temp,
                value: RValue::Call {
                    callee: Callee::Function(callee),
                    args,
                    ret_ty: ty.clone(),
                },
            });
            self.lowered_from_temp(temp, &ty)
        }
    }

    fn lower_short_circuit_forward_call(
        &mut self,
        callee: FunctionId,
        receiver: &Expr,
        operand: &Expr,
        op: BinOp,
        expr: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let callee_fn = &self.program.functions[callee as usize];
        let params: Vec<(Ty, LocalKind)> = callee_fn
            .params
            .iter()
            .map(|param| {
                let local = &callee_fn.locals[*param as usize];
                (local.ty.clone(), local.kind)
            })
            .collect();
        // The left receiver is evaluated first (once), then the right Bool
        // operand (once). When that Bool decides `and`/`or`, the method call
        // is skipped and the deciding Bool returned (D138). A `ref`/`mut ref`
        // operand parameter still receives a reference to its variable, not
        // the copied decision temporary.
        let result = self.scoped_temp(Ty::Bool, expr.span);
        let initial = op == BinOp::Or;
        out.push(Stmt::Assign {
            local: result,
            value: RValue::Copy(Operand::Bool(initial)),
        });
        let receiver_arg = self
            .lower_function_arg(receiver, &params[0].0, params[0].1, out)
            .expect("receiver parameter is not a local");
        let operand_lowered = self.lower_expr(operand, out);
        let operand_op = self.into_copy(operand_lowered);
        let right_temp = self.scoped_temp(Ty::Bool, operand.span);
        out.push(Stmt::Assign {
            local: right_temp,
            value: RValue::Copy(operand_op),
        });
        let operand_arg = match params[1].1 {
            LocalKind::ParamValue => CallArg::Value(Operand::Local(right_temp)),
            LocalKind::ParamRef { mutable } => {
                let id = match &operand.kind {
                    ExprKind::Local(id) => *id,
                    _ => unreachable!("resolver requires a variable for ref params"),
                };
                CallArg::Ref { local: id, mutable }
            }
            LocalKind::Local => unreachable!("operand parameter is not a local"),
        };
        let mut branch = Vec::new();
        self.push_raw_scope(Vec::new());
        branch.push(Stmt::Assign {
            local: result,
            value: RValue::Call {
                callee: Callee::Function(callee),
                args: vec![receiver_arg, operand_arg],
                ret_ty: Ty::Bool,
            },
        });
        self.pop_scope_into(&mut branch);
        if op == BinOp::And {
            out.push(Stmt::If {
                cond: Operand::Local(right_temp),
                then_body: branch,
                else_body: Vec::new(),
            });
        } else {
            out.push(Stmt::If {
                cond: Operand::Local(right_temp),
                then_body: Vec::new(),
                else_body: branch,
            });
        }
        Lowered::Copy(Operand::Local(result))
    }

    fn lower_short_circuit_reverse_call(
        &mut self,
        callee: FunctionId,
        receiver: &Expr,
        operand: &Expr,
        op: BinOp,
        expr: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered {
        let callee_fn = &self.program.functions[callee as usize];
        let params: Vec<(Ty, LocalKind)> = callee_fn
            .params
            .iter()
            .map(|param| {
                let local = &callee_fn.locals[*param as usize];
                (local.ty.clone(), local.kind)
            })
            .collect();
        // The left Bool operand value is evaluated once; the receiver and call
        // run only when that value does not already decide `and`/`or`
        // (D084/D087). A `ref`/`mut ref Bool` operand parameter still receives
        // a reference to its variable, not the copied decision temporary.
        let result = self.scoped_temp(Ty::Bool, expr.span);
        let initial = op == BinOp::Or;
        out.push(Stmt::Assign {
            local: result,
            value: RValue::Copy(Operand::Bool(initial)),
        });
        let left_lowered = self.lower_expr(operand, out);
        let left_op = self.into_copy(left_lowered);
        let left_temp = self.scoped_temp(Ty::Bool, operand.span);
        out.push(Stmt::Assign {
            local: left_temp,
            value: RValue::Copy(left_op),
        });
        let operand_arg = match params[1].1 {
            LocalKind::ParamValue => CallArg::Value(Operand::Local(left_temp)),
            LocalKind::ParamRef { mutable } => {
                let id = match &operand.kind {
                    ExprKind::Local(id) => *id,
                    _ => unreachable!("resolver requires a variable for ref params"),
                };
                CallArg::Ref { local: id, mutable }
            }
            LocalKind::Local => unreachable!("operand parameter is not a local"),
        };
        let mut branch = Vec::new();
        self.push_raw_scope(Vec::new());
        let receiver_arg = self
            .lower_function_arg(receiver, &params[0].0, params[0].1, &mut branch)
            .expect("receiver parameter is not a local");
        branch.push(Stmt::Assign {
            local: result,
            value: RValue::Call {
                callee: Callee::Function(callee),
                args: vec![receiver_arg, operand_arg],
                ret_ty: Ty::Bool,
            },
        });
        self.pop_scope_into(&mut branch);
        if op == BinOp::And {
            out.push(Stmt::If {
                cond: Operand::Local(left_temp),
                then_body: branch,
                else_body: Vec::new(),
            });
        } else {
            out.push(Stmt::If {
                cond: Operand::Local(left_temp),
                then_body: Vec::new(),
                else_body: branch,
            });
        }
        Lowered::Copy(Operand::Local(result))
    }

    fn lower_condition(&mut self, cond: &Expr, out: &mut Vec<Stmt>) -> Operand {
        self.push_raw_scope(Vec::new());
        let lowered = self.lower_expr(cond, out);
        let operand = self.into_copy(lowered);
        let temp = self.hidden_temp(Ty::Bool, cond.span);
        out.push(Stmt::Assign {
            local: temp,
            value: RValue::Copy(operand),
        });
        self.pop_scope_into(out);
        Operand::Local(temp)
    }

    fn lower_assign(&mut self, target: LocalId, expr: &Expr, out: &mut Vec<Stmt>) {
        let target_ty = self.locals[target as usize].ty.clone();
        let lowered = self.lower_expr(expr, out);
        let value = if self.is_copy(&target_ty) {
            RValue::Copy(self.into_copy(lowered))
        } else {
            match self.into_owned(lowered) {
                OwnedVal::Local(id) => RValue::MoveLocal(id),
                OwnedVal::StrLit(value) => RValue::StrLit(value),
            }
        };
        out.push(Stmt::Assign {
            local: target,
            value,
        });
    }

    fn lower_place_assign(&mut self, target: &Expr, expr: &Expr, out: &mut Vec<Stmt>) {
        // Assignment evaluates the RHS before evaluating target index
        // expressions (D038); this matches the order of emitted statements.
        let target_ty = target.ty.clone();
        let lowered = self.lower_expr(expr, out);
        let value = if self.is_copy(&target_ty) {
            RValue::Copy(self.into_copy(lowered))
        } else {
            match self.into_owned(lowered) {
                OwnedVal::Local(id) => RValue::MoveLocal(id),
                OwnedVal::StrLit(value) => RValue::StrLit(value),
            }
        };
        let place = self.lower_place(target, out);
        out.push(Stmt::AssignPlace {
            place,
            ty: target_ty,
            value,
        });
    }

    fn lower_swap(&mut self, first: &Expr, second: &Expr, out: &mut Vec<Stmt>) {
        // Each target place is evaluated once, left then right; the RHS of
        // the swap form is not evaluated separately (D042).
        let left = self.lower_place(first, out);
        let right = self.lower_place(second, out);
        let ty = first.ty.clone();
        out.push(Stmt::Swap { left, right, ty });
    }

    fn lower_parallel_assign(&mut self, targets: &[Expr], values: &[Expr], out: &mut Vec<Stmt>) {
        // Evaluate all RHS expressions left-to-right into hidden temps (D043).
        let mut temps = Vec::with_capacity(values.len());
        for (target, value) in targets.iter().zip(values.iter()) {
            let ty = target.ty.clone();
            let lowered = self.lower_expr(value, out);
            let rv = if self.is_copy(&ty) {
                RValue::Copy(self.into_copy(lowered))
            } else {
                match self.into_owned(lowered) {
                    OwnedVal::Local(id) => RValue::MoveLocal(id),
                    OwnedVal::StrLit(value) => RValue::StrLit(value),
                }
            };
            let temp = self.scoped_temp(ty.clone(), value.span);
            out.push(Stmt::Assign {
                local: temp,
                value: rv,
            });
            temps.push((temp, ty));
        }
        // Compute all target destinations left-to-right after the RHS.
        enum Dest {
            Local(LocalId),
            Place(Place, Ty),
        }
        let mut dests = Vec::with_capacity(targets.len());
        for target in targets {
            match &target.kind {
                ExprKind::Local(id) => dests.push(Dest::Local(*id)),
                _ => {
                    let place = self.lower_place(target, out);
                    dests.push(Dest::Place(place, target.ty.clone()));
                }
            }
        }
        // Store left-to-right through ordinary assignment semantics, which
        // drops old affine values and clears moved temp drop flags.
        for (dest, (temp, ty)) in dests.into_iter().zip(temps) {
            let value = if self.is_copy(&ty) {
                RValue::Copy(Operand::Local(temp))
            } else {
                RValue::MoveLocal(temp)
            };
            match dest {
                Dest::Local(id) => out.push(Stmt::Assign { local: id, value }),
                Dest::Place(place, ty) => out.push(Stmt::AssignPlace { place, ty, value }),
            }
        }
    }

    fn lower_destructure(
        &mut self,
        value: &Expr,
        targets: &[hir::DestructureTarget],
        out: &mut Vec<Stmt>,
    ) {
        let ty = value.ty.clone();
        let lowered = self.lower_expr(value, out);
        let value = if self.is_copy(&ty) {
            RValue::Copy(self.into_copy(lowered))
        } else {
            match self.into_owned(lowered) {
                OwnedVal::Local(id) => RValue::MoveLocal(id),
                OwnedVal::StrLit(value) => RValue::StrLit(value),
            }
        };
        out.push(Stmt::Destructure {
            value,
            ty,
            targets: targets.to_vec(),
        });
    }

    fn lower_compound_assign(
        &mut self,
        target: &Expr,
        op: BinOp,
        expr: &Expr,
        span: Span,
        out: &mut Vec<Stmt>,
    ) {
        // Like D038 assignment, the RHS is evaluated before target index
        // expressions; the old place value is read only when the MIR
        // statement executes, so RHS effects are captured first.
        let target_ty = target.ty.clone();
        let lowered = self.lower_expr(expr, out);
        let value = match lowered {
            Lowered::Copy(operand) => RValue::Copy(operand),
            Lowered::Owned(OwnedVal::Local(id)) => RValue::Copy(Operand::Local(id)),
            Lowered::Owned(OwnedVal::StrLit(value)) => RValue::StrLit(value),
            Lowered::NoneVal => RValue::Copy(Operand::Unit),
        };
        let place = self.lower_place(target, out);
        out.push(Stmt::CompoundAssign {
            place,
            ty: target_ty,
            op,
            value,
            span,
        });
    }

    fn lower_operator_compound_place(
        &mut self,
        target: &Expr,
        value: &Expr,
        method: FunctionId,
        shape: hir::CompoundPlaceShape,
        span: Span,
        out: &mut Vec<Stmt>,
    ) {
        let callee_fn = &self.program.functions[method as usize];
        let params: Vec<(Ty, LocalKind)> = callee_fn
            .params
            .iter()
            .map(|param| {
                let local = &callee_fn.locals[*param as usize];
                (local.ty.clone(), local.kind)
            })
            .collect();
        let (value_idx, target_idx) =
            match shape {
                hir::CompoundPlaceShape::ForwardInPlace
                | hir::CompoundPlaceShape::ForwardBinary => (1, 0),
                hir::CompoundPlaceShape::ReverseInPlace
                | hir::CompoundPlaceShape::ReverseBinary => (0, 1),
            };
        // D039 evaluation order: RHS expression first, then target indices
        // once. Building the value CallArg emits all RHS statements before
        // lower_place computes the target place.
        let value_arg = self
            .lower_function_arg(value, &params[value_idx].0, params[value_idx].1, out)
            .expect("operator method value argument");
        let place = self.lower_place(target, out);
        let target_ty = target.ty.clone();
        let target_arg = match params[target_idx].1 {
            LocalKind::ParamRef { mutable } => CallArg::PlaceRef {
                place: place.clone(),
                mutable,
            },
            LocalKind::ParamValue => {
                let temp = self.scoped_temp(target_ty.clone(), target.span);
                out.push(Stmt::Assign {
                    local: temp,
                    value: RValue::Clone {
                        place: place.clone(),
                        ty: target_ty.clone(),
                    },
                });
                CallArg::Value(Operand::Local(temp))
            }
            LocalKind::Local => unreachable!("operator method parameters cannot be plain locals"),
        };
        let args =
            match shape {
                hir::CompoundPlaceShape::ForwardInPlace
                | hir::CompoundPlaceShape::ForwardBinary => vec![target_arg, value_arg],
                hir::CompoundPlaceShape::ReverseInPlace
                | hir::CompoundPlaceShape::ReverseBinary => vec![value_arg, target_arg],
            };
        let result_ty = match shape {
            hir::CompoundPlaceShape::ForwardInPlace | hir::CompoundPlaceShape::ReverseInPlace => {
                Ty::None
            }
            hir::CompoundPlaceShape::ForwardBinary | hir::CompoundPlaceShape::ReverseBinary => {
                target_ty.clone()
            }
        };
        if result_ty == Ty::None {
            out.push(Stmt::Expr(RValue::Call {
                callee: Callee::Function(method),
                args,
                ret_ty: Ty::None,
            }));
        } else {
            let result_temp = self.scoped_temp(target_ty.clone(), span);
            out.push(Stmt::Assign {
                local: result_temp,
                value: RValue::Call {
                    callee: Callee::Function(method),
                    args,
                    ret_ty: target_ty.clone(),
                },
            });
            let stored = if self.is_copy(&target_ty) {
                RValue::Copy(Operand::Local(result_temp))
            } else {
                RValue::MoveLocal(result_temp)
            };
            out.push(Stmt::AssignPlace {
                place,
                ty: target_ty,
                value: stored,
            });
        }
    }

    fn lower_return(&mut self, value: Option<&Expr>, span: Span, out: &mut Vec<Stmt>) {
        if let Some(expr) = value {
            self.push_raw_scope(Vec::new());
            let lowered = self.lower_expr(expr, out);
            let ret_ty = self.ret_ty.clone();
            let ret_tmp = self.hidden_temp(ret_ty.clone(), span);
            let rv = if self.is_copy(&ret_ty) {
                RValue::Copy(self.into_copy(lowered))
            } else {
                match self.into_owned(lowered) {
                    OwnedVal::Local(id) => RValue::MoveLocal(id),
                    OwnedVal::StrLit(value) => RValue::StrLit(value),
                }
            };
            out.push(Stmt::Assign {
                local: ret_tmp,
                value: rv,
            });
            if let Some(result_local) = self.result_local {
                out.push(Stmt::Assign {
                    local: result_local,
                    value: RValue::Copy(Operand::Local(ret_tmp)),
                });
            }
            self.pop_scope_into(out);
            self.lower_ensures_checks(out);
            self.emit_drops_from(out, 0);
            out.push(Stmt::Return {
                value: Some(Operand::Local(ret_tmp)),
                span,
            });
        } else {
            self.lower_ensures_checks(out);
            self.emit_drops_from(out, 0);
            out.push(Stmt::Return { value: None, span });
        }
    }

    fn lower_while(
        &mut self,
        cond: &Expr,
        invariants: &[hir::Clause],
        body: &[HirStmt],
        out: &mut Vec<Stmt>,
    ) {
        let boundary = self.scopes.len();
        self.push_raw_scope(Vec::new());
        self.loop_stack.push(LoopCtx {
            break_boundary: boundary,
            continue_boundary: boundary + 1,
        });
        let mut loop_body = Vec::new();
        self.lower_check_clauses(invariants, CheckKind::Invariant, &mut loop_body);
        let cond_op = self.lower_condition(cond, &mut loop_body);
        let neg = self.hidden_temp(Ty::Bool, cond.span);
        loop_body.push(Stmt::Assign {
            local: neg,
            value: RValue::Unary {
                op: hir::UnaryOp::Not,
                operand: cond_op,
                span: cond.span,
            },
        });
        loop_body.push(Stmt::If {
            cond: Operand::Local(neg),
            then_body: vec![Stmt::Break(cond.span)],
            else_body: Vec::new(),
        });
        self.lower_stmts(body, &mut loop_body);
        self.loop_stack.pop();
        out.push(Stmt::Loop { body: loop_body });
        self.pop_scope_into(out);
    }

    fn lower_for_range(
        &mut self,
        var: LocalId,
        start: &Expr,
        end: &Expr,
        invariants: &[hir::Clause],
        body: &[HirStmt],
        loop_id: u32,
        out: &mut Vec<Stmt>,
    ) {
        self.push_raw_scope(Vec::new());
        let start_lowered = self.lower_expr(start, out);
        let start_op = self.into_copy(start_lowered);
        let start_tmp = self.hidden_temp(Ty::Int, start.span);
        out.push(Stmt::Assign {
            local: start_tmp,
            value: RValue::Copy(start_op),
        });
        let end_lowered = self.lower_expr(end, out);
        let end_op = self.into_copy(end_lowered);
        let end_tmp = self.hidden_temp(Ty::Int, end.span);
        out.push(Stmt::Assign {
            local: end_tmp,
            value: RValue::Copy(end_op),
        });
        self.pop_scope_into(out);

        let boundary = self.scopes.len();
        self.push_raw_scope(Vec::new());
        self.loop_stack.push(LoopCtx {
            break_boundary: boundary,
            continue_boundary: boundary + 1,
        });
        let mut body_mir = Vec::new();
        self.lower_check_clauses(invariants, CheckKind::Invariant, &mut body_mir);
        self.lower_stmts(body, &mut body_mir);
        self.loop_stack.pop();
        out.push(Stmt::ForRange {
            var,
            start: Operand::Local(start_tmp),
            end: Operand::Local(end_tmp),
            body: body_mir,
            loop_id,
        });
        self.pop_scope_into(out);
    }

    fn lower_for_list(
        &mut self,
        var: LocalId,
        iterable: &Expr,
        invariants: &[hir::Clause],
        body: &[HirStmt],
        loop_id: u32,
        out: &mut Vec<Stmt>,
    ) {
        let elem_ty = match &iterable.ty {
            Ty::List(inner) => (**inner).clone(),
            _ => Ty::Int,
        };
        let mut loop_drops = Vec::new();
        let list = if let ExprKind::Local(id) = &iterable.kind {
            *id
        } else {
            let temp = self.hidden_temp(iterable.ty.clone(), iterable.span);
            self.push_raw_scope(Vec::new());
            let lowered = self.lower_expr(iterable, out);
            let value = match self.into_owned(lowered) {
                OwnedVal::Local(id) => RValue::MoveLocal(id),
                OwnedVal::StrLit(value) => RValue::StrLit(value),
            };
            out.push(Stmt::Assign { local: temp, value });
            self.pop_scope_into(out);
            loop_drops.push(temp);
            temp
        };

        let boundary = self.scopes.len();
        self.push_raw_scope(loop_drops);
        self.loop_stack.push(LoopCtx {
            break_boundary: boundary,
            continue_boundary: boundary + 1,
        });
        let mut body_mir = Vec::new();
        self.lower_check_clauses(invariants, CheckKind::Invariant, &mut body_mir);
        self.lower_stmts(body, &mut body_mir);
        self.loop_stack.pop();
        out.push(Stmt::ForList {
            var,
            list,
            elem_ty,
            body: body_mir,
            loop_id,
        });
        self.pop_scope_into(out);
    }

    fn lower_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[hir::MatchArm],
        span: Span,
        out: &mut Vec<Stmt>,
    ) {
        let scrutinee_tmp = self.hidden_temp(scrutinee.ty.clone(), span);
        self.push_raw_scope(Vec::new());
        let lowered = self.lower_expr(scrutinee, out);
        let value = if self.is_copy(&scrutinee.ty) {
            RValue::Copy(self.into_copy(lowered))
        } else {
            match self.into_owned(lowered) {
                OwnedVal::Local(id) => RValue::MoveLocal(id),
                OwnedVal::StrLit(value) => RValue::StrLit(value),
            }
        };
        out.push(Stmt::Assign {
            local: scrutinee_tmp,
            value,
        });
        self.pop_scope_into(out);

        let mut arms_mir = Vec::with_capacity(arms.len());
        for arm in arms {
            let mut binding_drops = Vec::new();
            for &binding in &arm.bindings {
                if let Some(local) = self.locals.get(binding as usize)
                    && !local.kind.is_ref()
                    && self.owns(&local.ty)
                {
                    binding_drops.push(binding);
                }
            }
            self.push_raw_scope(binding_drops);
            let mut arm_body = Vec::new();
            self.lower_stmts(&arm.body, &mut arm_body);
            self.pop_scope_into(&mut arm_body);
            arms_mir.push(Arm {
                variant: arm.variant,
                bindings: arm.bindings.clone(),
                body: arm_body,
            });
        }
        out.push(Stmt::Match {
            scrutinee: scrutinee_tmp,
            ty: scrutinee.ty.clone(),
            arms: arms_mir,
            span,
        });
    }

    fn lower_check_clauses(
        &mut self,
        clauses: &[hir::Clause],
        kind: CheckKind,
        out: &mut Vec<Stmt>,
    ) {
        for clause in clauses {
            self.push_raw_scope(Vec::new());
            let lowered = self.lower_expr(&clause.expr, out);
            let cond = self.into_copy(lowered);
            out.push(Stmt::Check(Check {
                kind,
                cond,
                span: clause.span,
                function: self.function_name.clone(),
                clause: clause.text.clone(),
            }));
            self.pop_scope_into(out);
        }
    }

    fn lower_ensures_checks(&mut self, out: &mut Vec<Stmt>) {
        if self.ensures.is_empty() {
            return;
        }
        let clauses = self.ensures.clone();
        self.lower_check_clauses(&clauses, CheckKind::Ensures, out);
    }

    fn lower_stmts(&mut self, stmts: &[HirStmt], out: &mut Vec<Stmt>) {
        for stmt in stmts {
            self.lower_stmt(stmt, out);
        }
    }

    fn lower_stmt(&mut self, stmt: &HirStmt, out: &mut Vec<Stmt>) {
        match stmt {
            HirStmt::Block { locals, body } => {
                self.push_scope_locals(locals);
                self.lower_stmts(body, out);
                self.pop_scope_into(out);
            }
            HirStmt::Assign { local, expr, .. } => self.lower_assign(*local, expr, out),
            HirStmt::AssignPlace { target, value, .. } => {
                self.lower_place_assign(target, value, out)
            }
            HirStmt::CompoundAssign {
                target,
                op,
                value,
                span,
            } => self.lower_compound_assign(target, *op, value, *span, out),
            HirStmt::OperatorCompoundPlace {
                target,
                value,
                method,
                shape,
                span,
                ..
            } => self.lower_operator_compound_place(target, value, *method, *shape, *span, out),
            HirStmt::Swap { first, second, .. } => self.lower_swap(first, second, out),
            HirStmt::ParallelAssign {
                targets, values, ..
            } => self.lower_parallel_assign(targets, values, out),
            HirStmt::Destructure { value, targets } => self.lower_destructure(value, targets, out),
            HirStmt::Expr(expr) => {
                let _ = self.lower_expr(expr, out);
            }
            HirStmt::Return { value, span } => {
                self.lower_return(value.as_ref(), *span, out);
            }
            HirStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_op = self.lower_condition(cond, out);
                let mut then_mir = Vec::new();
                self.lower_stmts(then_body, &mut then_mir);
                let mut else_mir = Vec::new();
                if let Some(body) = else_body {
                    self.lower_stmts(body, &mut else_mir);
                }
                out.push(Stmt::If {
                    cond: cond_op,
                    then_body: then_mir,
                    else_body: else_mir,
                });
            }
            HirStmt::While {
                cond,
                invariants,
                body,
            } => self.lower_while(cond, invariants, body, out),
            HirStmt::For {
                var,
                start,
                end,
                invariants,
                body,
                loop_id,
            } => self.lower_for_range(*var, start, end, invariants, body, *loop_id, out),
            HirStmt::ForList {
                var,
                iterable,
                invariants,
                body,
                loop_id,
            } => self.lower_for_list(*var, iterable, invariants, body, *loop_id, out),
            HirStmt::Match {
                scrutinee,
                arms,
                span,
            } => self.lower_match(scrutinee, arms, *span, out),
            HirStmt::Break(span) => {
                let boundary = self
                    .loop_stack
                    .last()
                    .map(|ctx| ctx.break_boundary)
                    .unwrap_or(0);
                self.emit_drops_from(out, boundary);
                out.push(Stmt::Break(*span));
            }
            HirStmt::Continue(span) => {
                let boundary = self
                    .loop_stack
                    .last()
                    .map(|ctx| ctx.continue_boundary)
                    .unwrap_or(0);
                self.emit_drops_from(out, boundary);
                out.push(Stmt::Continue(*span));
            }
            HirStmt::Assert { cond, text, span } => {
                self.push_raw_scope(Vec::new());
                let lowered = self.lower_expr(cond, out);
                let cond = self.into_copy(lowered);
                out.push(Stmt::Check(Check {
                    kind: CheckKind::Assert,
                    cond,
                    span: *span,
                    function: self.function_name.clone(),
                    clause: text.clone(),
                }));
                self.pop_scope_into(out);
            }
        }
    }
}
