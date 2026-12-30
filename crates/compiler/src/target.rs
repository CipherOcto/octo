//! Central target, CPU, and optimization profile (D112).
//!
//! The default profile preserves the fast development loop: native builds use
//! `-O0 -g`, freestanding wasm builds use `-O0 -nostdlib`, and no CPU-specific
//! flags are passed. Opt-in profiles select LLVM optimization levels and CPU
//! feature sets for vectorization/SIMD without changing the compiler pipeline.
//! Driver cache keys include the rendered Clang flags, so profiles never share
//! cache entries.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    Native,
    Wasm32,
}

impl TargetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TargetKind::Native => "native",
            TargetKind::Wasm32 => "wasm32-unknown-unknown",
        }
    }
}

/// LLVM optimization level selected by `--opt`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptLevel {
    O0,
    O1,
    O2,
    O3,
    Os,
    Oz,
}

impl OptLevel {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "0" => Ok(OptLevel::O0),
            "1" => Ok(OptLevel::O1),
            "2" => Ok(OptLevel::O2),
            "3" => Ok(OptLevel::O3),
            "s" => Ok(OptLevel::Os),
            "z" => Ok(OptLevel::Oz),
            other => Err(format!(
                "unknown --opt level `{other}` (expected 0, 1, 2, 3, s, or z)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            OptLevel::O0 => "0",
            OptLevel::O1 => "1",
            OptLevel::O2 => "2",
            OptLevel::O3 => "3",
            OptLevel::Os => "s",
            OptLevel::Oz => "z",
        }
    }

    /// Clang optimization flag for this level.
    pub fn clang_flag(self) -> &'static str {
        match self {
            OptLevel::O0 => "-O0",
            OptLevel::O1 => "-O1",
            OptLevel::O2 => "-O2",
            OptLevel::O3 => "-O3",
            OptLevel::Os => "-Os",
            OptLevel::Oz => "-Oz",
        }
    }

    /// Keep debug info for the default native development profile only.
    pub fn includes_debug_info(self, target: TargetKind) -> bool {
        self == OptLevel::O0 && target == TargetKind::Native
    }
}

/// Target CPU/feature profile selected by `--cpu`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpuProfile {
    Generic,
    Native,
    X86_64V2,
    X86_64V3,
    X86_64V4,
    WasmSimd128,
}

impl CpuProfile {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "generic" => Ok(CpuProfile::Generic),
            "native" => Ok(CpuProfile::Native),
            "x86-64-v2" => Ok(CpuProfile::X86_64V2),
            "x86-64-v3" => Ok(CpuProfile::X86_64V3),
            "x86-64-v4" => Ok(CpuProfile::X86_64V4),
            "wasm-simd128" => Ok(CpuProfile::WasmSimd128),
            other => Err(format!(
                "unknown --cpu profile `{other}` (expected generic, native, x86-64-v2, x86-64-v3, x86-64-v4, or wasm-simd128)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CpuProfile::Generic => "generic",
            CpuProfile::Native => "native",
            CpuProfile::X86_64V2 => "x86-64-v2",
            CpuProfile::X86_64V3 => "x86-64-v3",
            CpuProfile::X86_64V4 => "x86-64-v4",
            CpuProfile::WasmSimd128 => "wasm-simd128",
        }
    }

    /// Whether this CPU profile is available for the selected target.
    pub fn supports(self, target: TargetKind) -> bool {
        match self {
            CpuProfile::Generic => true,
            CpuProfile::Native
            | CpuProfile::X86_64V2
            | CpuProfile::X86_64V3
            | CpuProfile::X86_64V4 => target == TargetKind::Native,
            CpuProfile::WasmSimd128 => target == TargetKind::Wasm32,
        }
    }

    pub fn clang_flags(self) -> Vec<&'static str> {
        match self {
            CpuProfile::Generic => Vec::new(),
            CpuProfile::Native => vec!["-march=native"],
            CpuProfile::X86_64V2 => vec!["-march=x86-64-v2"],
            CpuProfile::X86_64V3 => vec!["-march=x86-64-v3"],
            CpuProfile::X86_64V4 => vec!["-march=x86-64-v4"],
            CpuProfile::WasmSimd128 => vec!["-msimd128"],
        }
    }
}

/// The single source of truth for Clang compile flags (D112).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetProfile {
    pub target: TargetKind,
    pub opt: OptLevel,
    pub cpu: CpuProfile,
}

impl TargetProfile {
    pub fn default_for(target: TargetKind) -> Self {
        TargetProfile {
            target,
            opt: OptLevel::O0,
            cpu: CpuProfile::Generic,
        }
    }

    pub fn native() -> Self {
        Self::default_for(TargetKind::Native)
    }

    pub fn wasm() -> Self {
        Self::default_for(TargetKind::Wasm32)
    }

    pub fn with_opt(mut self, opt: OptLevel) -> Self {
        self.opt = opt;
        self
    }

    pub fn with_cpu(mut self, cpu: CpuProfile) -> Self {
        self.cpu = cpu;
        self
    }

    /// Validate target/CPU compatibility with a usage-level error message.
    pub fn validate(self) -> Result<(), String> {
        if self.cpu.supports(self.target) {
            return Ok(());
        }
        let cpu = self.cpu.as_str();
        let hint = match (self.target, self.cpu) {
            (TargetKind::Native, CpuProfile::WasmSimd128) => {
                "`wasm-simd128` requires `--target wasm32-unknown-unknown`"
            }
            (TargetKind::Wasm32, _) => {
                "wasm32 builds accept `--cpu generic` or `--cpu wasm-simd128`"
            }
            (TargetKind::Native, _) => {
                "native builds accept `generic`, `native`, or `x86-64-v2`/`v3`/`v4`"
            }
        };
        Err(format!(
            "--cpu {cpu} is not supported for {}: {hint}",
            self.target.as_str()
        ))
    }

    /// Ordered Clang flags for this profile. The native default is exactly
    /// `["-O0", "-g"]`; the wasm default is `["-O0"]` (the driver adds
    /// `-nostdlib` for freestanding wasm builds).
    pub fn clang_flags(self) -> Vec<String> {
        let mut flags = vec![self.opt.clang_flag().to_string()];
        if self.opt.includes_debug_info(self.target) {
            flags.push("-g".to_string());
        }
        for flag in self.cpu.clang_flags() {
            flags.push(flag.to_string());
        }
        flags
    }

    /// Static target/profile facts shared by plan recipes and cost estimation
    /// (D407). These are declared profile facts, not measured thresholds.
    pub fn facts(self) -> TargetFacts {
        TargetFacts {
            target: self.target,
            opt: self.opt,
            cpu: self.cpu,
            debug_info: self.opt.includes_debug_info(self.target),
            vector: VectorTargetFacts {
                vector_instructions: true,
                scalar_lanes: true,
                scalar_backend: self.target == TargetKind::Native,
                declared_simd_bits: declared_simd_bits(self.target, self.cpu),
            },
            parallel: ParallelTargetFacts {
                max_workers: if self.target == TargetKind::Native {
                    MAX_PARALLEL_WORKERS
                } else {
                    1
                },
                dispatch: match self.target {
                    TargetKind::Native => ParallelDispatch::Pthreads,
                    TargetKind::Wasm32 => ParallelDispatch::WasmSequential,
                },
                context_supported: true,
            },
        }
    }
}

/// Runtime bound for native `parallel_map` workers (D115/D121, D407).
pub const MAX_PARALLEL_WORKERS: u32 = 8;

/// Vector lowering capabilities declared by a target profile (D407).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VectorTargetFacts {
    pub vector_instructions: bool,
    pub scalar_lanes: bool,
    pub scalar_backend: bool,
    pub declared_simd_bits: Option<u32>,
}

/// Parallel dispatch facts declared by a target profile (D407).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParallelDispatch {
    Pthreads,
    WasmSequential,
}

impl ParallelDispatch {
    pub fn as_str(self) -> &'static str {
        match self {
            ParallelDispatch::Pthreads => "pthreads",
            ParallelDispatch::WasmSequential => "wasm-sequential",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParallelTargetFacts {
    pub max_workers: u32,
    pub dispatch: ParallelDispatch,
    pub context_supported: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetFacts {
    pub target: TargetKind,
    pub opt: OptLevel,
    pub cpu: CpuProfile,
    pub debug_info: bool,
    pub vector: VectorTargetFacts,
    pub parallel: ParallelTargetFacts,
}

fn declared_simd_bits(target: TargetKind, cpu: CpuProfile) -> Option<u32> {
    match (target, cpu) {
        (TargetKind::Native, CpuProfile::Generic | CpuProfile::X86_64V2) => Some(128),
        (TargetKind::Native, CpuProfile::X86_64V3) => Some(256),
        (TargetKind::Native, CpuProfile::X86_64V4) => Some(512),
        (TargetKind::Native, CpuProfile::Native) => None,
        (TargetKind::Wasm32, CpuProfile::WasmSimd128) => Some(128),
        (TargetKind::Wasm32, _) | (TargetKind::Native, CpuProfile::WasmSimd128) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profiles_keep_the_dev_and_wasm_flags() {
        assert_eq!(TargetProfile::native().clang_flags(), ["-O0", "-g"]);
        assert_eq!(TargetProfile::wasm().clang_flags(), ["-O0"]);
    }

    #[test]
    fn facts_tables_describe_vector_and_parallel_targets() {
        let native = TargetProfile::native().facts();
        assert!(native.debug_info);
        assert!(native.vector.vector_instructions);
        assert!(native.vector.scalar_lanes);
        assert!(native.vector.scalar_backend);
        assert_eq!(native.vector.declared_simd_bits, Some(128));
        assert_eq!(native.parallel.max_workers, MAX_PARALLEL_WORKERS);
        assert_eq!(native.parallel.dispatch, ParallelDispatch::Pthreads);
        assert!(native.parallel.context_supported);

        let v3 = TargetProfile::native()
            .with_cpu(CpuProfile::X86_64V3)
            .facts();
        assert_eq!(v3.vector.declared_simd_bits, Some(256));
        let native_cpu = TargetProfile::native().with_cpu(CpuProfile::Native).facts();
        assert_eq!(native_cpu.vector.declared_simd_bits, None);
        let wasm = TargetProfile::wasm().facts();
        assert!(!wasm.debug_info);
        assert!(!wasm.vector.scalar_backend);
        assert_eq!(wasm.vector.declared_simd_bits, None);
        assert_eq!(wasm.parallel.max_workers, 1);
        assert_eq!(wasm.parallel.dispatch, ParallelDispatch::WasmSequential);
        let simd = TargetProfile::wasm()
            .with_cpu(CpuProfile::WasmSimd128)
            .facts();
        assert_eq!(simd.vector.declared_simd_bits, Some(128));
    }

    #[test]
    fn opt_and_cpu_profiles_render_flags_and_validate() {
        let profile = TargetProfile::native()
            .with_opt(OptLevel::O2)
            .with_cpu(CpuProfile::X86_64V3);
        assert_eq!(profile.clang_flags(), ["-O2", "-march=x86-64-v3"]);
        assert_eq!(
            TargetProfile::native()
                .with_cpu(CpuProfile::Native)
                .clang_flags(),
            ["-O0", "-g", "-march=native"]
        );
        assert_eq!(
            TargetProfile::wasm()
                .with_cpu(CpuProfile::WasmSimd128)
                .clang_flags(),
            ["-O0", "-msimd128"]
        );
        assert!(profile.validate().is_ok());
        assert!(
            TargetProfile::native()
                .with_cpu(CpuProfile::WasmSimd128)
                .validate()
                .unwrap_err()
                .contains("requires `--target wasm32-unknown-unknown`")
        );
        assert!(
            TargetProfile::wasm()
                .with_cpu(CpuProfile::X86_64V3)
                .validate()
                .unwrap_err()
                .contains("wasm32 builds accept")
        );
        assert!(OptLevel::parse("3").is_ok());
        assert!(OptLevel::parse("s").is_ok());
        assert!(OptLevel::parse("fast").is_err());
        assert!(CpuProfile::parse("x86-64-v4").is_ok());
        assert!(CpuProfile::parse("bogus").is_err());
    }
}
