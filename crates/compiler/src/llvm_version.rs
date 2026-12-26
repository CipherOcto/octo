//! Clang/LLVM version parsing and the textual-IR feature gate (D107).
//!
//! The compiler emits modern textual LLVM IR and drives Clang externally.
//! Keep the supported version range and required IR features explicit here
//! rather than sprinkling version assumptions through the emitter.

use std::fmt;

/// A parsed Clang/LLVM version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LlvmVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl fmt::Display for LlvmVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Inclusive lower bound measured by the current Clang matrix.
pub const SUPPORTED_LOWER_BOUND: LlvmVersion = LlvmVersion {
    major: 19,
    minor: 0,
    patch: 0,
};

/// Exclusive upper bound measured by the current Clang matrix.
pub const SUPPORTED_UPPER_BOUND_EXCLUSIVE: LlvmVersion = LlvmVersion {
    major: 24,
    minor: 0,
    patch: 0,
};

/// Textual-IR/C feature required by the current emitter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feature {
    /// Opaque pointer syntax (`ptr` rather than typed pointers).
    OpaquePointers,
    /// `"wasm-export-name"` function attribute used by the wasm32 exporter.
    WasmExportNameAttribute,
    /// `@llvm.used = appending global ...` export anchor.
    LlvmUsedAppendingGlobal,
}

impl Feature {
    pub fn name(self) -> &'static str {
        match self {
            Feature::OpaquePointers => "opaque pointers",
            Feature::WasmExportNameAttribute => "wasm-export-name attribute",
            Feature::LlvmUsedAppendingGlobal => "llvm.used appending global",
        }
    }
}

/// Features required by every module emitted by this compiler.
pub const REQUIRED_FEATURES: &[Feature] = &[
    Feature::OpaquePointers,
    Feature::WasmExportNameAttribute,
    Feature::LlvmUsedAppendingGlobal,
];

/// Parse the version from `clang --version` output, e.g.
/// `Ubuntu clang version 19.1.7 (...)`.
pub fn parse_clang_version(output: &str) -> Option<LlvmVersion> {
    let marker = "clang version ";
    let start = output.find(marker)? + marker.len();
    let rest = output[start..].trim_start();
    let end = rest
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.'))
        .unwrap_or(rest.len());
    let mut parts = rest[..end].split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    let patch = match parts.next() {
        Some(value) => value.parse::<u32>().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(LlvmVersion {
        major,
        minor,
        patch,
    })
}

/// Check that `version` is inside the measured supported range.
pub fn check_supported(version: LlvmVersion) -> Result<(), String> {
    if version < SUPPORTED_LOWER_BOUND || version >= SUPPORTED_UPPER_BOUND_EXCLUSIVE {
        return Err(format!(
            "unsupported Clang/LLVM version {version}; snake supports {SUPPORTED_LOWER_BOUND} \
             up to {SUPPORTED_UPPER_BOUND_EXCLUSIVE} (exclusive). Use clang-19 through clang-23 \
             via SNAKE_CLANG, or update the LLVM feature gate with tests"
        ));
    }
    Ok(())
}

/// Return the features available for a supported version.
pub fn features_for(version: LlvmVersion) -> Result<Vec<Feature>, String> {
    check_supported(version)?;
    Ok(REQUIRED_FEATURES.to_vec())
}

/// Validate that `version` has every feature in `required`.
pub fn check_features(version: LlvmVersion, required: &[Feature]) -> Result<(), String> {
    let available = features_for(version)?;
    for feature in required {
        if !available.contains(feature) {
            return Err(format!(
                "Clang/LLVM {version} does not support required feature `{}`",
                feature.name()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_measured_clang_outputs() {
        assert_eq!(
            parse_clang_version(
                "Ubuntu clang version 19.1.7 (++20250114103238+cd708029e0b2-1~exp1~20250114103342.77)"
            ),
            Some(LlvmVersion {
                major: 19,
                minor: 1,
                patch: 7
            })
        );
        assert_eq!(
            parse_clang_version("Debian clang version 20.1.8 (++2025...)"),
            Some(LlvmVersion {
                major: 20,
                minor: 1,
                patch: 8
            })
        );
        assert_eq!(
            parse_clang_version("clang version 23.1.9 (https://llvm.org/...)"),
            Some(LlvmVersion {
                major: 23,
                minor: 1,
                patch: 9
            })
        );
        assert_eq!(
            parse_clang_version("Apple clang version 17.0.0 (clang-1700.0.13.3)"),
            Some(LlvmVersion {
                major: 17,
                minor: 0,
                patch: 0
            })
        );
    }

    #[test]
    fn rejects_unparseable_output() {
        assert_eq!(parse_clang_version(""), None);
        assert_eq!(parse_clang_version("clang version nonsense"), None);
        assert_eq!(parse_clang_version("clang version 19"), None);
        assert_eq!(
            parse_clang_version("clang version 19.1"),
            Some(LlvmVersion {
                major: 19,
                minor: 1,
                patch: 0,
            })
        );
        assert_eq!(parse_clang_version("clang version 19.1.2.3"), None);
    }

    #[test]
    fn gates_measured_matrix_and_rejects_outside_range() {
        for version in [
            LlvmVersion {
                major: 19,
                minor: 1,
                patch: 7,
            },
            LlvmVersion {
                major: 20,
                minor: 1,
                patch: 8,
            },
            LlvmVersion {
                major: 23,
                minor: 1,
                patch: 9,
            },
        ] {
            assert_eq!(check_supported(version), Ok(()));
            assert_eq!(check_features(version, REQUIRED_FEATURES), Ok(()));
        }
        assert!(
            check_supported(LlvmVersion {
                major: 18,
                minor: 1,
                patch: 8
            })
            .unwrap_err()
            .contains("unsupported Clang/LLVM version 18.1.8")
        );
        assert!(
            check_supported(LlvmVersion {
                major: 24,
                minor: 0,
                patch: 0
            })
            .is_err()
        );
    }
}
