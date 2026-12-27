//! Derived control-flow graph view over structured MIR (D130).
//!
//! Structured MIR remains the executable/interpreter form. This module builds
//! a typed CFG view with basic blocks and explicit terminator edges for
//! branches, loops, matches, returns, break/continue, runtime checks, and
//! potentially trapping statements. Blocks reuse MIR places/operands/types,
//! and traps reuse the canonical [`crate::trap::Trap`] descriptions. The view
//! is analysis-only and changes no IR, interpreter, or proof output.

use std::collections::{BTreeSet, VecDeque};

use crate::diag::Span;
use crate::hir::{BinOp, LocalId, Ty};
use crate::mir::{self, Check, Operand, Place, RValue, Stmt};
use crate::trap::Trap;

pub type BlockId = usize;

/// One function's control-flow graph in deterministic MIR order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cfg {
    pub name: String,
    pub symbol: String,
    pub entry: BlockId,
    pub blocks: Vec<BasicBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasicBlock {
    pub id: BlockId,
    /// Non-control statements evaluated in order before the terminator.
    /// Potentially trapping statements are placed here followed by a
    /// [`Terminator::Fallible`] that names their normal and trap edges.
    pub stmts: Vec<Stmt>,
    pub terminator: Terminator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchEdge {
    pub variant: u32,
    pub target: BlockId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Terminator {
    Goto(BlockId),
    Branch {
        cond: Operand,
        then_block: BlockId,
        else_block: BlockId,
    },
    Match {
        scrutinee: LocalId,
        ty: Ty,
        arms: Vec<MatchEdge>,
        span: Span,
    },
    /// A single potentially trapping statement; `next` is the normal edge and
    /// `trap` is the abort edge whose block holds the missed trap sites.
    Fallible {
        next: BlockId,
        trap: BlockId,
    },
    /// A runtime contract/assert check; `fail` is the trap edge block.
    Check {
        check: Check,
        pass: BlockId,
        fail: BlockId,
    },
    /// A loop header that enters `body` while the range/list iteration
    /// condition holds and exits to `exit` otherwise.
    ForRange {
        var: LocalId,
        start: Operand,
        end: Operand,
        body: BlockId,
        exit: BlockId,
        loop_id: u32,
    },
    ForList {
        var: LocalId,
        list: LocalId,
        elem_ty: Ty,
        body: BlockId,
        exit: BlockId,
        loop_id: u32,
    },
    Return {
        value: Option<Operand>,
        span: Span,
    },
    Break {
        target: BlockId,
        span: Span,
    },
    Continue {
        target: BlockId,
        span: Span,
    },
    /// Abort exit with one or more canonical trap descriptions.
    Trap {
        traps: Vec<Trap>,
    },
}

impl Terminator {
    pub fn successors(&self) -> Vec<BlockId> {
        match self {
            Terminator::Goto(target)
            | Terminator::Break { target, .. }
            | Terminator::Continue { target, .. } => vec![*target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![*then_block, *else_block],
            Terminator::Match { arms, .. } => arms.iter().map(|arm| arm.target).collect(),
            Terminator::Fallible { next, trap } => vec![*next, *trap],
            Terminator::Check { pass, fail, .. } => vec![*pass, *fail],
            Terminator::ForRange { body, exit, .. } | Terminator::ForList { body, exit, .. } => {
                vec![*body, *exit]
            }
            Terminator::Return { .. } | Terminator::Trap { .. } => Vec::new(),
        }
    }

    fn visit_targets(
        &self,
        mut f: impl FnMut(BlockId) -> Result<(), String>,
    ) -> Result<(), String> {
        match self {
            Terminator::Goto(target)
            | Terminator::Break { target, .. }
            | Terminator::Continue { target, .. } => f(*target),
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => {
                f(*then_block)?;
                f(*else_block)
            }
            Terminator::Match { arms, .. } => {
                for arm in arms {
                    f(arm.target)?;
                }
                Ok(())
            }
            Terminator::Fallible { next, trap } => {
                f(*next)?;
                f(*trap)
            }
            Terminator::Check { pass, fail, .. } => {
                f(*pass)?;
                f(*fail)
            }
            Terminator::ForRange { body, exit, .. } | Terminator::ForList { body, exit, .. } => {
                f(*body)?;
                f(*exit)
            }
            Terminator::Return { .. } | Terminator::Trap { .. } => Ok(()),
        }
    }
}

impl Cfg {
    pub fn successors(&self, block: BlockId) -> Vec<BlockId> {
        self.blocks[block].terminator.successors()
    }

    /// Blocks reachable from the entry block in deterministic BFS order.
    pub fn reachable(&self) -> Vec<BlockId> {
        let mut seen = vec![false; self.blocks.len()];
        let mut queue = VecDeque::new();
        let mut out = Vec::new();
        if self.blocks.is_empty() || self.entry >= self.blocks.len() {
            return out;
        }
        seen[self.entry] = true;
        queue.push_back(self.entry);
        while let Some(id) = queue.pop_front() {
            out.push(id);
            for next in self.successors(id) {
                if next < seen.len() && !seen[next] {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
        out
    }

    /// Predecessor block lists in deterministic block-id order with duplicate
    /// edges collapsed and out-of-range targets ignored.
    pub fn predecessors(&self) -> Vec<Vec<BlockId>> {
        let mut preds: Vec<BTreeSet<BlockId>> = vec![BTreeSet::new(); self.blocks.len()];
        for (id, block) in self.blocks.iter().enumerate() {
            for target in block.terminator.successors() {
                if target < self.blocks.len() {
                    preds[target].insert(id);
                }
            }
        }
        preds
            .into_iter()
            .map(|set| set.into_iter().collect())
            .collect()
    }

    /// Dominator sets over reachable blocks (D209). The entry dominates only
    /// itself; unreachable blocks have empty sets. Deterministic fixed point
    /// over block ids.
    pub fn dominators(&self) -> Vec<BTreeSet<BlockId>> {
        let reachable: BTreeSet<BlockId> = self.reachable().into_iter().collect();
        let preds = self.predecessors();
        let mut dom: Vec<BTreeSet<BlockId>> = self
            .blocks
            .iter()
            .enumerate()
            .map(|(id, _)| {
                if id == self.entry {
                    BTreeSet::from([id])
                } else if reachable.contains(&id) {
                    reachable.clone()
                } else {
                    BTreeSet::new()
                }
            })
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for id in 0..self.blocks.len() {
                if id == self.entry || !reachable.contains(&id) {
                    continue;
                }
                let reachable_preds: Vec<BlockId> = preds[id]
                    .iter()
                    .copied()
                    .filter(|pred| reachable.contains(pred))
                    .collect();
                let mut next = if reachable_preds.is_empty() {
                    BTreeSet::new()
                } else {
                    let mut iter = reachable_preds.iter();
                    let mut acc = dom[*iter.next().expect("non-empty predecessors")].clone();
                    for pred in iter {
                        acc = acc.intersection(&dom[*pred]).copied().collect();
                    }
                    acc
                };
                next.insert(id);
                if next != dom[id] {
                    dom[id] = next;
                    changed = true;
                }
            }
        }
        dom
    }

    /// Immediate dominator per block (D209): `None` for the entry and
    /// unreachable blocks.
    pub fn immediate_dominators(&self) -> Vec<Option<BlockId>> {
        let dom = self.dominators();
        (0..self.blocks.len())
            .map(|id| {
                if id == self.entry || dom[id].is_empty() {
                    return None;
                }
                let strict: Vec<BlockId> = dom[id]
                    .iter()
                    .copied()
                    .filter(|candidate| *candidate != id)
                    .collect();
                strict.iter().copied().find(|candidate| {
                    strict
                        .iter()
                        .all(|other| other == candidate || dom[*candidate].contains(other))
                })
            })
            .collect()
    }

    /// Dominance frontier per block for reachable blocks (D209), computed
    /// from immediate dominators in deterministic order.
    pub fn dominance_frontier(&self) -> Vec<BTreeSet<BlockId>> {
        let reachable: BTreeSet<BlockId> = self.reachable().into_iter().collect();
        let preds = self.predecessors();
        let idom = self.immediate_dominators();
        let mut frontier: Vec<BTreeSet<BlockId>> = vec![BTreeSet::new(); self.blocks.len()];
        for block in 0..self.blocks.len() {
            if !reachable.contains(&block) {
                continue;
            }
            let reachable_preds: Vec<BlockId> = preds[block]
                .iter()
                .copied()
                .filter(|pred| reachable.contains(pred))
                .collect();
            if reachable_preds.len() < 2 {
                continue;
            }
            let stop = idom[block];
            for pred in reachable_preds {
                let mut runner = Some(pred);
                while let Some(current) = runner {
                    if Some(current) == stop {
                        break;
                    }
                    frontier[current].insert(block);
                    runner = idom[current];
                }
            }
        }
        frontier
    }

    /// Back edges `(tail, head)` where the head dominates the tail, in
    /// deterministic block order (D209).
    pub fn back_edges(&self) -> Vec<(BlockId, BlockId)> {
        let dom = self.dominators();
        let mut out = Vec::new();
        for (id, block) in self.blocks.iter().enumerate() {
            if dom[id].is_empty() {
                continue;
            }
            for target in block.terminator.successors() {
                if target < self.blocks.len() && dom[target].contains(&id) && target != id {
                    out.push((id, target));
                }
            }
        }
        out
    }

    /// All trap sites recorded in trap exit blocks, in block order.
    pub fn trap_sites(&self) -> Vec<&Trap> {
        let mut out = Vec::new();
        for block in &self.blocks {
            if let Terminator::Trap { traps } = &block.terminator {
                out.extend(traps.iter());
            }
        }
        out
    }

    /// Check block ids, terminator targets, match arm uniqueness, and trap
    /// block shape. Unreachable blocks are permitted because structured MIR
    /// may contain statements after `return`/`break`/`continue`.
    pub fn validate(&self) -> Result<(), String> {
        if self.blocks.is_empty() {
            return Err(format!("function `{}` CFG has no blocks", self.name));
        }
        if self.entry >= self.blocks.len() {
            return Err(format!(
                "function `{}` CFG entry block {} is out of range",
                self.name, self.entry
            ));
        }
        for (index, block) in self.blocks.iter().enumerate() {
            if block.id != index {
                return Err(format!(
                    "function `{}` CFG block id {} does not match index {index}",
                    self.name, block.id
                ));
            }
            let check = |target: BlockId| -> Result<(), String> {
                if target >= self.blocks.len() {
                    Err(format!(
                        "function `{}` CFG block {index} targets out-of-range block {target}",
                        self.name
                    ))
                } else {
                    Ok(())
                }
            };
            block.terminator.visit_targets(check)?;
            match &block.terminator {
                Terminator::Match { arms, .. } => {
                    let mut seen = BTreeSet::new();
                    for arm in arms {
                        if !seen.insert(arm.variant) {
                            return Err(format!(
                                "function `{}` CFG match block {index} has duplicate variant {}",
                                self.name, arm.variant
                            ));
                        }
                    }
                }
                Terminator::Trap { traps } => {
                    if traps.is_empty() {
                        return Err(format!(
                            "function `{}` CFG trap block {index} has no trap sites",
                            self.name
                        ));
                    }
                }
                Terminator::Fallible { trap, .. } | Terminator::Check { fail: trap, .. } => {
                    if !matches!(self.blocks[*trap].terminator, Terminator::Trap { .. }) {
                        return Err(format!(
                            "function `{}` CFG block {index} trap edge does not target a trap block",
                            self.name
                        ));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Build the CFG view for every function in deterministic MIR order.
pub fn build_program_cfgs(program: &mir::Program) -> Vec<Cfg> {
    program.functions.iter().map(build_function_cfg).collect()
}

/// Build the CFG view for one MIR function.
pub fn build_function_cfg(function: &mir::Function) -> Cfg {
    let mut builder = Builder {
        blocks: Vec::new(),
        loop_stack: Vec::new(),
    };
    let entry = builder.new_block();
    let end = builder.build_seq(&function.body, Some(entry));
    if let Some(end) = end {
        builder.terminate(
            end,
            Terminator::Return {
                value: None,
                span: Span::new(1, 1),
            },
        );
    }
    let blocks = builder
        .blocks
        .into_iter()
        .enumerate()
        .map(|(id, block)| BasicBlock {
            id,
            stmts: block.stmts,
            terminator: block
                .terminator
                .expect("every CFG block is terminated during construction"),
        })
        .collect();
    Cfg {
        name: function.name.clone(),
        symbol: function.symbol.clone(),
        entry,
        blocks,
    }
}

struct LoopTargets {
    continue_block: BlockId,
    break_block: BlockId,
}

struct PendingBlock {
    stmts: Vec<Stmt>,
    terminator: Option<Terminator>,
}

struct Builder {
    blocks: Vec<PendingBlock>,
    loop_stack: Vec<LoopTargets>,
}

impl Builder {
    fn new_block(&mut self) -> BlockId {
        let id = self.blocks.len();
        self.blocks.push(PendingBlock {
            stmts: Vec::new(),
            terminator: None,
        });
        id
    }

    fn ensure(&mut self, current: Option<BlockId>) -> BlockId {
        match current {
            Some(id) => id,
            None => self.new_block(),
        }
    }

    fn terminate(&mut self, id: BlockId, terminator: Terminator) {
        debug_assert!(self.blocks[id].terminator.is_none());
        self.blocks[id].terminator = Some(terminator);
    }

    fn build_seq(&mut self, stmts: &[Stmt], mut current: Option<BlockId>) -> Option<BlockId> {
        for stmt in stmts {
            current = self.build_stmt(stmt, current);
        }
        current
    }

    fn build_stmt(&mut self, stmt: &Stmt, current: Option<BlockId>) -> Option<BlockId> {
        match stmt {
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let current = self.ensure(current);
                let then_block = self.new_block();
                let else_block = self.new_block();
                let join = self.new_block();
                self.terminate(
                    current,
                    Terminator::Branch {
                        cond: cond.clone(),
                        then_block,
                        else_block,
                    },
                );
                if let Some(end) = self.build_seq(then_body, Some(then_block)) {
                    self.terminate(end, Terminator::Goto(join));
                }
                if let Some(end) = self.build_seq(else_body, Some(else_block)) {
                    self.terminate(end, Terminator::Goto(join));
                }
                Some(join)
            }
            Stmt::Loop { body } => {
                let current = self.ensure(current);
                let header = self.new_block();
                let exit = self.new_block();
                self.terminate(current, Terminator::Goto(header));
                self.loop_stack.push(LoopTargets {
                    continue_block: header,
                    break_block: exit,
                });
                let end = self.build_seq(body, Some(header));
                self.loop_stack.pop();
                if let Some(end) = end {
                    self.terminate(end, Terminator::Goto(header));
                }
                Some(exit)
            }
            Stmt::ForRange {
                var,
                start,
                end,
                body,
                loop_id,
            } => {
                let current = self.ensure(current);
                let header = self.new_block();
                let body_block = self.new_block();
                let exit = self.new_block();
                self.terminate(current, Terminator::Goto(header));
                self.terminate(
                    header,
                    Terminator::ForRange {
                        var: *var,
                        start: start.clone(),
                        end: end.clone(),
                        body: body_block,
                        exit,
                        loop_id: *loop_id,
                    },
                );
                self.loop_stack.push(LoopTargets {
                    continue_block: header,
                    break_block: exit,
                });
                let body_end = self.build_seq(body, Some(body_block));
                self.loop_stack.pop();
                if let Some(end) = body_end {
                    self.terminate(end, Terminator::Goto(header));
                }
                Some(exit)
            }
            Stmt::ForList {
                var,
                list,
                elem_ty,
                body,
                loop_id,
            } => {
                let current = self.ensure(current);
                let header = self.new_block();
                let body_block = self.new_block();
                let exit = self.new_block();
                self.terminate(current, Terminator::Goto(header));
                self.terminate(
                    header,
                    Terminator::ForList {
                        var: *var,
                        list: *list,
                        elem_ty: elem_ty.clone(),
                        body: body_block,
                        exit,
                        loop_id: *loop_id,
                    },
                );
                self.loop_stack.push(LoopTargets {
                    continue_block: header,
                    break_block: exit,
                });
                let body_end = self.build_seq(body, Some(body_block));
                self.loop_stack.pop();
                if let Some(end) = body_end {
                    self.terminate(end, Terminator::Goto(header));
                }
                Some(exit)
            }
            Stmt::Match {
                scrutinee,
                ty,
                arms,
                span,
            } => {
                let current = self.ensure(current);
                let exit = self.new_block();
                let arm_blocks: Vec<BlockId> = arms.iter().map(|_| self.new_block()).collect();
                let edges = arms
                    .iter()
                    .zip(&arm_blocks)
                    .map(|(arm, target)| MatchEdge {
                        variant: arm.variant,
                        target: *target,
                    })
                    .collect();
                self.terminate(
                    current,
                    Terminator::Match {
                        scrutinee: *scrutinee,
                        ty: ty.clone(),
                        arms: edges,
                        span: *span,
                    },
                );
                for (arm, target) in arms.iter().zip(arm_blocks) {
                    if let Some(end) = self.build_seq(&arm.body, Some(target)) {
                        self.terminate(end, Terminator::Goto(exit));
                    }
                }
                Some(exit)
            }
            Stmt::Return { value, span } => {
                if let Some(current) = current {
                    self.terminate(
                        current,
                        Terminator::Return {
                            value: value.clone(),
                            span: *span,
                        },
                    );
                }
                None
            }
            Stmt::Break(span) => {
                if let Some(current) = current {
                    let target = self
                        .loop_stack
                        .last()
                        .map(|targets| targets.break_block)
                        .unwrap_or(current);
                    self.terminate(
                        current,
                        Terminator::Break {
                            target,
                            span: *span,
                        },
                    );
                }
                None
            }
            Stmt::Continue(span) => {
                if let Some(current) = current {
                    let target = self
                        .loop_stack
                        .last()
                        .map(|targets| targets.continue_block)
                        .unwrap_or(current);
                    self.terminate(
                        current,
                        Terminator::Continue {
                            target,
                            span: *span,
                        },
                    );
                }
                None
            }
            Stmt::Check(check) => {
                let current = self.ensure(current);
                let pass = self.new_block();
                let fail = self.new_block();
                self.terminate(
                    current,
                    Terminator::Check {
                        check: check.clone(),
                        pass,
                        fail,
                    },
                );
                self.terminate(
                    fail,
                    Terminator::Trap {
                        traps: vec![Trap::check(
                            check.kind,
                            check.span,
                            &check.function,
                            &check.clause,
                        )],
                    },
                );
                Some(pass)
            }
            _ => {
                let current = self.ensure(current);
                let traps = statement_traps(stmt);
                self.blocks[current].stmts.push(stmt.clone());
                if traps.is_empty() {
                    Some(current)
                } else {
                    let next = self.new_block();
                    let trap = self.new_block();
                    self.terminate(current, Terminator::Fallible { next, trap });
                    self.terminate(trap, Terminator::Trap { traps });
                    Some(next)
                }
            }
        }
    }
}

fn statement_traps(stmt: &Stmt) -> Vec<Trap> {
    let mut traps = Vec::new();
    match stmt {
        Stmt::Assign { value, .. } => collect_rvalue_traps(value, &mut traps),
        Stmt::AssignPlace { place, value, .. } => {
            collect_place_traps(place, &mut traps);
            collect_rvalue_traps(value, &mut traps);
        }
        Stmt::CompoundAssign { place, value, .. } => {
            collect_place_traps(place, &mut traps);
            collect_rvalue_traps(value, &mut traps);
        }
        Stmt::Swap { left, right, .. } => {
            collect_place_traps(left, &mut traps);
            collect_place_traps(right, &mut traps);
        }
        Stmt::Destructure { value, .. } => collect_rvalue_traps(value, &mut traps),
        Stmt::Expr(value) => collect_rvalue_traps(value, &mut traps),
        Stmt::Drop(_) => {}
        Stmt::Return { .. }
        | Stmt::If { .. }
        | Stmt::Loop { .. }
        | Stmt::ForRange { .. }
        | Stmt::ForList { .. }
        | Stmt::Match { .. }
        | Stmt::Break(_)
        | Stmt::Continue(_)
        | Stmt::Check(_) => {}
    }
    traps.sort_by_key(|trap| {
        (
            trap.span.source,
            trap.span.line,
            trap.span.col,
            trap.kind as u8,
            trap.detail.clone(),
        )
    });
    traps.dedup();
    traps
}

fn collect_place_traps(place: &Place, traps: &mut Vec<Trap>) {
    match place {
        Place::Local(_) => {}
        Place::Field { base, .. } => collect_place_traps(base, traps),
        Place::Index { base, span, .. } => {
            collect_place_traps(base, traps);
            traps.push(Trap::new(crate::trap::TrapKind::IndexOutOfBounds, *span));
        }
        Place::Lane { base, span, .. } => {
            collect_place_traps(base, traps);
            traps.push(Trap::new(crate::trap::TrapKind::LaneOutOfBounds, *span));
        }
    }
}

fn collect_rvalue_traps(value: &RValue, traps: &mut Vec<Trap>) {
    use crate::trap::TrapKind;
    match value {
        RValue::Copy(_)
        | RValue::StrLit(_)
        | RValue::MoveLocal(_)
        | RValue::Print { .. }
        | RValue::Len { .. }
        | RValue::ListLit { .. }
        | RValue::TupleLit { .. }
        | RValue::StructLit { .. }
        | RValue::EnumLit { .. }
        | RValue::VectorLit { .. }
        | RValue::VectorSplat { .. }
        | RValue::VectorSelect { .. }
        | RValue::VectorAny { .. }
        | RValue::VectorAll { .. }
        | RValue::VectorReduceMin { .. }
        | RValue::VectorReduceMax { .. }
        | RValue::VectorMin { .. }
        | RValue::VectorMax { .. }
        | RValue::VectorReverse { .. } => {}
        RValue::Clone { place, .. } => collect_place_traps(place, traps),
        RValue::Unary { op, span, .. } => {
            if matches!(op, crate::hir::UnaryOp::Neg) {
                traps.push(Trap::new(TrapKind::OverflowNeg, *span));
            }
        }
        RValue::Binary { op, span, .. } => match op {
            BinOp::Add => traps.push(Trap::new(TrapKind::OverflowAdd, *span)),
            BinOp::Sub => traps.push(Trap::new(TrapKind::OverflowSub, *span)),
            BinOp::Mul => traps.push(Trap::new(TrapKind::OverflowMul, *span)),
            BinOp::Div => {
                traps.push(Trap::new(TrapKind::DivByZero, *span));
                traps.push(Trap::new(TrapKind::OverflowDiv, *span));
            }
            BinOp::Mod => {
                traps.push(Trap::new(TrapKind::RemByZero, *span));
                traps.push(Trap::new(TrapKind::OverflowRem, *span));
            }
            BinOp::Eq
            | BinOp::Ne
            | BinOp::Lt
            | BinOp::Le
            | BinOp::Gt
            | BinOp::Ge
            | BinOp::And
            | BinOp::Or => {}
        },
        RValue::ParallelMap { span, .. } => {
            traps.push(Trap::new(TrapKind::ParallelCount, *span));
        }
        RValue::Call { .. } => {}
        RValue::Field { base, .. } => collect_place_traps(base, traps),
        RValue::Index { base, span, .. } => {
            collect_place_traps(base, traps);
            traps.push(Trap::new(TrapKind::IndexOutOfBounds, *span));
        }
        RValue::LaneExtract { span, .. } | RValue::LaneInsert { span, .. } => {
            traps.push(Trap::new(TrapKind::LaneOutOfBounds, *span));
        }
        RValue::VectorReduceAdd { span, .. } => {
            traps.push(Trap::new(TrapKind::OverflowAdd, *span));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfgs_for(source: &str) -> Vec<Cfg> {
        let mir = crate::compile_to_mir(source, "cfg_test.octo").expect("source compiles");
        build_program_cfgs(&mir)
    }

    fn cfg_for(source: &str, name: &str) -> Cfg {
        cfgs_for(source)
            .into_iter()
            .find(|cfg| cfg.name == name)
            .expect("function cfg exists")
    }

    #[test]
    fn builds_branch_loop_match_cfg_and_validates() {
        let source = r#"enum Mode:
    A
    B(Int)

def choose(m: Mode) -> Int:
    match m:
        case Mode.A:
            return 0
        case Mode.B(v):
            return v

def main():
    total = 0
    for i in 0..3:
        if i == 1:
            continue
        total += i
    while total > 0:
        total -= 1
        if total == 5:
            break
    match Mode.B(total):
        case Mode.A:
            total = 1
        case Mode.B(v):
            total = v
    if total > 0:
        total = 2
    else:
        total = 3
    print(choose(Mode.A))
"#;
        let cfgs = cfgs_for(source);
        assert!(!cfgs.is_empty());
        for cfg in &cfgs {
            cfg.validate().expect("CFG validates");
            assert!(!cfg.reachable().is_empty());
        }
        let main = cfg_for(source, "main");
        assert_eq!(main.entry, 0);
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::ForRange { .. }))
        );
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::Branch { .. }))
        );
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::Match { .. }))
        );
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::Continue { .. }))
        );
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::Break { .. }))
        );
        assert!(
            main.blocks
                .iter()
                .any(|block| matches!(block.terminator, Terminator::Return { .. }))
        );
        let branch = main
            .blocks
            .iter()
            .find_map(|block| match &block.terminator {
                Terminator::Branch {
                    cond,
                    then_block,
                    else_block,
                } => Some((cond.clone(), *then_block, *else_block)),
                _ => None,
            })
            .expect("branch block");
        assert!(matches!(branch.0, Operand::Local(_)));
        assert_eq!(main.successors(0).len(), 1);
        assert_eq!(
            main.reachable().len() > 0,
            true,
            "branch targets are reachable"
        );
        let _ = (branch.1, branch.2);
        let choose = cfg_for(source, "choose");
        let match_block = choose
            .blocks
            .iter()
            .find_map(|block| match &block.terminator {
                Terminator::Match { arms, .. } => Some(arms.clone()),
                _ => None,
            })
            .expect("match block");
        assert_eq!(match_block.len(), 2);
        assert_eq!(choose.successors(0).len(), 2);
    }

    #[test]
    fn models_checks_and_trap_sites_explicitly() {
        let source = r#"def risky(xs: List[Int], i: Int) -> Int:
    requires len(xs) >= 0
    assert i >= 0
    a = xs[0]
    b = a / 2
    c = -b
    return c + 1

def main():
    print(0)
"#;
        let cfg = cfg_for(source, "risky");
        cfg.validate().expect("CFG validates");
        let check_blocks: Vec<_> = cfg
            .blocks
            .iter()
            .filter_map(|block| match &block.terminator {
                Terminator::Check { check, fail, .. } => Some((check.kind, *fail)),
                _ => None,
            })
            .collect();
        assert_eq!(check_blocks.len(), 2);
        assert!(
            check_blocks
                .iter()
                .all(|(_, fail)| matches!(cfg.blocks[*fail].terminator, Terminator::Trap { .. }))
        );
        let fallible_blocks: Vec<_> = cfg
            .blocks
            .iter()
            .filter(|block| matches!(block.terminator, Terminator::Fallible { .. }))
            .collect();
        assert!(!fallible_blocks.is_empty());
        let traps = cfg.trap_sites();
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::Requires)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::Assert)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::IndexOutOfBounds)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::DivByZero)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::OverflowDiv)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::OverflowNeg)
        );
        assert!(
            traps
                .iter()
                .any(|trap| trap.kind == crate::trap::TrapKind::OverflowAdd)
        );
    }

    #[test]
    fn keeps_unreachable_continuations_and_rejects_bad_graphs() {
        let source = r#"def early(x: Int) -> Int:
    assert x >= 0
    if x > 0:
        return 1
    else:
        return 2
    x = 3
    return x

def main():
    print(early(1))
"#;
        let cfg = cfg_for(source, "early");
        cfg.validate().expect("CFG validates");
        assert!(cfg.reachable().len() < cfg.blocks.len());
        let mut bad = cfg.clone();
        bad.blocks[0].terminator = Terminator::Goto(cfg.blocks.len() + 10);
        assert!(bad.validate().is_err());

        let mut bad_id = cfg.clone();
        bad_id.blocks[0].id = 99;
        assert!(bad_id.validate().is_err());

        let mut bad_trap = cfg.clone();
        let fail_targets: Vec<BlockId> = bad_trap
            .blocks
            .iter()
            .filter_map(|block| match &block.terminator {
                Terminator::Check { fail, .. } => Some(*fail),
                _ => None,
            })
            .collect();
        for target in fail_targets {
            bad_trap.blocks[target].terminator = Terminator::Goto(0);
        }
        assert!(bad_trap.validate().is_err());

        let mut empty_trap = cfg.clone();
        for block in &mut empty_trap.blocks {
            if let Terminator::Trap { traps } = &mut block.terminator {
                traps.clear();
            }
        }
        assert!(empty_trap.validate().is_err());
    }
    fn all_simple_paths(cfg: &Cfg, target: BlockId) -> Vec<Vec<BlockId>> {
        fn walk(
            cfg: &Cfg,
            current: BlockId,
            target: BlockId,
            path: &mut Vec<BlockId>,
            out: &mut Vec<Vec<BlockId>>,
        ) {
            if current == target {
                out.push(path.clone());
                return;
            }
            for next in cfg.successors(current) {
                if next < cfg.blocks.len() && !path.contains(&next) {
                    path.push(next);
                    walk(cfg, next, target, path, out);
                    path.pop();
                }
            }
        }
        let mut out = Vec::new();
        let mut path = vec![cfg.entry];
        walk(cfg, cfg.entry, target, &mut path, &mut out);
        out
    }

    fn path_dominators(cfg: &Cfg, target: BlockId) -> BTreeSet<BlockId> {
        let paths = all_simple_paths(cfg, target);
        let Some(first) = paths.first() else {
            return BTreeSet::new();
        };
        let mut dom: BTreeSet<BlockId> = first.iter().copied().collect();
        for path in &paths[1..] {
            let blocks: BTreeSet<BlockId> = path.iter().copied().collect();
            dom = dom.intersection(&blocks).copied().collect();
        }
        dom
    }

    #[test]
    fn computes_predecessors_dominators_frontiers_and_back_edges() {
        let source = r#"def diamond(x: Bool) -> Int:
    y = 0
    if x:
        y = 1
    else:
        y = 2
    if y > 1:
        return 1
    return 0

def loop(n: Int) -> Int:
    requires n >= 0
    assert n >= 0
    total = 0
    i = 0
    while i < n:
        total = total + i
        i = i + 1
    return total

def main():
    print(diamond(True))
    print(loop(3))
"#;
        for cfg in cfgs_for(source) {
            cfg.validate().expect("CFG validates");
            let dom = cfg.dominators();
            let idom = cfg.immediate_dominators();
            let reachable: BTreeSet<BlockId> = cfg.reachable().into_iter().collect();
            for id in 0..cfg.blocks.len() {
                if !reachable.contains(&id) {
                    assert!(dom[id].is_empty());
                    assert_eq!(idom[id], None);
                    continue;
                }
                assert!(dom[id].contains(&id));
                assert!(dom[id].contains(&cfg.entry));
                if id != cfg.entry {
                    let immediate = idom[id].expect("reachable non-entry has idom");
                    assert!(immediate != id);
                    assert!(dom[id].contains(&immediate));
                    for other in dom[id].iter().copied().filter(|other| *other != id) {
                        if other != immediate {
                            assert!(
                                dom[immediate].contains(&other),
                                "idom {immediate} should be dominated by strict dominator {other}"
                            );
                        }
                    }
                }
            }
        }

        let diamond = cfg_for(source, "diamond");
        let dom = diamond.dominators();
        let idom = diamond.immediate_dominators();
        let preds = diamond.predecessors();
        let branch = diamond
            .blocks
            .iter()
            .position(|block| matches!(block.terminator, Terminator::Branch { .. }))
            .expect("branch block");
        let successors = diamond.successors(branch);
        assert_eq!(successors.len(), 2);
        if successors[0] != successors[1] {
            assert!(!dom[successors[0]].contains(&successors[1]));
            assert!(!dom[successors[1]].contains(&successors[0]));
        }
        let merge = (0..diamond.blocks.len())
            .find(|id| *id != diamond.entry && preds[*id].len() >= 2)
            .expect("merge block");
        let frontier = diamond.dominance_frontier();
        for pred in &preds[merge] {
            if Some(*pred) != idom[merge] {
                assert!(
                    frontier[*pred].contains(&merge),
                    "merge {merge} should be in frontier of {pred}"
                );
            }
        }

        let loop_cfg = cfg_for(source, "loop");
        let backs = loop_cfg.back_edges();
        assert!(!backs.is_empty(), "loop CFG should have a back edge");
        let loop_dom = loop_cfg.dominators();
        for (tail, head) in &backs {
            assert!(loop_dom[*head].contains(tail));
        }
    }

    #[test]
    fn dominators_agree_with_simple_path_enumeration() {
        let source = r#"def tiny(x: Int) -> Int:
    assert x >= 0
    if x > 0:
        x = x + 1
    else:
        x = x - 1
    if x == 2:
        x = 0
    return x

def main():
    print(tiny(3))
"#;
        for cfg in cfgs_for(source) {
            cfg.validate().expect("CFG validates");
            let dom = cfg.dominators();
            let reachable: BTreeSet<BlockId> = cfg.reachable().into_iter().collect();
            for id in 0..cfg.blocks.len() {
                if reachable.contains(&id) {
                    assert_eq!(
                        dom[id],
                        path_dominators(&cfg, id),
                        "dominators for block {id} in `{}`",
                        cfg.name
                    );
                } else {
                    assert!(dom[id].is_empty());
                }
            }
        }
    }
}
