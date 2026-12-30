//! V2 plan-recipe prototype (D265, extended D272; policy D260).
//!
//! Pure, analysis-only plan construction for legal explicit-vector and
//! `parallel_map` candidates reported by V1 legality. Plans name only existing
//! legal lowerings, carry structural cost inputs with provenance, remain
//! deterministic and dumpable, and never select or transform a lowering.

use std::fmt::Write as _;

use crate::diag::Span;
use crate::hir::{BinOp, Ty, UnaryOp};
use crate::legality::{self, CandidateKind, Finding};
use crate::mir::{self, Operand, Place, RValue, Stmt};
use crate::target::TargetProfile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlternativeKind {
    LlvmVector,
    InterpreterLanes,
    ScalarForm,
    NativePthreads,
    SequentialParallel,
    WasmSequential,
}

impl AlternativeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AlternativeKind::LlvmVector => "llvm-vector",
            AlternativeKind::InterpreterLanes => "interpreter-lanes",
            AlternativeKind::ScalarForm => "scalar-form",
            AlternativeKind::NativePthreads => "native-pthreads",
            AlternativeKind::SequentialParallel => "sequential-parallel",
            AlternativeKind::WasmSequential => "wasm-sequential",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostValue {
    Int(i64),
    Bool(bool),
    Text(String),
}

impl CostValue {
    fn render(&self) -> String {
        match self {
            CostValue::Int(value) => value.to_string(),
            CostValue::Bool(value) => value.to_string(),
            CostValue::Text(value) => value.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostInput {
    pub name: &'static str,
    pub value: CostValue,
    pub provenance: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoweringRef {
    pub path: &'static str,
    pub detail: &'static str,
}

/// Deterministic canonical lowering fragment emitted for one recipe (D407).
/// The fragment is produced by the recipe's emitter alongside its cost inputs
/// and is tied to the actual lowering artifact naming/instructions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeEmission {
    pub artifact: &'static str,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateKey {
    pub function: String,
    pub kind: CandidateKind,
    pub span: Span,
    pub shape: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub id: String,
    pub candidate: CandidateKey,
    pub alternative: AlternativeKind,
    pub cost_inputs: Vec<CostInput>,
    pub lower: LoweringRef,
    pub emission: RecipeEmission,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub candidate: CandidateKey,
    pub alternatives: Vec<Recipe>,
    pub chosen: Option<AlternativeKind>,
    pub evidence: Vec<&'static str>,
}

impl Plan {
    /// Deterministic one-plan snapshot dump; no plan chooses an alternative.
    pub fn render(&self) -> String {
        let evidence = if self.evidence.is_empty() {
            "none".to_string()
        } else {
            self.evidence.join(",")
        };
        let chosen = match self.chosen {
            Some(kind) => kind.as_str(),
            None => "none",
        };
        let mut out = format!(
            "plan {} {} {} @{}:{}:{} chosen={} evidence={}",
            self.candidate.function,
            self.candidate.kind.as_str(),
            self.candidate.shape,
            self.candidate.span.source,
            self.candidate.span.line,
            self.candidate.span.col,
            chosen,
            evidence
        );
        for recipe in &self.alternatives {
            let cost: Vec<String> = recipe
                .cost_inputs
                .iter()
                .map(|input| {
                    format!(
                        "{}={}[{}]",
                        input.name,
                        input.value.render(),
                        input.provenance
                    )
                })
                .collect();
            let _ = write!(
                out,
                "\n  recipe {} alt={} lower={} ({}) cost={} emit={}[{}]",
                recipe.id,
                recipe.alternative.as_str(),
                recipe.lower.path,
                recipe.lower.detail,
                cost.join(","),
                recipe.emission.artifact,
                recipe.emission.text
            );
        }
        out
    }
}

/// Render plans joined by newlines in deterministic build order.
pub fn render(plans: &[Plan]) -> String {
    plans
        .iter()
        .map(Plan::render)
        .collect::<Vec<_>>()
        .join("\n")
}

struct Descriptor {
    function: String,
    kind: CandidateKind,
    span: Span,
    shape: String,
    operation: String,
    element: Option<&'static str>,
    lanes: Option<u32>,
    elements: Option<usize>,
    lane_index: Option<Option<i64>>,
    worker: Option<String>,
    worker_arity: Option<usize>,
    context: bool,
    count_const: Option<i64>,
}

struct Scanner<'a> {
    functions: &'a [mir::Function],
    function: &'a mir::Function,
    out: &'a mut Vec<Descriptor>,
}

/// Build deterministic plans for legal vector and `parallel_map` findings.
/// Rejected candidates and legal loop candidates emit no plan because no
/// alternative widening lowering exists in this prototype.
pub fn build_plans(program: &mir::Program, profile: TargetProfile) -> Vec<Plan> {
    let findings = legality::analyze(program);
    let mut descriptors = Vec::new();
    for function in &program.functions {
        let mut scanner = Scanner {
            functions: &program.functions,
            function,
            out: &mut descriptors,
        };
        for stmt in &function.body {
            scanner.stmt(stmt);
        }
    }
    let mut used = vec![false; descriptors.len()];
    let mut plans = Vec::new();
    for finding in &findings {
        if !matches!(
            finding.kind,
            CandidateKind::Vector | CandidateKind::ParallelMap
        ) {
            continue;
        }
        let position = descriptors
            .iter()
            .enumerate()
            .find_map(|(index, descriptor)| {
                (!used[index]
                    && descriptor.function == finding.function
                    && descriptor.kind == finding.kind
                    && descriptor.span == finding.span)
                    .then_some(index)
            });
        if let Some(index) = position {
            used[index] = true;
            if finding.is_legal() {
                plans.push(build_plan(&descriptors[index], finding, profile));
            }
        }
    }
    plans
}

impl Scanner<'_> {
    fn push(&mut self, descriptor: Descriptor) {
        self.out.push(Descriptor {
            function: self.function.symbol.clone(),
            ..descriptor
        });
    }

    fn vector(&mut self, span: Span, operation: String, elem_ty: &Ty, lanes: u32) -> Descriptor {
        let element = vector_elem_label(elem_ty);
        Descriptor {
            function: String::new(),
            kind: CandidateKind::Vector,
            span,
            shape: format!("vector:{operation}:{element}:{lanes}"),
            operation,
            element: Some(element),
            lanes: Some(lanes),
            elements: None,
            lane_index: None,
            worker: None,
            worker_arity: None,
            context: false,
            count_const: None,
        }
    }

    fn place(&mut self, place: &Place) {
        match place {
            Place::Local(_) => {}
            Place::Field { base, .. } | Place::Index { base, .. } => self.place(base),
            Place::Lane {
                base,
                elem_ty,
                lanes,
                span,
                ..
            } => {
                self.place(base);
                let descriptor = self.vector(*span, "lane-place".to_string(), elem_ty, *lanes);
                self.push(descriptor);
            }
        }
    }

    fn rvalue(&mut self, value: &RValue) {
        match value {
            RValue::VectorLit {
                elem_ty,
                lanes,
                elems,
            } => {
                let mut descriptor =
                    self.vector(Span::new(0, 0), "lit".to_string(), elem_ty, *lanes);
                descriptor.elements = Some(elems.len());
                self.push(descriptor);
            }
            RValue::VectorSplat { elem_ty, lanes, .. } => {
                let descriptor = self.vector(Span::new(0, 0), "splat".to_string(), elem_ty, *lanes);
                self.push(descriptor);
            }
            RValue::LaneExtract {
                elem_ty,
                lanes,
                span,
                index,
                ..
            } => {
                let mut descriptor =
                    self.vector(*span, "lane-extract".to_string(), elem_ty, *lanes);
                descriptor.lane_index = Some(const_operand(index));
                self.push(descriptor);
            }
            RValue::LaneInsert {
                elem_ty,
                lanes,
                span,
                index,
                ..
            } => {
                let mut descriptor = self.vector(*span, "lane-insert".to_string(), elem_ty, *lanes);
                descriptor.lane_index = Some(const_operand(index));
                self.push(descriptor);
            }
            RValue::VectorSelect { elem_ty, lanes, .. } => {
                let descriptor =
                    self.vector(Span::new(0, 0), "select".to_string(), elem_ty, *lanes);
                self.push(descriptor);
            }
            RValue::VectorAny { lanes, .. } => {
                let descriptor = self.vector(Span::new(0, 0), "any".to_string(), &Ty::Bool, *lanes);
                self.push(descriptor);
            }
            RValue::VectorAll { lanes, .. } => {
                let descriptor = self.vector(Span::new(0, 0), "all".to_string(), &Ty::Bool, *lanes);
                self.push(descriptor);
            }
            RValue::VectorMin { lanes, .. } => {
                let descriptor = self.vector(Span::new(0, 0), "min".to_string(), &Ty::Int, *lanes);
                self.push(descriptor);
            }
            RValue::VectorMax { lanes, .. } => {
                let descriptor = self.vector(Span::new(0, 0), "max".to_string(), &Ty::Int, *lanes);
                self.push(descriptor);
            }
            RValue::VectorReduceAdd { lanes, span, .. } => {
                let descriptor = self.vector(*span, "reduce-add".to_string(), &Ty::Int, *lanes);
                self.push(descriptor);
            }
            RValue::VectorReduceMin { lanes, .. } => {
                let descriptor =
                    self.vector(Span::new(0, 0), "reduce-min".to_string(), &Ty::Int, *lanes);
                self.push(descriptor);
            }
            RValue::VectorReduceMax { lanes, .. } => {
                let descriptor =
                    self.vector(Span::new(0, 0), "reduce-max".to_string(), &Ty::Int, *lanes);
                self.push(descriptor);
            }
            RValue::VectorReverse { elem_ty, lanes, .. } => {
                let descriptor =
                    self.vector(Span::new(0, 0), "reverse".to_string(), elem_ty, *lanes);
                self.push(descriptor);
            }
            RValue::Unary { op, operand, span } => {
                if let Operand::Local(local) = operand
                    && let Some(definition) = self.function.locals.get(*local as usize)
                    && let Ty::Vector(elem_ty, lanes) = &definition.ty
                {
                    let label = unary_label(*op);
                    let descriptor = self.vector(*span, format!("unary-{label}"), elem_ty, *lanes);
                    self.push(descriptor);
                }
            }
            RValue::Binary { op, span, ty, .. } => {
                if let Ty::Vector(elem_ty, lanes) = ty {
                    let label = binop_label(*op);
                    let descriptor = self.vector(*span, format!("binary-{label}"), elem_ty, *lanes);
                    self.push(descriptor);
                }
            }
            RValue::ParallelMap {
                worker,
                count,
                context,
                span,
            } => {
                let worker_function = self.functions.get(*worker as usize);
                let worker_symbol = worker_function
                    .map(|function| function.symbol.clone())
                    .unwrap_or_else(|| "<missing>".to_string());
                let context_present = context.is_some();
                let context_label = if context_present { "ctx" } else { "noctx" };
                self.push(Descriptor {
                    function: String::new(),
                    kind: CandidateKind::ParallelMap,
                    span: *span,
                    shape: format!("parallel-map:{worker_symbol}:{context_label}"),
                    operation: "parallel-map".to_string(),
                    element: None,
                    lanes: None,
                    elements: None,
                    lane_index: None,
                    worker: Some(worker_symbol),
                    worker_arity: worker_function.map(|function| function.params.len()),
                    context: context_present,
                    count_const: const_operand(count),
                });
            }
            RValue::Clone { place, .. } | RValue::Field { base: place, .. } => self.place(place),
            RValue::Index { base, .. } => self.place(base),
            _ => {}
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Assign { value, .. } | Stmt::Destructure { value, .. } | Stmt::Expr(value) => {
                self.rvalue(value);
            }
            Stmt::AssignPlace { place, value, .. } | Stmt::CompoundAssign { place, value, .. } => {
                self.place(place);
                self.rvalue(value);
            }
            Stmt::Swap { left, right, .. } => {
                self.place(left);
                self.place(right);
            }
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                for nested in then_body {
                    self.stmt(nested);
                }
                for nested in else_body {
                    self.stmt(nested);
                }
            }
            Stmt::Loop { body } | Stmt::ForRange { body, .. } | Stmt::ForList { body, .. } => {
                for nested in body {
                    self.stmt(nested);
                }
            }
            Stmt::Match { arms, .. } => {
                for arm in arms {
                    for nested in &arm.body {
                        self.stmt(nested);
                    }
                }
            }
            Stmt::Drop(_)
            | Stmt::Return { .. }
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::Check(_) => {}
        }
    }
}

fn build_plan(descriptor: &Descriptor, finding: &Finding, profile: TargetProfile) -> Plan {
    let candidate = CandidateKey {
        function: descriptor.function.clone(),
        kind: descriptor.kind,
        span: finding.span,
        shape: descriptor.shape.clone(),
    };
    let (alternatives, evidence) = match descriptor.kind {
        CandidateKind::Vector => (
            vector_recipes(descriptor, &candidate, profile),
            vec![
                "legality:D263",
                "benchmarks.md:2026-12-28-v2-plan-cost-inputs",
                "benchmarks.md:2026-12-28-v2-alternative-measurements",
                "benchmarks.md:2026-12-30-v2-recipe-emission",
            ],
        ),
        CandidateKind::ParallelMap => (
            parallel_recipes(descriptor, &candidate, profile),
            vec![
                "legality:D263",
                "runtime:D115",
                "benchmarks.md:2026-12-28-v2-plan-cost-inputs",
                "benchmarks.md:2026-12-28-v2-alternative-measurements",
                "benchmarks.md:2026-12-30-v2-recipe-emission",
            ],
        ),
        CandidateKind::Loop => (Vec::new(), Vec::new()),
    };
    Plan {
        candidate,
        alternatives,
        chosen: None,
        evidence,
    }
}

fn target_inputs(profile: TargetProfile) -> Vec<CostInput> {
    let facts = profile.facts();
    vec![
        CostInput {
            name: "target",
            value: CostValue::Text(facts.target.as_str().to_string()),
            provenance: "target.rs",
        },
        CostInput {
            name: "opt",
            value: CostValue::Text(facts.opt.as_str().to_string()),
            provenance: "target.rs",
        },
        CostInput {
            name: "cpu",
            value: CostValue::Text(facts.cpu.as_str().to_string()),
            provenance: "target.rs",
        },
        CostInput {
            name: "debug_info",
            value: CostValue::Bool(facts.debug_info),
            provenance: "target.rs",
        },
        CostInput {
            name: "simd_bits",
            value: match facts.vector.declared_simd_bits {
                Some(bits) => CostValue::Int(bits as i64),
                None => CostValue::Text("host-dependent".to_string()),
            },
            provenance: "target.rs",
        },
    ]
}

fn vector_recipes(
    descriptor: &Descriptor,
    candidate: &CandidateKey,
    profile: TargetProfile,
) -> Vec<Recipe> {
    let facts = profile.facts();
    let mut base = vec![
        CostInput {
            name: "operation",
            value: CostValue::Text(descriptor.operation.clone()),
            provenance: "mir",
        },
        CostInput {
            name: "element",
            value: CostValue::Text(descriptor.element.unwrap_or("other").to_string()),
            provenance: "mir",
        },
        CostInput {
            name: "lanes",
            value: CostValue::Int(descriptor.lanes.unwrap_or(0) as i64),
            provenance: "mir",
        },
    ];
    if let Some(elements) = descriptor.elements {
        base.push(CostInput {
            name: "elements",
            value: CostValue::Int(elements as i64),
            provenance: "mir",
        });
    }
    if let Some(index) = descriptor.lane_index {
        base.push(CostInput {
            name: "lane_index",
            value: match index {
                Some(value) => CostValue::Text(format!("const:{value}")),
                None => CostValue::Text("dynamic".to_string()),
            },
            provenance: "mir",
        });
    }
    let lanes = descriptor.lanes.unwrap_or(0) as i64;
    let scalar_ops = match descriptor.operation.as_str() {
        "lane-extract" | "lane-insert" | "lane-place" => 1,
        _ => lanes,
    };
    base.push(CostInput {
        name: "scalar_ops",
        value: CostValue::Int(scalar_ops),
        provenance: "mir",
    });
    let result_kind = match descriptor.operation.as_str() {
        "lane-extract" | "lane-insert" | "lane-place" | "reduce-add" | "reduce-min"
        | "reduce-max" => "scalar",
        "any" | "all" => "bool",
        _ => "vector",
    };
    base.push(CostInput {
        name: "result_kind",
        value: CostValue::Text(result_kind.to_string()),
        provenance: "mir",
    });
    base.extend(target_inputs(profile));
    let fragment = vector_operation_fragment(descriptor);
    let mut recipes = Vec::new();
    if facts.vector.vector_instructions {
        let mut llvm_cost = base.clone();
        llvm_cost.push(CostInput {
            name: "execution",
            value: CostValue::Text("vector-instructions".to_string()),
            provenance: "lowering",
        });
        llvm_cost.push(CostInput {
            name: "vector_backend",
            value: CostValue::Text("llvm".to_string()),
            provenance: "target.rs",
        });
        recipes.push(Recipe {
            id: "llvm-vector".to_string(),
            candidate: candidate.clone(),
            alternative: AlternativeKind::LlvmVector,
            cost_inputs: llvm_cost,
            lower: LoweringRef {
                path: "crates/compiler/src/llvm_ir.rs",
                detail: "typed <N x elem> vector value lowering",
            },
            emission: RecipeEmission {
                artifact: "llvm-ir",
                text: fragment.clone(),
            },
        });
    }
    if facts.vector.scalar_lanes {
        let mut interp_cost = base.clone();
        interp_cost.push(CostInput {
            name: "execution",
            value: CostValue::Text("scalar-lane-loop".to_string()),
            provenance: "lowering",
        });
        interp_cost.push(CostInput {
            name: "vector_backend",
            value: CostValue::Text("interpreter".to_string()),
            provenance: "target.rs",
        });
        recipes.push(Recipe {
            id: "interpreter-lanes".to_string(),
            candidate: candidate.clone(),
            alternative: AlternativeKind::InterpreterLanes,
            cost_inputs: interp_cost,
            lower: LoweringRef {
                path: "crates/compiler/src/interp.rs",
                detail: "lane-loop vector semantics",
            },
            emission: RecipeEmission {
                artifact: "interpreter",
                text: format!("lane-loop {fragment}"),
            },
        });
    }
    if facts.vector.scalar_backend {
        let mut scalar_cost = base;
        scalar_cost.push(CostInput {
            name: "execution",
            value: CostValue::Text("scalar-lane-expansion".to_string()),
            provenance: "lowering",
        });
        scalar_cost.push(CostInput {
            name: "vector_backend",
            value: CostValue::Text("owned-x86-64".to_string()),
            provenance: "target.rs",
        });
        recipes.push(Recipe {
            id: "scalar-form".to_string(),
            candidate: candidate.clone(),
            alternative: AlternativeKind::ScalarForm,
            cost_inputs: scalar_cost,
            lower: LoweringRef {
                path: "crates/compiler/src/x86_64.rs",
                detail: "lane-array scalar expansion",
            },
            emission: RecipeEmission {
                artifact: "owned-asm",
                text: format!("scalar-lane-expansion {fragment}"),
            },
        });
    }
    recipes
}

fn parallel_recipes(
    descriptor: &Descriptor,
    candidate: &CandidateKey,
    profile: TargetProfile,
) -> Vec<Recipe> {
    let facts = profile.facts();
    let mut base = vec![
        CostInput {
            name: "worker",
            value: CostValue::Text(descriptor.worker.clone().unwrap_or_default()),
            provenance: "mir",
        },
        CostInput {
            name: "context",
            value: CostValue::Bool(descriptor.context),
            provenance: "mir",
        },
        CostInput {
            name: "context_supported",
            value: CostValue::Bool(facts.parallel.context_supported),
            provenance: "target.rs",
        },
        CostInput {
            name: "count",
            value: match descriptor.count_const {
                Some(count) => CostValue::Text(format!("const:{count}")),
                None => CostValue::Text("dynamic".to_string()),
            },
            provenance: "mir",
        },
        CostInput {
            name: "result_kind",
            value: CostValue::Text("list-int".to_string()),
            provenance: "mir",
        },
    ];
    if let Some(arity) = descriptor.worker_arity {
        base.push(CostInput {
            name: "worker_arity",
            value: CostValue::Int(arity as i64),
            provenance: "mir",
        });
    }
    base.extend(target_inputs(profile));
    let count_text = match descriptor.count_const {
        Some(count) => format!("const:{count}"),
        None => "dynamic".to_string(),
    };
    let worker = descriptor.worker.clone().unwrap_or_default();
    match facts.parallel.dispatch {
        crate::target::ParallelDispatch::Pthreads => {
            let mut native_cost = base.clone();
            native_cost.push(CostInput {
                name: "max_workers",
                value: CostValue::Int(facts.parallel.max_workers as i64),
                provenance: "target.rs",
            });
            native_cost.push(CostInput {
                name: "effective_workers",
                value: match descriptor.count_const {
                    Some(count) => CostValue::Text(format!(
                        "const:{}",
                        count.clamp(0, facts.parallel.max_workers as i64)
                    )),
                    None => CostValue::Text("dynamic".to_string()),
                },
                provenance: "target.rs",
            });
            native_cost.push(CostInput {
                name: "dispatch",
                value: CostValue::Text(facts.parallel.dispatch.as_str().to_string()),
                provenance: "target.rs",
            });
            let symbol = if descriptor.context {
                "@octo_parallel_map_ctx"
            } else {
                "@octo_parallel_map"
            };
            let mut recipes = vec![Recipe {
                id: "native-pthreads".to_string(),
                candidate: candidate.clone(),
                alternative: AlternativeKind::NativePthreads,
                cost_inputs: native_cost,
                lower: LoweringRef {
                    path: "crates/runtime/src/runtime_core.rs",
                    detail: "octo_parallel_map[_ctx] pthreads (at most min(count, 8))",
                },
                emission: RecipeEmission {
                    artifact: "llvm-ir+runtime",
                    text: format!("call {symbol} worker={worker} count={count_text}"),
                },
            }];
            let mut sequential_cost = base;
            sequential_cost.push(CostInput {
                name: "max_workers",
                value: CostValue::Int(1),
                provenance: "target.rs",
            });
            sequential_cost.push(CostInput {
                name: "effective_workers",
                value: CostValue::Int(1),
                provenance: "target.rs",
            });
            sequential_cost.push(CostInput {
                name: "dispatch",
                value: CostValue::Text("sequential".to_string()),
                provenance: "lowering",
            });
            recipes.push(Recipe {
                id: "sequential-parallel".to_string(),
                candidate: candidate.clone(),
                alternative: AlternativeKind::SequentialParallel,
                cost_inputs: sequential_cost,
                lower: LoweringRef {
                    path: "crates/compiler/src/interp.rs",
                    detail: "ascending-index sequential loop",
                },
                emission: RecipeEmission {
                    artifact: "interpreter",
                    text: format!(
                        "ascending-index-loop worker={worker} count={count_text} context={}",
                        descriptor.context
                    ),
                },
            });
            recipes
        }
        crate::target::ParallelDispatch::WasmSequential => {
            let mut wasm_cost = base;
            wasm_cost.push(CostInput {
                name: "max_workers",
                value: CostValue::Int(facts.parallel.max_workers as i64),
                provenance: "target.rs",
            });
            wasm_cost.push(CostInput {
                name: "effective_workers",
                value: CostValue::Int(1),
                provenance: "target.rs",
            });
            wasm_cost.push(CostInput {
                name: "dispatch",
                value: CostValue::Text(facts.parallel.dispatch.as_str().to_string()),
                provenance: "target.rs",
            });
            vec![Recipe {
                id: "wasm-sequential".to_string(),
                candidate: candidate.clone(),
                alternative: AlternativeKind::WasmSequential,
                cost_inputs: wasm_cost,
                lower: LoweringRef {
                    path: "crates/compiler/src/llvm_ir.rs",
                    detail: "sequential parallel_map loop (no threads/imports)",
                },
                emission: RecipeEmission {
                    artifact: "wasm-ir",
                    text: format!(
                        "wasm-sequential-loop call @octo_alloc worker={worker} count={count_text}"
                    ),
                },
            }]
        }
    }
}

fn vector_operation_fragment(descriptor: &Descriptor) -> String {
    let lanes = descriptor.lanes.unwrap_or(0);
    let elem_ty = match descriptor.element {
        Some("bool") => Ty::Bool,
        _ => Ty::Int,
    };
    let ty = crate::llvm_ir::vector_type_text(&elem_ty, lanes);
    match descriptor.operation.as_str() {
        "binary-+" if elem_ty == Ty::Int => {
            format!("{ty} call @llvm.sadd.with.overflow.v{lanes}i64")
        }
        "binary--" if elem_ty == Ty::Int => {
            format!("{ty} call @llvm.ssub.with.overflow.v{lanes}i64")
        }
        "binary-*" if elem_ty == Ty::Int => {
            format!("{ty} call @llvm.smul.with.overflow.v{lanes}i64")
        }
        "binary-/" => format!("{ty} extractelement/sdiv lane-loop"),
        "binary-%" => format!("{ty} extractelement/srem lane-loop"),
        "binary-<" => format!("{ty} icmp slt"),
        "binary-<=" => format!("{ty} icmp sle"),
        "binary->" => format!("{ty} icmp sgt"),
        "binary->=" => format!("{ty} icmp sge"),
        "binary-==" => format!("{ty} icmp eq"),
        "binary-!=" => format!("{ty} icmp ne"),
        "binary-and" => format!("{ty} and"),
        "binary-or" => format!("{ty} or"),
        "lit" => format!("{ty} insertelement"),
        "splat" => format!("{ty} insertelement-chain"),
        "select" => format!("{ty} select"),
        "any" | "all" => format!("{ty} extractelement/icmp"),
        "reduce-add" => format!("{ty} extractelement/add-chain"),
        "reduce-min" => format!("{ty} extractelement/smin-chain"),
        "reduce-max" => format!("{ty} extractelement/smax-chain"),
        "min" => format!("{ty} smin"),
        "max" => format!("{ty} smax"),
        "reverse" => format!("{ty} extractelement/insertelement-reverse"),
        "unary-neg" => format!("{ty} sub-zero/sub-overflow-check"),
        "unary-not" => format!("{ty} xor-all-ones"),
        other => format!("{ty} {other}"),
    }
}

fn const_operand(operand: &Operand) -> Option<i64> {
    match operand {
        Operand::Int(value) => Some(*value),
        _ => None,
    }
}

fn vector_elem_label(ty: &Ty) -> &'static str {
    match ty {
        Ty::Int => "int",
        Ty::Bool => "bool",
        _ => "other",
    }
}

fn binop_label(op: BinOp) -> &'static str {
    op.symbol()
}

fn unary_label(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "neg",
        UnaryOp::Not => "not",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(source: &str) -> mir::Program {
        crate::compile_to_mir(source, "test.octo").expect("test source compiles")
    }

    const VECTOR_SOURCE: &str = "def main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(2)\n    c: Vector[Int, 4] = a + b\n    d: Vector[Int, 4] = -c\n    print(d.reduce_add())\n";

    const PARALLEL_CTX_SOURCE: &str = "def worker(i: Int, ctx: Int) -> Int:\n    return i + ctx\n\ndef main():\n    xs: List[Int] = parallel_map(worker, 8, 3)\n    print(len(xs))\n";

    #[test]
    fn builds_deterministic_vector_plans() {
        let program = compile(VECTOR_SOURCE);
        let profile = TargetProfile::native();
        let first = build_plans(&program, profile);
        let second = build_plans(&program, profile);
        assert_eq!(first, second);
        assert!(!first.is_empty());
        assert!(first.iter().all(|plan| plan.chosen.is_none()));
        assert!(first.iter().all(|plan| {
            plan.alternatives.len() == 3
                && plan.alternatives[0].alternative == AlternativeKind::LlvmVector
                && plan.alternatives[1].alternative == AlternativeKind::InterpreterLanes
                && plan.alternatives[2].alternative == AlternativeKind::ScalarForm
        }));
        let wasm = build_plans(&program, TargetProfile::wasm());
        assert!(wasm.iter().all(|plan| {
            plan.alternatives.len() == 2
                && plan.alternatives[0].alternative == AlternativeKind::LlvmVector
                && plan.alternatives[1].alternative == AlternativeKind::InterpreterLanes
        }));
        assert!(
            first
                .iter()
                .any(|plan| plan.candidate.shape == "vector:binary-+:int:4")
        );
        assert!(
            first
                .iter()
                .any(|plan| plan.candidate.shape == "vector:unary-neg:int:4")
        );
        let rendered = render(&first);
        assert!(rendered.contains("chosen=none"));
        assert!(rendered.contains("lanes=4[mir]"));
        assert!(rendered.contains("cpu=generic[target.rs]"));
        assert_eq!(rendered, render(&build_plans(&program, profile)));
    }

    #[test]
    fn builds_parallel_plans_per_target() {
        let program = compile(PARALLEL_CTX_SOURCE);
        let native = build_plans(&program, TargetProfile::native());
        assert_eq!(native.len(), 1);
        let plan = &native[0];
        assert_eq!(plan.candidate.kind, CandidateKind::ParallelMap);
        assert_eq!(plan.candidate.shape, "parallel-map:octo_fn_worker:ctx");
        assert_eq!(plan.alternatives.len(), 2);
        assert_eq!(
            plan.alternatives[0].alternative,
            AlternativeKind::NativePthreads
        );
        assert_eq!(
            plan.alternatives[1].alternative,
            AlternativeKind::SequentialParallel
        );
        let native_dump = plan.render();
        assert!(native_dump.contains("context=true[mir]"));
        assert!(native_dump.contains("count=const:8[mir]"));
        assert!(native_dump.contains("result_kind=list-int[mir]"));
        assert!(native_dump.contains("worker_arity=2[mir]"));
        assert!(native_dump.contains("context_supported=true[target.rs]"));
        assert!(native_dump.contains("max_workers=8[target.rs]"));
        assert!(native_dump.contains("max_workers=1[target.rs]"));
        assert!(native_dump.contains("effective_workers=const:8[target.rs]"));
        assert!(native_dump.contains("effective_workers=1[target.rs]"));
        assert!(native_dump.contains("debug_info=true[target.rs]"));
        assert!(native_dump.contains("simd_bits=128[target.rs]"));

        let wasm = build_plans(
            &program,
            TargetProfile::default_for(crate::target::TargetKind::Wasm32),
        );
        assert_eq!(wasm.len(), 1);
        assert_eq!(wasm[0].alternatives.len(), 1);
        assert_eq!(
            wasm[0].alternatives[0].alternative,
            AlternativeKind::WasmSequential
        );
        assert!(
            wasm[0]
                .render()
                .contains("dispatch=wasm-sequential[target.rs]")
        );
        assert!(wasm[0].render().contains("effective_workers=1[target.rs]"));
        assert!(
            wasm[0]
                .render()
                .contains("simd_bits=host-dependent[target.rs]")
        );
        assert!(wasm[0].render().contains("debug_info=false[target.rs]"));
    }

    #[test]
    fn skips_rejected_and_loop_candidates() {
        let loop_source =
            "def main():\n    x: Int = 0\n    for i in 0..4:\n        x = i\n    print(x)\n";
        let program = compile(loop_source);
        assert!(build_plans(&program, TargetProfile::native()).is_empty());

        let mut program = compile(VECTOR_SOURCE);
        let main = program
            .functions
            .iter_mut()
            .find(|function| function.name == "main")
            .expect("main");
        let mut mutated = false;
        for stmt in &mut main.body {
            if let Stmt::Assign {
                value: RValue::VectorLit { lanes, .. },
                ..
            } = stmt
            {
                *lanes = 0;
                mutated = true;
                break;
            }
        }
        assert!(mutated);
        let plans = build_plans(&program, TargetProfile::native());
        assert!(
            plans
                .iter()
                .all(|plan| !plan.candidate.shape.contains(":lit:")),
            "rejected vector literal must not produce a plan"
        );
    }

    #[test]
    fn render_snapshot_is_stable() {
        let program = compile(VECTOR_SOURCE);
        let plans = build_plans(&program, TargetProfile::native());
        let first = plans[0].render();
        let expected_head = "plan octo_fn_main vector vector:lit:int:4 @0:0:0 chosen=none evidence=legality:D263,benchmarks.md:2026-12-28-v2-plan-cost-inputs,benchmarks.md:2026-12-28-v2-alternative-measurements,benchmarks.md:2026-12-30-v2-recipe-emission";
        assert!(first.starts_with(expected_head));
        assert!(first.contains(
            "  recipe llvm-vector alt=llvm-vector lower=crates/compiler/src/llvm_ir.rs (typed <N x elem> vector value lowering) cost=operation=lit[mir],element=int[mir],lanes=4[mir],elements=4[mir],scalar_ops=4[mir],result_kind=vector[mir],target=native[target.rs],opt=0[target.rs],cpu=generic[target.rs],debug_info=true[target.rs],simd_bits=128[target.rs],execution=vector-instructions[lowering],vector_backend=llvm[target.rs] emit=llvm-ir[<4 x i64> insertelement]"
        ));
        assert!(
            first
                .contains("recipe scalar-form alt=scalar-form lower=crates/compiler/src/x86_64.rs")
        );
        assert!(first.contains("emit=owned-asm[scalar-lane-expansion <4 x i64> insertelement]"));
    }
    #[test]
    fn recipe_emissions_are_deterministic_and_tie_to_actual_lowering() {
        let vector = compile(VECTOR_SOURCE);
        let vector_ll = crate::emit_ll(&vector);
        let plans = build_plans(&vector, TargetProfile::native());
        let binary_plan = plans
            .iter()
            .find(|plan| plan.candidate.shape == "vector:binary-+:int:4")
            .expect("binary vector plan");
        let llvm_recipe = &binary_plan.alternatives[0];
        assert_eq!(llvm_recipe.emission.artifact, "llvm-ir");
        assert_eq!(
            llvm_recipe.emission.text,
            "<4 x i64> call @llvm.sadd.with.overflow.v4i64"
        );
        assert!(vector_ll.contains("<4 x i64>"));
        assert!(vector_ll.contains("@llvm.sadd.with.overflow.v4i64"));
        let interp = &binary_plan.alternatives[1];
        assert_eq!(interp.emission.artifact, "interpreter");
        assert!(interp.emission.text.contains("lane-loop <4 x i64>"));
        let scalar = &binary_plan.alternatives[2];
        assert_eq!(scalar.emission.artifact, "owned-asm");
        assert!(
            scalar
                .emission
                .text
                .contains("scalar-lane-expansion <4 x i64>")
        );
        assert_eq!(
            binary_plan.render(),
            build_plans(&vector, TargetProfile::native())
                .iter()
                .find(|plan| plan.candidate.shape == "vector:binary-+:int:4")
                .expect("binary vector plan")
                .render()
        );

        let parallel = compile(PARALLEL_CTX_SOURCE);
        let parallel_ll = crate::emit_ll(&parallel);
        let native_plan = &build_plans(&parallel, TargetProfile::native())[0];
        let native_recipe = &native_plan.alternatives[0];
        assert_eq!(native_recipe.emission.artifact, "llvm-ir+runtime");
        assert!(
            native_recipe
                .emission
                .text
                .contains("@octo_parallel_map_ctx")
        );
        assert!(parallel_ll.contains("@octo_parallel_map_ctx"));
        let sequential = &native_plan.alternatives[1];
        assert_eq!(sequential.emission.artifact, "interpreter");
        assert!(sequential.emission.text.contains("ascending-index-loop"));
        let wasm_plan = &build_plans(&parallel, TargetProfile::wasm())[0];
        let wasm_recipe = &wasm_plan.alternatives[0];
        assert_eq!(wasm_recipe.emission.artifact, "wasm-ir");
        assert!(wasm_recipe.emission.text.contains("@octo_alloc"));
        assert!(wasm_recipe.emission.text.contains("wasm-sequential-loop"));
    }
}
