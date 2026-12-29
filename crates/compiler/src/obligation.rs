//! Deterministic bounded obligation engine (D377).
//!
//! Trait bounds, coherence/overlap queries, shareability predicates, and
//! closure capture requirements all reduce to solving a goal by normalizing it,
//! selecting a unique candidate, and recursively solving its subgoals. This
//! module owns the shared traversal: canonical goal memoization, explicit
//! cycle detection, depth/step budgets, deterministic candidate order, and
//! ambiguity reporting. Language-specific normalization/candidate lookup is
//! supplied through [`ObligationSystem`].

use std::collections::BTreeMap;

/// Resource budgets for one solve call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SolverLimits {
    pub max_steps: usize,
    pub max_depth: usize,
}

impl Default for SolverLimits {
    fn default() -> Self {
        SolverLimits {
            max_steps: 10_000,
            max_depth: 64,
        }
    }
}

/// Result of solving one obligation goal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolveStatus<Solution> {
    /// Exactly one candidate matched and every subgoal was satisfied.
    Satisfied(Solution),
    /// No candidate matched.
    Unsatisfied,
    /// More than one candidate matched; candidates stay in system order.
    Ambiguous(Vec<Solution>),
    /// A subgoal repeated on the active recursion path.
    Cycle,
    /// The recursion-depth budget was exceeded.
    DepthLimit,
    /// The total step budget was exceeded.
    StepLimit,
}

impl<Solution> SolveStatus<Solution> {
    pub fn is_satisfied(&self) -> bool {
        matches!(self, SolveStatus::Satisfied(_))
    }
}

/// Solve outcome plus deterministic budget/statistics evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SolveOutcome<Solution> {
    pub status: SolveStatus<Solution>,
    pub steps: usize,
    pub cache_hits: usize,
    pub max_depth: usize,
}

/// Language-specific obligation operations. `Goal` must have a canonical
/// total order for memoization; `Solution` is cloned when cached.
pub trait ObligationSystem {
    type Goal: Clone + Ord;
    type Solution: Clone;

    /// Normalize a goal into its canonical form before cache/cycle checks.
    fn normalize(&mut self, goal: &Self::Goal) -> Self::Goal;

    /// Candidate solutions for a normalized goal, in deterministic order.
    fn candidates(&mut self, goal: &Self::Goal) -> Vec<Self::Solution>;

    /// Subgoals that must all hold for a selected candidate to apply.
    fn subgoals(&mut self, goal: &Self::Goal, solution: &Self::Solution) -> Vec<Self::Goal>;
}

/// Solve `goal` against `system` with the given limits.
pub fn solve<S: ObligationSystem>(
    system: &mut S,
    goal: S::Goal,
    limits: SolverLimits,
) -> SolveOutcome<S::Solution> {
    let mut solver = Solver {
        system,
        limits,
        cache: BTreeMap::new(),
        steps: 0,
        cache_hits: 0,
        max_depth: 0,
    };
    let mut stack = Vec::new();
    let status = solver.solve_goal(&goal, 0, &mut stack);
    SolveOutcome {
        status,
        steps: solver.steps,
        cache_hits: solver.cache_hits,
        max_depth: solver.max_depth,
    }
}

struct Solver<'a, S: ObligationSystem> {
    system: &'a mut S,
    limits: SolverLimits,
    cache: BTreeMap<S::Goal, SolveStatus<S::Solution>>,
    steps: usize,
    cache_hits: usize,
    max_depth: usize,
}

impl<S: ObligationSystem> Solver<'_, S> {
    fn solve_goal(
        &mut self,
        goal: &S::Goal,
        depth: usize,
        stack: &mut Vec<S::Goal>,
    ) -> SolveStatus<S::Solution> {
        if depth > self.limits.max_depth {
            return SolveStatus::DepthLimit;
        }
        self.max_depth = self.max_depth.max(depth);
        let normalized = self.system.normalize(goal);
        if stack.contains(&normalized) {
            return SolveStatus::Cycle;
        }
        if let Some(cached) = self.cache.get(&normalized) {
            self.cache_hits += 1;
            return cached.clone();
        }
        if self.steps >= self.limits.max_steps {
            return SolveStatus::StepLimit;
        }
        self.steps += 1;
        let candidates = self.system.candidates(&normalized);
        let status = match candidates.len() {
            0 => SolveStatus::Unsatisfied,
            1 => {
                let solution = candidates
                    .into_iter()
                    .next()
                    .expect("one candidate was just matched");
                let subgoals = self.system.subgoals(&normalized, &solution);
                stack.push(normalized.clone());
                let mut result = SolveStatus::Satisfied(solution);
                for subgoal in subgoals {
                    match self.solve_goal(&subgoal, depth + 1, stack) {
                        SolveStatus::Satisfied(_) => {}
                        other => {
                            result = other;
                            break;
                        }
                    }
                }
                stack.pop();
                result
            }
            _ => SolveStatus::Ambiguous(candidates),
        };
        if !matches!(
            status,
            SolveStatus::Cycle | SolveStatus::DepthLimit | SolveStatus::StepLimit
        ) {
            self.cache.insert(normalized, status.clone());
        }
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    type Rules = BTreeMap<String, Vec<(String, Vec<String>)>>;

    struct SimpleSystem {
        rules: Rules,
    }

    impl ObligationSystem for SimpleSystem {
        type Goal = String;
        type Solution = String;

        fn normalize(&mut self, goal: &Self::Goal) -> Self::Goal {
            goal.trim().to_string()
        }

        fn candidates(&mut self, goal: &Self::Goal) -> Vec<Self::Solution> {
            self.rules
                .get(goal)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|(solution, _)| solution)
                .collect()
        }

        fn subgoals(&mut self, goal: &Self::Goal, solution: &Self::Solution) -> Vec<Self::Goal> {
            self.rules
                .get(goal)
                .and_then(|entries| {
                    entries
                        .iter()
                        .find(|(name, _)| name == solution)
                        .map(|(_, subgoals)| subgoals.clone())
                })
                .unwrap_or_default()
        }
    }

    fn rules(
        entries: impl IntoIterator<Item = (&'static str, Vec<(&'static str, Vec<&'static str>)>)>,
    ) -> Rules {
        entries
            .into_iter()
            .map(|(goal, solutions)| {
                (
                    goal.to_string(),
                    solutions
                        .into_iter()
                        .map(|(solution, subgoals)| {
                            (
                                solution.to_string(),
                                subgoals.into_iter().map(str::to_string).collect(),
                            )
                        })
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn solves_candidate_chains_and_reports_unsatisfied() {
        let mut system = SimpleSystem {
            rules: rules([
                ("A", vec![("impl A", vec!["B"])]),
                ("B", vec![("impl B", vec![])]),
            ]),
        };
        let outcome = solve(&mut system, " A ".to_string(), SolverLimits::default());
        assert_eq!(outcome.status, SolveStatus::Satisfied("impl A".to_string()));
        assert_eq!(outcome.steps, 2);
        assert_eq!(outcome.max_depth, 1);
        let missing = solve(&mut system, "C".to_string(), SolverLimits::default());
        assert_eq!(missing.status, SolveStatus::Unsatisfied);
    }

    #[test]
    fn reports_ambiguity_in_system_order() {
        let mut system = SimpleSystem {
            rules: rules([("A", vec![("first", vec![]), ("second", vec![])])]),
        };
        let outcome = solve(&mut system, "A".to_string(), SolverLimits::default());
        assert_eq!(
            outcome.status,
            SolveStatus::Ambiguous(vec!["first".to_string(), "second".to_string()])
        );
    }

    #[test]
    fn detects_cycles_and_enforces_budgets() {
        let mut cyclic = SimpleSystem {
            rules: rules([
                ("A", vec![("impl A", vec!["B"])]),
                ("B", vec![("impl B", vec!["A"])]),
            ]),
        };
        let outcome = solve(&mut cyclic, "A".to_string(), SolverLimits::default());
        assert_eq!(outcome.status, SolveStatus::Cycle);

        let mut chain = SimpleSystem {
            rules: rules([
                ("A", vec![("impl A", vec!["B"])]),
                ("B", vec![("impl B", vec!["C"])]),
                ("C", vec![("impl C", vec![])]),
            ]),
        };
        let depth_limited = solve(
            &mut chain,
            "A".to_string(),
            SolverLimits {
                max_steps: 100,
                max_depth: 1,
            },
        );
        assert_eq!(depth_limited.status, SolveStatus::DepthLimit);
        let step_limited = solve(
            &mut chain,
            "A".to_string(),
            SolverLimits {
                max_steps: 1,
                max_depth: 64,
            },
        );
        assert_eq!(step_limited.status, SolveStatus::StepLimit);
    }

    #[test]
    fn memoizes_shared_subgoals_and_reports_cache_hits() {
        let mut system = SimpleSystem {
            rules: rules([
                ("A", vec![("impl A", vec!["B", "C"])]),
                ("B", vec![("impl B", vec!["D"])]),
                ("C", vec![("impl C", vec!["D"])]),
                ("D", vec![("impl D", vec![])]),
            ]),
        };
        let outcome = solve(&mut system, "A".to_string(), SolverLimits::default());
        assert_eq!(outcome.status, SolveStatus::Satisfied("impl A".to_string()));
        assert_eq!(outcome.steps, 4);
        assert_eq!(outcome.cache_hits, 1);
        assert_eq!(outcome.max_depth, 2);
    }
}
