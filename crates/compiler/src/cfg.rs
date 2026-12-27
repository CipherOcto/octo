//! Derived control-flow graph view over structured MIR (D130).
//!
//! Structured MIR remains the executable/interpreter form. This module builds
//! a typed CFG view with basic blocks and explicit terminator edges for
//! branches, loops, matches, returns, break/continue, runtime checks, and
//! potentially trapping statements. Blocks reuse MIR places/operands/types,
//! and traps reuse the canonical [`crate::trap::Trap`] descriptions. The view
//! is analysis-only and changes no IR, interpreter, or proof output.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::diag::Span;
use crate::hir::{BinOp, LocalId, Ty};
use crate::mir::{self, CallArg, Check, Init, Operand, OwnedVal, Place, RValue, Stmt};
use crate::trap::Trap;

pub type BlockId = usize;

/// One function's control-flow graph in deterministic MIR order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cfg {
    pub name: String,
    pub symbol: String,
    pub entry: BlockId,
    pub blocks: Vec<BasicBlock>,
    /// Number of MIR locals in the function (D214).
    pub local_count: usize,
    /// Parameter locals initialized as holding ownership at entry (D214).
    pub params: Vec<LocalId>,
}

/// Block-boundary liveness sets over MIR locals (D210).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Liveness {
    pub live_in: Vec<BTreeSet<LocalId>>,
    pub live_out: Vec<BTreeSet<LocalId>>,
}

/// Availability of an owned local value in the move/drop-state analysis
/// (D214). `Empty` means definitely moved or dropped, `Full` means definitely
/// present, and `Maybe` is the conservative join of differing paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalAvailability {
    Empty,
    Full,
    Maybe,
}

/// Block-boundary move/drop states over MIR locals (D214). Missing entries in
/// a block map mean `LocalAvailability::Empty`; unreachable blocks have
/// `None` entries in both vectors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveStates {
    pub state_in: Vec<Option<BTreeMap<LocalId, LocalAvailability>>>,
    pub state_out: Vec<Option<BTreeMap<LocalId, LocalAvailability>>>,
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
    /// Binding locals defined when entering the arm target (D210).
    pub bindings: Vec<LocalId>,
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
                if target < self.blocks.len() && dom[id].contains(&target) && target != id {
                    out.push((id, target));
                }
            }
        }
        out
    }

    /// Block-boundary liveness for MIR locals over all blocks (D210).
    /// Match-edge bindings and range/list loop variables are treated as
    /// definitions at the start of their target/body blocks. `live_in` and
    /// `live_out` are indexed by `BlockId`; deterministic fixed point over
    /// block ids.
    pub fn liveness(&self) -> Liveness {
        let n = self.blocks.len();
        let mut incoming_defs: Vec<BTreeSet<LocalId>> = vec![BTreeSet::new(); n];
        for block in &self.blocks {
            match &block.terminator {
                Terminator::Match { arms, .. } => {
                    for arm in arms {
                        if let Some(target) = incoming_defs.get_mut(arm.target) {
                            target.extend(arm.bindings.iter().copied());
                        }
                    }
                }
                Terminator::ForRange { var, body, .. } | Terminator::ForList { var, body, .. } => {
                    if let Some(target) = incoming_defs.get_mut(*body) {
                        target.insert(*var);
                    }
                }
                _ => {}
            }
        }
        let effects: Vec<LivenessEffects> = self
            .blocks
            .iter()
            .enumerate()
            .map(|(id, block)| {
                let mut effects = LivenessEffects::default();
                for local in &incoming_defs[id] {
                    effects.define(*local);
                }
                for stmt in &block.stmts {
                    statement_liveness(stmt, &mut effects);
                }
                terminator_liveness(&block.terminator, &mut effects);
                effects
            })
            .collect();
        let mut live_in: Vec<BTreeSet<LocalId>> = vec![BTreeSet::new(); n];
        let mut live_out: Vec<BTreeSet<LocalId>> = vec![BTreeSet::new(); n];
        let mut changed = true;
        while changed {
            changed = false;
            for id in (0..n).rev() {
                let mut out = BTreeSet::new();
                for target in self.blocks[id].terminator.successors() {
                    if target < n {
                        out.extend(live_in[target].iter().copied());
                    }
                }
                let mut input = effects[id].uses.clone();
                for local in &out {
                    if !effects[id].defs.contains(local) {
                        input.insert(*local);
                    }
                }
                if out != live_out[id] || input != live_in[id] {
                    live_out[id] = out;
                    live_in[id] = input;
                    changed = true;
                }
            }
        }
        Liveness { live_in, live_out }
    }

    /// Block-boundary move/drop-state dataflow analysis over MIR locals
    /// (D214). Parameters start `Full`, other locals `Empty`; explicit
    /// `MoveLocal`/owned call/list/tuple/struct/enum arguments/destructure
    /// moves clear sources, assignments/destructure targets/match-arm bindings
    /// fill destinations, `Drop` clears a local, and branch/loop joins produce
    /// `Maybe` when incoming states differ. Analysis-only; deterministic
    /// worklist fixed point over reachable blocks.
    pub fn move_states(&self) -> MoveStates {
        let n = self.blocks.len();
        let mut state_in: Vec<Option<Vec<LocalAvailability>>> = vec![None; n];
        let mut state_out: Vec<Option<Vec<LocalAvailability>>> = vec![None; n];
        if n == 0 || self.entry >= n {
            return MoveStates {
                state_in: vec![None; n],
                state_out: vec![None; n],
            };
        }
        let mut entry_state = vec![LocalAvailability::Empty; self.local_count];
        for &param in &self.params {
            if let Some(slot) = entry_state.get_mut(param as usize) {
                *slot = LocalAvailability::Full;
            }
        }
        state_in[self.entry] = Some(entry_state);
        let mut queue = VecDeque::from([self.entry]);
        let mut queued = vec![false; n];
        queued[self.entry] = true;
        while let Some(id) = queue.pop_front() {
            queued[id] = false;
            let Some(input) = state_in[id].clone() else {
                continue;
            };
            let mut out = input.clone();
            for stmt in &self.blocks[id].stmts {
                transfer_move_stmt(stmt, &mut out);
            }
            let changed_out = state_out[id].as_deref() != Some(out.as_slice());
            state_out[id] = Some(out.clone());
            if !changed_out {
                continue;
            }
            let terminator = &self.blocks[id].terminator;
            let mut edges: Vec<(BlockId, Vec<LocalAvailability>)> = Vec::new();
            match terminator {
                Terminator::Match { arms, .. } => {
                    for arm in arms {
                        let mut arm_state = out.clone();
                        for &binding in &arm.bindings {
                            if let Some(slot) = arm_state.get_mut(binding as usize) {
                                *slot = LocalAvailability::Full;
                            }
                        }
                        edges.push((arm.target, arm_state));
                    }
                }
                Terminator::ForRange {
                    var, body, exit, ..
                }
                | Terminator::ForList {
                    var, body, exit, ..
                } => {
                    let mut body_state = out.clone();
                    if let Some(slot) = body_state.get_mut(*var as usize) {
                        *slot = LocalAvailability::Full;
                    }
                    edges.push((*body, body_state));
                    edges.push((*exit, out.clone()));
                }
                _ => {
                    for target in terminator.successors() {
                        edges.push((target, out.clone()));
                    }
                }
            }
            for (target, incoming) in edges {
                if target >= n {
                    continue;
                }
                let merged = match &state_in[target] {
                    None => Some(incoming),
                    Some(old) => {
                        let mut next = old.clone();
                        let mut any = false;
                        for (slot, value) in next.iter_mut().zip(incoming.iter()) {
                            let joined = match (*slot, *value) {
                                (LocalAvailability::Empty, LocalAvailability::Empty) => {
                                    LocalAvailability::Empty
                                }
                                (LocalAvailability::Full, LocalAvailability::Full) => {
                                    LocalAvailability::Full
                                }
                                (LocalAvailability::Maybe, LocalAvailability::Empty)
                                | (LocalAvailability::Empty, LocalAvailability::Maybe)
                                | (LocalAvailability::Maybe, LocalAvailability::Full)
                                | (LocalAvailability::Full, LocalAvailability::Maybe) => {
                                    LocalAvailability::Maybe
                                }
                                _ => LocalAvailability::Maybe,
                            };
                            if joined != *slot {
                                *slot = joined;
                                any = true;
                            }
                        }
                        if any { Some(next) } else { None }
                    }
                };
                if let Some(merged) = merged {
                    state_in[target] = Some(merged);
                    if !queued[target] {
                        queued[target] = true;
                        queue.push_back(target);
                    }
                }
            }
        }
        let convert = |states: Vec<Option<Vec<LocalAvailability>>>| {
            states
                .into_iter()
                .map(|state| {
                    state.map(|values| {
                        values
                            .into_iter()
                            .enumerate()
                            .map(|(id, value)| (id as LocalId, value))
                            .collect::<BTreeMap<_, _>>()
                    })
                })
                .collect()
        };
        MoveStates {
            state_in: convert(state_in),
            state_out: convert(state_out),
        }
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
        local_count: function.locals.len(),
        params: function.params.clone(),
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
                        bindings: arm.bindings.clone(),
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

#[derive(Default)]
struct LivenessEffects {
    uses: BTreeSet<LocalId>,
    defs: BTreeSet<LocalId>,
}

impl LivenessEffects {
    fn read(&mut self, local: LocalId) {
        if !self.defs.contains(&local) {
            self.uses.insert(local);
        }
    }

    fn define(&mut self, local: LocalId) {
        self.defs.insert(local);
    }

    fn read_place(&mut self, place: &Place) {
        match place {
            Place::Local(local) => self.read(*local),
            Place::Field { base, .. } => self.read_place(base),
            Place::Index { base, index, .. } | Place::Lane { base, index, .. } => {
                self.read_place(base);
                self.read_operand(index);
            }
        }
    }

    fn define_place(&mut self, place: &Place) {
        match place {
            Place::Local(local) => self.define(*local),
            Place::Field { base, .. } => self.define_place(base),
            Place::Index { base, .. } | Place::Lane { base, .. } => self.define_place(base),
        }
    }

    fn read_operand(&mut self, operand: &Operand) {
        if let Operand::Local(local) = operand {
            self.read(*local);
        }
    }

    fn read_init(&mut self, init: &Init) {
        match init {
            Init::Copy(operand) => self.read_operand(operand),
            Init::Owned(OwnedVal::Local(local)) => self.read(*local),
            Init::Owned(OwnedVal::StrLit(_)) => {}
        }
    }

    fn read_rvalue(&mut self, value: &RValue) {
        match value {
            RValue::Copy(operand) | RValue::Unary { operand, .. } => self.read_operand(operand),
            RValue::StrLit(_) => {}
            RValue::MoveLocal(local) => self.read(*local),
            RValue::Clone { place, .. } => self.read_place(place),
            RValue::Binary { lhs, rhs, .. } => {
                self.read_operand(lhs);
                self.read_operand(rhs);
            }
            RValue::Call { args, .. } => {
                let mut mutable_refs = Vec::new();
                for arg in args {
                    match arg {
                        CallArg::Value(operand) => self.read_operand(operand),
                        CallArg::Owned(OwnedVal::Local(local)) => self.read(*local),
                        CallArg::Owned(OwnedVal::StrLit(_)) => {}
                        CallArg::Ref { local, mutable } => {
                            self.read(*local);
                            if *mutable {
                                mutable_refs.push(*local);
                            }
                        }
                        CallArg::PlaceRef { place, mutable } => {
                            self.read_place(place);
                            if *mutable {
                                let mut root = None;
                                place_root_local(place, &mut root);
                                if let Some(root) = root {
                                    mutable_refs.push(root);
                                }
                            }
                        }
                    }
                }
                for local in mutable_refs {
                    self.define(local);
                }
            }
            RValue::Print { arg } | RValue::Len { operand: arg } => self.read_operand(arg),
            RValue::ParallelMap { count, context, .. } => {
                self.read_operand(count);
                if let Some(context) = context {
                    self.read_operand(context);
                }
            }
            RValue::ListLit { elems, .. }
            | RValue::TupleLit { elems, .. }
            | RValue::StructLit { fields: elems, .. }
            | RValue::EnumLit { fields: elems, .. } => {
                for elem in elems {
                    self.read_init(elem);
                }
            }
            RValue::Field { base, .. } => self.read_place(base),
            RValue::Index { base, index, .. } => {
                self.read_place(base);
                self.read_operand(index);
            }
            RValue::VectorLit { elems, .. } => {
                for elem in elems {
                    self.read_operand(elem);
                }
            }
            RValue::VectorSplat { value, .. } => self.read_operand(value),
            RValue::LaneExtract { vector, index, .. } => {
                self.read_operand(vector);
                self.read_operand(index);
            }
            RValue::LaneInsert {
                vector,
                index,
                value,
                ..
            } => {
                self.read_operand(vector);
                self.read_operand(index);
                self.read_operand(value);
            }
            RValue::VectorSelect {
                mask,
                if_true,
                if_false,
                ..
            } => {
                self.read_operand(mask);
                self.read_operand(if_true);
                self.read_operand(if_false);
            }
            RValue::VectorAny { mask, .. }
            | RValue::VectorAll { mask, .. }
            | RValue::VectorReduceAdd { vector: mask, .. }
            | RValue::VectorReduceMin { vector: mask, .. }
            | RValue::VectorReduceMax { vector: mask, .. }
            | RValue::VectorReverse { vector: mask, .. } => self.read_operand(mask),
            RValue::VectorMin { lhs, rhs, .. } | RValue::VectorMax { lhs, rhs, .. } => {
                self.read_operand(lhs);
                self.read_operand(rhs);
            }
        }
    }
}

fn transfer_move_rvalue(value: &RValue, state: &mut [LocalAvailability]) {
    let clear = |state: &mut [LocalAvailability], local: LocalId| {
        if let Some(slot) = state.get_mut(local as usize) {
            *slot = LocalAvailability::Empty;
        }
    };
    match value {
        RValue::MoveLocal(local) => clear(state, *local),
        RValue::Call { args, .. } => {
            for arg in args {
                if let CallArg::Owned(OwnedVal::Local(local)) = arg {
                    clear(state, *local);
                }
            }
        }
        RValue::ListLit { elems, .. }
        | RValue::TupleLit { elems, .. }
        | RValue::StructLit { fields: elems, .. }
        | RValue::EnumLit { fields: elems, .. } => {
            for init in elems {
                if let Init::Owned(OwnedVal::Local(local)) = init {
                    clear(state, *local);
                }
            }
        }
        RValue::Copy(_)
        | RValue::StrLit(_)
        | RValue::Clone { .. }
        | RValue::Unary { .. }
        | RValue::Binary { .. }
        | RValue::Print { .. }
        | RValue::Len { .. }
        | RValue::ParallelMap { .. }
        | RValue::Field { .. }
        | RValue::Index { .. }
        | RValue::VectorLit { .. }
        | RValue::VectorSplat { .. }
        | RValue::LaneExtract { .. }
        | RValue::LaneInsert { .. }
        | RValue::VectorSelect { .. }
        | RValue::VectorAny { .. }
        | RValue::VectorAll { .. }
        | RValue::VectorReduceAdd { .. }
        | RValue::VectorReduceMin { .. }
        | RValue::VectorReduceMax { .. }
        | RValue::VectorMin { .. }
        | RValue::VectorMax { .. }
        | RValue::VectorReverse { .. } => {}
    }
}

fn transfer_move_stmt(stmt: &Stmt, state: &mut [LocalAvailability]) {
    let fill = |state: &mut [LocalAvailability], local: LocalId| {
        if let Some(slot) = state.get_mut(local as usize) {
            *slot = LocalAvailability::Full;
        }
    };
    match stmt {
        Stmt::Assign { local, value } => {
            transfer_move_rvalue(value, state);
            fill(state, *local);
        }
        Stmt::AssignPlace { value, .. } => transfer_move_rvalue(value, state),
        Stmt::CompoundAssign { value, .. } => transfer_move_rvalue(value, state),
        Stmt::Swap { .. } => {}
        Stmt::Destructure { value, targets, .. } => {
            transfer_move_rvalue(value, state);
            for target in targets {
                if let Some(local) = target.local {
                    fill(state, local);
                }
            }
        }
        Stmt::Expr(value) => transfer_move_rvalue(value, state),
        Stmt::Drop(local) => {
            if let Some(slot) = state.get_mut(*local as usize) {
                *slot = LocalAvailability::Empty;
            }
        }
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
}

fn place_root_local(place: &Place, out: &mut Option<LocalId>) {
    match place {
        Place::Local(local) => *out = Some(*local),
        Place::Field { base, .. } | Place::Index { base, .. } | Place::Lane { base, .. } => {
            place_root_local(base, out)
        }
    }
}

fn statement_liveness(stmt: &Stmt, effects: &mut LivenessEffects) {
    match stmt {
        Stmt::Assign { local, value } => {
            effects.read_rvalue(value);
            effects.define(*local);
        }
        Stmt::AssignPlace { place, value, .. } => {
            effects.read_rvalue(value);
            effects.read_place(place);
            effects.define_place(place);
        }
        Stmt::CompoundAssign { place, value, .. } => {
            effects.read_rvalue(value);
            effects.read_place(place);
            effects.define_place(place);
        }
        Stmt::Swap { left, right, .. } => {
            effects.read_place(left);
            effects.read_place(right);
            effects.define_place(left);
            effects.define_place(right);
        }
        Stmt::Destructure { value, targets, .. } => {
            effects.read_rvalue(value);
            for target in targets {
                if let Some(local) = target.local {
                    effects.define(local);
                }
            }
        }
        Stmt::Expr(value) => effects.read_rvalue(value),
        Stmt::Drop(local) => effects.read(*local),
        Stmt::Return { value, .. } => {
            if let Some(value) = value {
                effects.read_operand(value);
            }
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            effects.read_operand(cond);
            for stmt in then_body {
                statement_liveness(stmt, effects);
            }
            for stmt in else_body {
                statement_liveness(stmt, effects);
            }
        }
        Stmt::Loop { body } => {
            for stmt in body {
                statement_liveness(stmt, effects);
            }
        }
        Stmt::ForRange {
            var,
            start,
            end,
            body,
            ..
        } => {
            effects.read_operand(start);
            effects.read_operand(end);
            effects.define(*var);
            for stmt in body {
                statement_liveness(stmt, effects);
            }
        }
        Stmt::ForList {
            var, list, body, ..
        } => {
            effects.read(*list);
            effects.define(*var);
            for stmt in body {
                statement_liveness(stmt, effects);
            }
        }
        Stmt::Match {
            scrutinee, arms, ..
        } => {
            effects.read(*scrutinee);
            for arm in arms {
                for stmt in &arm.body {
                    statement_liveness(stmt, effects);
                }
            }
        }
        Stmt::Break(_) | Stmt::Continue(_) => {}
        Stmt::Check(check) => effects.read_operand(&check.cond),
    }
}

fn terminator_liveness(terminator: &Terminator, effects: &mut LivenessEffects) {
    match terminator {
        Terminator::Goto(_) | Terminator::Trap { .. } => {}
        Terminator::Branch { cond, .. } => effects.read_operand(cond),
        Terminator::Match { scrutinee, .. } => effects.read(*scrutinee),
        Terminator::Fallible { .. } => {}
        Terminator::Check { check, .. } => effects.read_operand(&check.cond),
        Terminator::ForRange {
            var, start, end, ..
        } => {
            effects.read_operand(start);
            effects.read_operand(end);
            effects.define(*var);
        }
        Terminator::ForList { var, list, .. } => {
            effects.read(*list);
            effects.define(*var);
        }
        Terminator::Return { value, .. } => {
            if let Some(value) = value {
                effects.read_operand(value);
            }
        }
        Terminator::Break { .. } | Terminator::Continue { .. } => {}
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
            assert!(loop_dom[*tail].contains(head));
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
    fn cfg_locals_for(
        source: &str,
        name: &str,
    ) -> (Cfg, std::collections::BTreeMap<String, LocalId>) {
        let mir = crate::compile_to_mir(source, "cfg_test.octo").expect("source compiles");
        let function = mir
            .functions
            .iter()
            .find(|function| function.name == name)
            .expect("function exists");
        let locals = function
            .locals
            .iter()
            .enumerate()
            .map(|(id, local)| (local.name.clone(), id as LocalId))
            .collect();
        (build_function_cfg(function), locals)
    }

    #[test]
    fn computes_block_liveness_with_match_bindings_and_loops() {
        let source = r#"enum E:
    A(Int)
    B

def flow(x: Int, y: Int) -> Int:
    total = x
    if y > 0:
        total = total + y
    else:
        dead = y + 1
    i = 0
    while i < total:
        i = i + 1
    z = 7
    return total + i

def pick(e: E) -> Int:
    match e:
        case E.A(v):
            return v + 1
        case E.B:
            return 0

def main():
    print(flow(1, 2))
    print(pick(E.A(3)))
"#;
        let (flow_cfg, flow_locals) = cfg_locals_for(source, "flow");
        flow_cfg.validate().expect("flow CFG validates");
        let flow_live = flow_cfg.liveness();
        assert_eq!(flow_live.live_in.len(), flow_cfg.blocks.len());
        assert_eq!(flow_live.live_out.len(), flow_cfg.blocks.len());
        assert!(flow_live.live_in[flow_cfg.entry].contains(&flow_locals["x"]));
        assert!(flow_live.live_in[flow_cfg.entry].contains(&flow_locals["y"]));
        for local in ["dead", "z"] {
            let id = flow_locals[local];
            assert!(
                flow_live.live_in.iter().all(|set| !set.contains(&id))
                    && flow_live.live_out.iter().all(|set| !set.contains(&id)),
                "{local} is only assigned and must never be live"
            );
        }
        let backs = flow_cfg.back_edges();
        assert!(!backs.is_empty(), "flow CFG has a loop back edge");
        let header = backs[0].1;
        assert!(flow_live.live_in[header].contains(&flow_locals["total"]));
        assert!(flow_live.live_in[header].contains(&flow_locals["i"]));
        for (id, block) in flow_cfg.blocks.iter().enumerate() {
            if matches!(block.terminator, Terminator::Return { .. }) {
                assert!(flow_live.live_out[id].is_empty());
            }
        }

        let (pick_cfg, pick_locals) = cfg_locals_for(source, "pick");
        pick_cfg.validate().expect("pick CFG validates");
        let pick_live = pick_cfg.liveness();
        let e = pick_locals["e"];
        let v = pick_locals["v"];
        assert!(pick_live.live_in[pick_cfg.entry].contains(&e));
        assert!(
            pick_live.live_in.iter().all(|set| !set.contains(&v))
                && pick_live.live_out.iter().all(|set| !set.contains(&v)),
            "match arm binding v is defined at arm entry, not live before it"
        );
    }

    #[test]
    fn computes_move_drop_states_across_branches_matches_and_loops() {
        let source = r#"def branchy(x: Int, flag: Bool) -> Int:
    y = 0
    if flag:
        y = x + 1
    s = "a" + "b"
    t = s
    return x + y

def branch_move(flag: Bool) -> Int:
    s = "a" + "b"
    if flag:
        t = s
    return 1

def matched(o: Option[Str]) -> Int:
    match o:
        case Some(s):
            print(s)
            return 1
        case None:
            return 0

def looped(n: Int) -> Int:
    total = 0
    i = 0
    while i < n:
        total = total + i
        i = i + 1
    return total

def main():
    print(branchy(1, True))
    print(branch_move(True))
    print(matched(Some("ok" + "")))
    print(looped(3))
"#;
        let (branchy, branchy_locals) = cfg_locals_for(source, "branchy");
        branchy.validate().expect("branchy CFG validates");
        let states = branchy.move_states();
        let x = branchy_locals["x"];
        let flag = branchy_locals["flag"];
        let y = branchy_locals["y"];
        let s = branchy_locals["s"];
        let t = branchy_locals["t"];
        let entry = states.state_in[branchy.entry].as_ref().unwrap();
        assert_eq!(entry[&x], LocalAvailability::Full);
        assert_eq!(entry[&flag], LocalAvailability::Full);
        assert_eq!(entry[&y], LocalAvailability::Empty);
        assert!(
            states
                .state_in
                .iter()
                .flatten()
                .any(|state| state[&s] == LocalAvailability::Empty
                    && state[&t] == LocalAvailability::Full),
            "moving s into t clears s and fills t"
        );
        assert!(
            states
                .state_in
                .iter()
                .flatten()
                .any(|state| state[&s] == LocalAvailability::Empty
                    && state[&t] == LocalAvailability::Empty),
            "scope drops clear affine locals"
        );
        for (id, block) in branchy.blocks.iter().enumerate() {
            let reachable: BTreeSet<BlockId> = branchy.reachable().into_iter().collect();
            assert_eq!(
                states.state_in[id].is_some(),
                reachable.contains(&id),
                "block {id} reachable state presence"
            );
            let _ = block;
        }

        let (branch_move, branch_move_locals) = cfg_locals_for(source, "branch_move");
        let branch_move_states = branch_move.move_states();
        let moved_s = branch_move_locals["s"];
        assert!(
            branch_move_states
                .state_in
                .iter()
                .flatten()
                .any(|state| state[&moved_s] == LocalAvailability::Maybe),
            "conditional move joins to Maybe"
        );
        let (matched, matched_locals) = cfg_locals_for(source, "matched");
        let matched_states = matched.move_states();
        let o = matched_locals["o"];
        let match_block = matched
            .blocks
            .iter()
            .position(|block| matches!(block.terminator, Terminator::Match { .. }))
            .expect("matched has a Match terminator");
        let Terminator::Match { arms, .. } = &matched.blocks[match_block].terminator else {
            unreachable!();
        };
        assert_eq!(
            matched_states.state_out[match_block].as_ref().unwrap()[&o],
            LocalAvailability::Empty,
            "affine match scrutinee is moved into the match temporary"
        );
        let mut bound_any = false;
        for arm in arms {
            let arm_state = matched_states.state_in[arm.target].as_ref().unwrap();
            for &binding in &arm.bindings {
                assert_eq!(arm_state[&binding], LocalAvailability::Full);
                bound_any = true;
            }
        }
        assert!(bound_any, "Some arm binds a payload local at arm entry");

        let (looped, looped_locals) = cfg_locals_for(source, "looped");
        let looped_states = looped.move_states();
        let total = looped_locals["total"];
        let i = looped_locals["i"];
        let backs = looped.back_edges();
        assert!(!backs.is_empty());
        let header = backs[0].1;
        let header_state = looped_states.state_in[header].as_ref().unwrap();
        assert_eq!(header_state[&total], LocalAvailability::Full);
        assert_eq!(header_state[&i], LocalAvailability::Full);
        for id in 0..looped.blocks.len() {
            assert!(looped_states.state_in[id].is_some());
            assert!(looped_states.state_out[id].is_some());
        }
    }
}
