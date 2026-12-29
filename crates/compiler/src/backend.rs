//! Owned-backend selection and hybrid composition policy (D259, D276).
//!
//! This module is a pure policy/reporting model: it parses the opt-in
//! `OCTO_BACKEND` selection vocabulary, assigns a backend per module under
//! explicit rules, and states which hybrid shapes are authorized. It does not
//! change the driver or make LLVM non-default; LLVM remains the canonical
//! backend until the S6 decision gate.

use std::collections::BTreeMap;

use crate::diag::Span;
use crate::mir;

/// Stable environment variable name for explicit backend opt-in (D259).
pub const BACKEND_ENV: &str = "OCTO_BACKEND";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    Llvm,
    OwnedX86_64,
}

impl BackendKind {
    /// Stable cache-key identity string (D259). Backend identity joins
    /// object/executable/interface cache keys before a second backend runs.
    pub fn identity(self) -> &'static str {
        match self {
            BackendKind::Llvm => "backend=llvm",
            BackendKind::OwnedX86_64 => "backend=owned-x86-64-sysv-v1",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            BackendKind::Llvm => "llvm",
            BackendKind::OwnedX86_64 => "owned-x86-64",
        }
    }
}

/// Parse an explicit `OCTO_BACKEND` value; unset or `llvm` selects LLVM, and
/// `owned` selects the owned x86-64 slice opt-in. Invalid or empty values are
/// explicit diagnostics; there is no silent fallback.
pub fn parse_backend(value: Option<&str>) -> Result<BackendKind, String> {
    match value {
        None => Ok(BackendKind::Llvm),
        Some(raw) => match raw.trim() {
            "llvm" => Ok(BackendKind::Llvm),
            "owned" => Ok(BackendKind::OwnedX86_64),
            "" => Err("OCTO_BACKEND is set but empty; use `llvm` or `owned`".to_string()),
            other => Err(format!(
                "invalid OCTO_BACKEND value `{other}`; use `llvm` (default) or `owned`"
            )),
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridShape {
    OwnedAnalysisThenLlvm,
    SideBySideDifferential,
    PerModuleLinking,
    PerFunctionMixing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridStatus {
    Authorized,
    AnalysisOnly,
    Gated,
}

impl HybridStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            HybridStatus::Authorized => "authorized",
            HybridStatus::AnalysisOnly => "analysis-only",
            HybridStatus::Gated => "gated",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HybridPolicy {
    pub shape: HybridShape,
    pub status: HybridStatus,
    pub reason: &'static str,
}

impl HybridShape {
    pub fn as_str(self) -> &'static str {
        match self {
            HybridShape::OwnedAnalysisThenLlvm => "owned-analysis-then-llvm",
            HybridShape::SideBySideDifferential => "side-by-side-differential",
            HybridShape::PerModuleLinking => "per-module-linking",
            HybridShape::PerFunctionMixing => "per-function-mixing",
        }
    }

    /// Current policy record for this hybrid shape (D276). Only explicit
    /// diagnostic comparison and read-only owned analysis are authorized;
    /// mixed-object and per-function codegen stay gated until ABI/cache and
    /// differential coverage justify their own decisions.
    pub fn policy(self) -> HybridPolicy {
        match self {
            HybridShape::OwnedAnalysisThenLlvm => HybridPolicy {
                shape: self,
                status: HybridStatus::AnalysisOnly,
                reason: "legality/plan analysis may inspect MIR; codegen-affecting transforms wait for S5",
            },
            HybridShape::SideBySideDifferential => HybridPolicy {
                shape: self,
                status: HybridStatus::Authorized,
                reason: "octo-dev differential compares interpreter, LLVM, and owned output; never a shipped default",
            },
            HybridShape::PerModuleLinking => HybridPolicy {
                shape: self,
                status: HybridStatus::Gated,
                reason: "requires per-module object linking, ABI parity, and backend-tagged cache identity",
            },
            HybridShape::PerFunctionMixing => HybridPolicy {
                shape: self,
                status: HybridStatus::Gated,
                reason: "requires uniform calling convention/trap/aggregate ABI and per-function selection",
            },
        }
    }
}

/// Resolved backend plan for code-bearing modules. `Uniform` preserves one
/// backend for the whole program; `PerModule` is the hybrid manifest shape
/// and is rejected while the per-module policy is gated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendPlan {
    Uniform(BackendKind),
    PerModule(BTreeMap<String, BackendKind>),
}

impl BackendPlan {
    pub fn render(&self) -> String {
        match self {
            BackendPlan::Uniform(kind) => format!("uniform backend={}", kind.as_str()),
            BackendPlan::PerModule(assignments) => {
                let entries: Vec<String> = assignments
                    .iter()
                    .map(|(module, kind)| format!("{module}={}", kind.as_str()))
                    .collect();
                format!("per-module [{}]", entries.join(", "))
            }
        }
    }
}

/// Validate explicit criteria assigning backends to code-bearing modules.
/// Empty criteria select the LLVM default uniformly. Every supplied module
/// must exist in `modules`, every module must receive an assignment when any
/// criteria are supplied (no implicit per-module fallback), and mixed
/// assignments are rejected while `PerModuleLinking` is gated.
pub fn plan_modules(
    modules: &[String],
    criteria: &BTreeMap<String, BackendKind>,
) -> Result<BackendPlan, Vec<String>> {
    let mut errors = Vec::new();
    if criteria.is_empty() {
        return Ok(BackendPlan::Uniform(BackendKind::Llvm));
    }
    for module in criteria.keys() {
        if !modules.iter().any(|known| known == module) {
            errors.push(format!("assignment names unknown module `{module}`"));
        }
    }
    for module in modules {
        if !criteria.contains_key(module) {
            errors.push(format!(
                "missing explicit backend assignment for `{module}`"
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let first = criteria
        .values()
        .next()
        .copied()
        .unwrap_or(BackendKind::Llvm);
    let uniform = criteria.values().all(|kind| *kind == first);
    if uniform {
        return Ok(BackendPlan::Uniform(first));
    }
    let policy = HybridShape::PerModuleLinking.policy();
    if policy.status != HybridStatus::Authorized {
        return Err(vec![format!(
            "mixed per-module backends are {}: {}",
            policy.status.as_str(),
            policy.reason
        )]);
    }
    Ok(BackendPlan::PerModule(criteria.clone()))
}

/// Per-construct rejection report when an explicitly selected owned backend
/// cannot lower a program: every unsupported site is rendered deterministically
/// and no fallback to LLVM is implied.
pub fn owned_unavailable_report(program: &mir::Program, target: &str) -> Result<(), Vec<String>> {
    match crate::x86_64::lower(program) {
        Ok(_) => Ok(()),
        Err(errors) => Err(errors
            .iter()
            .map(|error| format!("{target}: {}", error.render()))
            .collect()),
    }
}

/// Convenience helper for diagnostics spans that name no source location.
pub fn no_span() -> Span {
    Span::new(0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_explicit_backend_selection_without_fallback() {
        assert_eq!(parse_backend(None), Ok(BackendKind::Llvm));
        assert_eq!(parse_backend(Some("llvm")), Ok(BackendKind::Llvm));
        assert_eq!(parse_backend(Some(" owned ")), Ok(BackendKind::OwnedX86_64));
        assert!(parse_backend(Some("")).unwrap_err().contains("empty"));
        let error = parse_backend(Some("gpu")).unwrap_err();
        assert!(error.contains("invalid OCTO_BACKEND value `gpu`"));
        assert_eq!(BackendKind::Llvm.identity(), "backend=llvm");
        assert_eq!(
            BackendKind::OwnedX86_64.identity(),
            "backend=owned-x86-64-sysv-v1"
        );
    }

    #[test]
    fn records_hybrid_shape_authorization() {
        assert_eq!(
            HybridShape::OwnedAnalysisThenLlvm.policy().status,
            HybridStatus::AnalysisOnly
        );
        assert_eq!(
            HybridShape::SideBySideDifferential.policy().status,
            HybridStatus::Authorized
        );
        assert_eq!(
            HybridShape::PerModuleLinking.policy().status,
            HybridStatus::Gated
        );
        assert_eq!(
            HybridShape::PerFunctionMixing.policy().status,
            HybridStatus::Gated
        );
        assert!(
            HybridShape::PerModuleLinking
                .policy()
                .reason
                .contains("cache identity")
        );
    }

    #[test]
    fn validates_module_backend_criteria() {
        let modules = vec!["app".to_string(), "util".to_string()];
        let default = plan_modules(&modules, &BTreeMap::new()).expect("default plan");
        assert_eq!(default, BackendPlan::Uniform(BackendKind::Llvm));
        assert_eq!(default.render(), "uniform backend=llvm");

        let mut all_owned = BTreeMap::new();
        all_owned.insert("app".to_string(), BackendKind::OwnedX86_64);
        all_owned.insert("util".to_string(), BackendKind::OwnedX86_64);
        assert_eq!(
            plan_modules(&modules, &all_owned).expect("uniform owned"),
            BackendPlan::Uniform(BackendKind::OwnedX86_64)
        );

        let mut partial = BTreeMap::new();
        partial.insert("app".to_string(), BackendKind::Llvm);
        let errors = plan_modules(&modules, &partial).expect_err("partial rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("missing explicit backend assignment for `util`"))
        );

        let mut unknown = BTreeMap::new();
        unknown.insert("ghost".to_string(), BackendKind::OwnedX86_64);
        let errors = plan_modules(&modules, &unknown).expect_err("unknown rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("unknown module `ghost`"))
        );

        let mut mixed = BTreeMap::new();
        mixed.insert("app".to_string(), BackendKind::Llvm);
        mixed.insert("util".to_string(), BackendKind::OwnedX86_64);
        let errors = plan_modules(&modules, &mixed).expect_err("mixed gated");
        assert!(errors[0].contains("mixed per-module backends are gated"));
    }

    #[test]
    fn reports_owned_unsupported_constructs_with_target() {
        let program = crate::compile_to_mir(
            "export \"C\" def heavy(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) -> List[List[Int]]:\n    return [[a + b + c + d + e + f]]\n",
            "test.octo",
        )
        .expect("source compiles");
        let errors = owned_unavailable_report(&program, "test.octo").expect_err("unsupported");
        assert!(!errors.is_empty());
        assert!(errors.iter().all(|line| line.starts_with("test.octo: ")));
        assert!(errors.iter().all(|line| line.contains("unsupported:")));
    }
}
