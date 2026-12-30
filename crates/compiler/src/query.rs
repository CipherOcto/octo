//! Driver-owned memoized analysis queries (D402, C7.1).
//!
//! Legality and plan analysis are keyed by a canonical query key containing
//! the analysis kind, target/profile (`target`, optimization level, CPU), and
//! a deterministic digest of the checked program's declarations and functions.
//! Repeated queries on the same profile return the cached result, and
//! different profiles never share entries. No query changes default IR,
//! codegen, or CLI behavior.

use std::collections::BTreeMap;

use crate::legality::{self, Finding};
use crate::mir;
use crate::plan::{self, Plan};
use crate::prove::Report;
use crate::schema::canonical_digest_hex;
use crate::target::TargetProfile;

/// Version prefix for canonical analysis query keys (D402).
pub const QUERY_KEY_FORMAT: &str = "octo-query-v1";

/// Memoized analysis queries for one checked program and target profile.
#[derive(Clone)]
pub struct AnalysisQueries<'a> {
    program: &'a mir::Program,
    profile: TargetProfile,
    input_digest: String,
    legality: Option<Vec<Finding>>,
    legality_evidence: BTreeMap<String, Vec<Finding>>,
    plans: Option<Vec<Plan>>,
    hits: usize,
    misses: usize,
}

impl<'a> AnalysisQueries<'a> {
    pub fn new(program: &'a mir::Program, profile: TargetProfile) -> Self {
        let material = format!(
            "{:?}\n{:?}\n{:?}",
            program.structs, program.enums, program.functions
        );
        let input_digest = canonical_digest_hex(material.as_bytes());
        Self {
            program,
            profile,
            input_digest,
            legality: None,
            legality_evidence: BTreeMap::new(),
            plans: None,
            hits: 0,
            misses: 0,
        }
    }

    pub fn profile(&self) -> TargetProfile {
        self.profile
    }

    pub fn input_digest(&self) -> &str {
        &self.input_digest
    }

    /// Canonical key for one analysis kind over this program and profile.
    /// Unknown kinds are encoded verbatim so consumers never silently alias
    /// different query names.
    pub fn query_key(&self, kind: &str) -> String {
        format!(
            "{QUERY_KEY_FORMAT}:{kind}:{}:{}/{}:{}",
            self.profile.target.as_str(),
            self.profile.opt.as_str(),
            self.profile.cpu.as_str(),
            self.input_digest
        )
    }

    /// Legality findings for the program, computed once and cached.
    pub fn legality(&mut self) -> &[Finding] {
        if self.legality.is_none() {
            self.misses += 1;
            self.legality = Some(legality::analyze(self.program));
        } else {
            self.hits += 1;
        }
        self.legality.as_deref().unwrap_or(&[])
    }

    /// Legality findings with proof-lite evidence, cached per proof report
    /// digest so a different report never reuses stale evidence.
    pub fn legality_with_proof(&mut self, report: &Report) -> &[Finding] {
        let key = format!(
            "{}:proof={}",
            self.query_key("legality-evidence"),
            canonical_digest_hex(report.render().as_bytes())
        );
        if !self.legality_evidence.contains_key(&key) {
            self.misses += 1;
            let findings = legality::analyze_with_proof(self.program, report);
            self.legality_evidence.insert(key.clone(), findings);
        } else {
            self.hits += 1;
        }
        self.legality_evidence
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Plan recipes for the configured profile, computed once and cached.
    pub fn plans(&mut self) -> &[Plan] {
        if self.plans.is_none() {
            self.misses += 1;
            self.plans = Some(plan::build_plans(self.program, self.profile));
        } else {
            self.hits += 1;
        }
        self.plans.as_deref().unwrap_or(&[])
    }

    /// `(hits, misses)` across all queries executed through this session.
    pub fn cache_stats(&self) -> (usize, usize) {
        (self.hits, self.misses)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::target::{CpuProfile, OptLevel, TargetKind};

    fn program() -> mir::Program {
        crate::compile_to_mir(
            "def accumulate(n: Int) -> Int:\n    total = 0\n    for i in 0..n:\n        total += i\n    return total\n\ndef main():\n    print(accumulate(3))\n",
            "query.octo",
        )
        .expect("source compiles")
    }

    #[test]
    fn query_keys_are_canonical_and_profile_scoped() {
        let program = program();
        let queries = AnalysisQueries::new(&program, TargetProfile::native());
        let legality_key = queries.query_key("legality");
        let plans_key = queries.query_key("plans");
        assert!(legality_key.starts_with("octo-query-v1:legality:native:0/generic:"));
        assert!(plans_key.starts_with("octo-query-v1:plans:native:0/generic:"));
        assert_ne!(legality_key, plans_key);
        assert_eq!(queries.input_digest().len(), 32);

        let same = AnalysisQueries::new(&program, TargetProfile::native());
        assert_eq!(same.query_key("legality"), legality_key);
        assert_eq!(same.input_digest(), queries.input_digest());

        let optimized =
            AnalysisQueries::new(&program, TargetProfile::native().with_opt(OptLevel::O2));
        assert_ne!(optimized.query_key("legality"), legality_key);
        assert_eq!(optimized.input_digest(), queries.input_digest());

        let wasm = AnalysisQueries::new(
            &program,
            TargetProfile {
                target: TargetKind::Wasm32,
                opt: OptLevel::O0,
                cpu: CpuProfile::WasmSimd128,
            },
        );
        assert!(
            wasm.query_key("plans")
                .starts_with("octo-query-v1:plans:wasm32-unknown-unknown:0/wasm-simd128:")
        );
    }

    #[test]
    fn queries_memoize_and_remain_deterministic() {
        let program = program();
        let mut queries = AnalysisQueries::new(&program, TargetProfile::native());
        assert_eq!(queries.cache_stats(), (0, 0));

        let first = queries.legality().to_vec();
        assert_eq!(queries.cache_stats(), (0, 1));
        let second = queries.legality().to_vec();
        assert_eq!(queries.cache_stats(), (1, 1));
        assert_eq!(first, second);

        let first_plans = queries.plans().to_vec();
        assert_eq!(queries.cache_stats(), (1, 2));
        let second_plans = queries.plans().to_vec();
        assert_eq!(queries.cache_stats(), (2, 2));
        assert_eq!(first_plans, second_plans);

        let mut fresh = AnalysisQueries::new(&program, TargetProfile::native());
        assert_eq!(fresh.legality().to_vec(), first);
        assert_eq!(fresh.plans().to_vec(), first_plans);

        let hir = crate::compile_to_hir(
            "def clamp(x: Int) -> Int:\n    requires x >= 0\n    ensures result >= 0\n    return x\n\ndef main():\n    print(clamp(1))\n",
            "query.octo",
        )
        .expect("source compiles");
        let proof = crate::prove::prove(&hir);
        let program = crate::lower::lower(&hir);
        let mut queries = AnalysisQueries::new(&program, TargetProfile::native());
        let first = queries.legality_with_proof(&proof).to_vec();
        assert_eq!(queries.cache_stats(), (0, 1));
        let second = queries.legality_with_proof(&proof).to_vec();
        assert_eq!(queries.cache_stats(), (1, 1));
        assert_eq!(first, second);
    }
}
