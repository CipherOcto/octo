//! Toolchain resolution and the Clang link step.
//!
//! Clang resolution order (fixed by docs/design.md):
//! 1. the `SNAKE_CLANG` environment variable (an executable name or path),
//! 2. `clang-19` from `PATH`,
//! 3. a clear error. Never silently fall back to `clang`.
//!
//! Runtime archive resolution:
//! 1. `SNAKE_RUNTIME` (path to a static archive) if set,
//! 2. otherwise the runtime staticlib embedded into this compiler binary at
//!    build time (compiled from `crates/runtime/src/lib.rs` by `build.rs`).
//!
//! Both the `.ll` file and an embedded runtime archive are written to unique
//! temporary files and removed after the Clang invocation.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// Compile flags used in M0 development builds (see docs/design.md §5).
const CLANG_COMPILE_FLAGS: [&str; 2] = ["-O0", "-g"];

/// Runtime staticlib built by `build.rs`.
const EMBEDDED_RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libsnake_runtime.a"));

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Resolve the Clang executable and verify it runs.
pub fn resolve_clang() -> Result<String, String> {
    let (command, source) = match std::env::var("SNAKE_CLANG") {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Err(
                    "SNAKE_CLANG is set but empty; set it to a clang-19 executable or unset it"
                        .to_string(),
                );
            }
            (trimmed.to_string(), "SNAKE_CLANG")
        }
        Err(_) => ("clang-19".to_string(), "default"),
    };

    match Command::new(&command).arg("--version").output() {
        Ok(output) if output.status.success() => Ok(command),
        Ok(output) => Err(format!(
            "clang from {source} (`{command}`) failed `--version` with status {}; \
             set SNAKE_CLANG to a working clang-19",
            output.status
        )),
        Err(error) => Err(format!(
            "cannot run clang from {source} (`{command}`): {error}; \
             install clang-19 or set SNAKE_CLANG"
        )),
    }
}

/// Emit `ir` to a temporary `.ll` file, compile and link it with the runtime
/// archive into `output` using the resolved Clang.
pub fn compile_ll_to_exe(ir: &str, output: &Path) -> Result<(), String> {
    let clang = resolve_clang()?;
    let runtime = resolve_runtime()?;
    let ll_path = temp_path("ll");

    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;

        let process = Command::new(&clang)
            .args(CLANG_COMPILE_FLAGS)
            .arg(&ll_path)
            .arg(runtime.path())
            .arg("-o")
            .arg(output)
            .output()
            .map_err(|error| format!("failed to run clang (`{clang}`): {error}"))?;

        if process.status.success() {
            Ok(())
        } else {
            Err(format!(
                "clang (`{clang}`) failed with status {}:\n{}",
                process.status,
                String::from_utf8_lossy(&process.stderr).trim_end()
            ))
        }
    })();

    let _ = std::fs::remove_file(&ll_path);
    runtime.cleanup();
    result
}

enum RuntimeArchive {
    /// Path from `SNAKE_RUNTIME`; owned by the user and never deleted.
    External(PathBuf),
    /// Embedded archive written to a temporary file for this invocation.
    Temp(PathBuf),
}

impl RuntimeArchive {
    fn path(&self) -> &Path {
        match self {
            RuntimeArchive::External(path) | RuntimeArchive::Temp(path) => path,
        }
    }

    fn cleanup(self) {
        if let RuntimeArchive::Temp(path) = self {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn resolve_runtime() -> Result<RuntimeArchive, String> {
    if let Ok(value) = std::env::var("SNAKE_RUNTIME") {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(
                "SNAKE_RUNTIME is set but empty; set it to libsnake_runtime.a or unset it"
                    .to_string(),
            );
        }
        let path = PathBuf::from(trimmed);
        if path.is_file() {
            return Ok(RuntimeArchive::External(path));
        }
        return Err(format!(
            "SNAKE_RUNTIME points to `{}`, which is not a file",
            path.display()
        ));
    }

    let path = temp_path("a");
    std::fs::write(&path, EMBEDDED_RUNTIME).map_err(|error| {
        format!(
            "cannot write temporary runtime archive `{}`: {error}",
            path.display()
        )
    })?;
    Ok(RuntimeArchive::Temp(path))
}

fn temp_path(extension: &str) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "snake-{}-{counter}.{extension}",
        std::process::id()
    ))
}
