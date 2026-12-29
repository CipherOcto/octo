//! Deterministic fixed-point dataflow framework shared by analysis passes (D377).
//!
//! The solver is graph-shape agnostic: callers pass successors, optional
//! boundary seeds, a node transfer function, and an edge transfer function.
//! Forward analyses propagate node outputs along each CFG edge; backward
//! analyses propagate node inputs back to predecessors. Duplicate edges are
//! preserved with their successor edge index so per-edge effects stay distinct,
//! and unreachable nodes remain `None` unless the caller explicitly seeds all
//! nodes with a bottom value.

use std::collections::{BTreeSet, VecDeque};

/// Flow direction of a dataflow analysis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

/// A finite-height join semilattice state.
pub trait Lattice: Clone + PartialEq {
    /// Join `other` into `self`; return `true` when `self` changed.
    fn join_from(&mut self, other: &Self) -> bool;
}

/// Block-boundary dataflow solution. `in_states`/`out_states` are indexed by
/// node id; absent entries mean the node was not reached by the analysis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution<S> {
    pub in_states: Vec<Option<S>>,
    pub out_states: Vec<Option<S>>,
}

fn predecessors(successors: &[Vec<usize>]) -> Vec<Vec<(usize, usize)>> {
    let mut preds: Vec<Vec<(usize, usize)>> = vec![Vec::new(); successors.len()];
    for (from, targets) in successors.iter().enumerate() {
        for (edge, &to) in targets.iter().enumerate() {
            if to < successors.len() {
                preds[to].push((from, edge));
            }
        }
    }
    preds
}

fn enqueue(queue: &mut VecDeque<usize>, queued: &mut [bool], node: usize) {
    if !queued[node] {
        queued[node] = true;
        queue.push_back(node);
    }
}

/// Solve a deterministic fixed-point dataflow problem.
///
/// * `successors[node]` lists successor node ids; out-of-range targets are
///   ignored. Duplicate targets are allowed and keep their edge index.
/// * `seeds` supplies boundary states: `in_states` for forward analyses and
///   `out_states` for backward analyses. Seeds join with earlier seeds.
/// * `seed_all` seeds every node's boundary state with one bottom value. It is
///   used by whole-graph analyses such as liveness; leaving it `None` keeps
///   only nodes reachable from `seeds` populated.
/// * `transfer(node, boundary_state)` computes the opposite boundary state.
/// * `edge_transfer(from, to, edge_index, state)` transforms a state crossing
///   the CFG edge `from -> to`, where `edge_index` is the position in
///   `successors[from]`. For backward analyses the state flows from `to` to
///   `from` but the edge is still named `(from, to)`.
pub fn solve<S: Lattice>(
    successors: &[Vec<usize>],
    direction: Direction,
    seeds: &[(usize, S)],
    seed_all: Option<&S>,
    mut transfer: impl FnMut(usize, &S) -> S,
    mut edge_transfer: impl FnMut(usize, usize, usize, &mut S),
) -> Solution<S> {
    let n = successors.len();
    let mut in_states: Vec<Option<S>> = vec![None; n];
    let mut out_states: Vec<Option<S>> = vec![None; n];
    if n == 0 {
        return Solution {
            in_states,
            out_states,
        };
    }
    let mut queue = VecDeque::new();
    let mut queued = vec![false; n];
    let boundary = match direction {
        Direction::Forward => &mut in_states,
        Direction::Backward => &mut out_states,
    };
    if let Some(initial) = seed_all {
        for (node, slot) in boundary.iter_mut().enumerate() {
            *slot = Some(initial.clone());
            queued[node] = true;
            queue.push_back(node);
        }
    }
    for (node, value) in seeds {
        if *node >= n {
            continue;
        }
        let changed = match &mut boundary[*node] {
            None => {
                boundary[*node] = Some(value.clone());
                true
            }
            Some(existing) => existing.join_from(value),
        };
        if changed {
            enqueue(&mut queue, &mut queued, *node);
        }
    }
    match direction {
        Direction::Forward => {
            while let Some(node) = queue.pop_front() {
                queued[node] = false;
                let Some(input) = in_states[node].clone() else {
                    continue;
                };
                let out = transfer(node, &input);
                let changed = out_states[node].as_ref() != Some(&out);
                out_states[node] = Some(out.clone());
                if !changed {
                    continue;
                }
                for (edge, &target) in successors[node].iter().enumerate() {
                    if target >= n {
                        continue;
                    }
                    let mut incoming = out.clone();
                    edge_transfer(node, target, edge, &mut incoming);
                    let changed = match &mut in_states[target] {
                        None => {
                            in_states[target] = Some(incoming);
                            true
                        }
                        Some(existing) => existing.join_from(&incoming),
                    };
                    if changed {
                        enqueue(&mut queue, &mut queued, target);
                    }
                }
            }
        }
        Direction::Backward => {
            let preds = predecessors(successors);
            while let Some(node) = queue.pop_front() {
                queued[node] = false;
                let Some(output) = out_states[node].clone() else {
                    continue;
                };
                let input = transfer(node, &output);
                let changed = in_states[node].as_ref() != Some(&input);
                in_states[node] = Some(input.clone());
                if !changed {
                    continue;
                }
                for &(pred, edge) in &preds[node] {
                    let mut propagated = input.clone();
                    edge_transfer(pred, node, edge, &mut propagated);
                    let changed = match &mut out_states[pred] {
                        None => {
                            out_states[pred] = Some(propagated);
                            true
                        }
                        Some(existing) => existing.join_from(&propagated),
                    };
                    if changed {
                        enqueue(&mut queue, &mut queued, pred);
                    }
                }
            }
        }
    }
    Solution {
        in_states,
        out_states,
    }
}

impl<T: Ord + Clone> Lattice for BTreeSet<T> {
    fn join_from(&mut self, other: &Self) -> bool {
        let before = self.len();
        self.extend(other.iter().cloned());
        self.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(values: impl IntoIterator<Item = usize>) -> BTreeSet<usize> {
        values.into_iter().collect()
    }

    #[test]
    fn solves_forward_analysis_with_edge_effects() {
        // 0 -> {1, 2}, 1 -> 3, 2 -> 3, 3 -> 1 (loop).
        let successors = vec![vec![1, 2], vec![3], vec![3], vec![1]];
        let solution = solve(
            &successors,
            Direction::Forward,
            &[(0, set([0]))],
            None,
            |node, state| {
                let mut out = state.clone();
                out.insert(node);
                out
            },
            |from, to, _edge, state| {
                if from == 0 && to == 2 {
                    state.insert(99);
                }
            },
        );
        assert_eq!(solution.in_states[0], Some(set([0])));
        assert_eq!(solution.out_states[3], Some(set([0, 1, 2, 3, 99])));
        assert_eq!(solution.in_states[1], Some(set([0, 1, 2, 3, 99])));
    }

    #[test]
    fn keeps_duplicate_edge_indices_distinct() {
        let successors = vec![vec![1, 1], vec![]];
        let solution = solve(
            &successors,
            Direction::Forward,
            &[(0, set([0]))],
            None,
            |node, state| {
                let mut out = state.clone();
                out.insert(node);
                out
            },
            |_from, _to, edge, state| {
                state.insert(10 + edge);
            },
        );
        assert_eq!(solution.in_states[1], Some(set([0, 10, 11])));
    }

    #[test]
    fn solves_backward_analysis_with_loops_and_seed_all() {
        // 0 -> {1, 2}, 1 -> 3, 2 -> 3, 3 -> 1, plus unreachable 4 -> 5.
        let successors = vec![vec![1, 2], vec![3], vec![3], vec![1], vec![5], vec![]];
        let empty = set([]);
        let solution = solve(
            &successors,
            Direction::Backward,
            &[],
            Some(&empty),
            |node, state| {
                let mut input = state.clone();
                if node == 2 {
                    input.remove(&1);
                } else {
                    input.insert(node);
                }
                input
            },
            |_from, _to, _edge, _state| {},
        );
        let live_in: Vec<BTreeSet<usize>> = solution
            .in_states
            .into_iter()
            .map(Option::unwrap_or_default)
            .collect();
        // Loop keeps 1 and 3 live at the header/body and 2 does not flow
        // through block 2's removal of 1.
        assert!(live_in[1].contains(&3));
        assert!(live_in[3].contains(&1));
        assert!(!live_in[2].contains(&1));
        // Every block was seeded, including unreachable ones.
        assert!(solution.out_states.iter().all(Option::is_some));
    }

    #[test]
    fn leaves_unreachable_nodes_unseeded_without_seed_all() {
        let successors = vec![vec![1], vec![], vec![1]];
        let solution = solve(
            &successors,
            Direction::Forward,
            &[(0, set([0]))],
            None,
            |_node, state| state.clone(),
            |_from, _to, _edge, _state| {},
        );
        assert_eq!(solution.in_states[0], Some(set([0])));
        assert_eq!(solution.in_states[1], Some(set([0])));
        assert_eq!(solution.in_states[2], None);
        assert_eq!(solution.out_states[2], None);
    }
}
