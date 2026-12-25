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
//! The compiler also embeds a host-compatible runtime static archive compiled
//! from `crates/runtime/src/host.rs` (same `snake_*` C ABI, no panic handler
//! or `rust_eh_personality` shim). `snake runtime --host -o <path>` writes it
//! for Rust `std` hosts that link snake libraries (D022). Library builds emit
//! a static archive containing only the snake object; the runtime is linked
//! once by the host.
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
/// Host-compatible runtime archive built by `build.rs` (no panic handler).
const EMBEDDED_HOST_RUNTIME: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/libsnake_runtime_host.a"));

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
    compile_ll_to_exe_with_links(ir, output, &[])
}

/// Like [`compile_ll_to_exe`], also linking user static archives or shared
/// libraries. This is the Rust-interop link path: the snake object comes
/// first, user libraries next, and the runtime last so an archive may
/// reference `snake_alloc`/`snake_free`/`snake_abort`.
///
/// Shared libraries (`.so`, e.g. a Rust `cdylib`) may call back into runtime
/// symbols, so the executable is linked with `--export-dynamic` and given an
/// rpath for each shared library's directory. Link paths are canonicalized so
/// the resulting executable does not depend on the link-time working directory.
pub fn compile_ll_to_exe_with_links(
    ir: &str,
    output: &Path,
    links: &[PathBuf],
) -> Result<(), String> {
    let mut resolved_links = Vec::with_capacity(links.len());
    for link in links {
        if !link.is_file() {
            return Err(format!(
                "link library `{}` does not exist or is not a file",
                link.display()
            ));
        }
        let absolute = std::fs::canonicalize(link).map_err(|error| {
            format!("cannot resolve link library `{}`: {error}", link.display())
        })?;
        resolved_links.push(absolute);
    }
    let has_shared = resolved_links.iter().any(|path| is_shared_library(path));
    let clang = resolve_clang()?;
    let runtime = resolve_runtime()?;
    let ll_path = temp_path("ll");

    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;

        let mut command = Command::new(&clang);
        command.args(CLANG_COMPILE_FLAGS).arg(&ll_path);
        if has_shared {
            command.arg("-Wl,--export-dynamic");
        }
        for link in &resolved_links {
            command.arg(link);
            if is_shared_library(link)
                && let Some(parent) = link.parent()
            {
                command.arg(format!("-Wl,-rpath,{}", parent.display()));
            }
        }
        command.arg(runtime.path()).arg("-o").arg(output);
        let process = command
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

/// Write the host-compatible snake runtime archive to `output`.
///
/// A Rust `std` host links its snake library archive(s) first and this archive
/// last (for example `rustc host.rs -L native=<dir> -l static=libfoo -l
/// static=snake_runtime_host`), so `snake_alloc`/`snake_free`/`snake_abort`
/// resolve to one copy without colliding with Rust's own panic/unwind
/// symbols.
pub fn write_host_runtime(output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err(format!(
            "output directory `{}` does not exist",
            parent.display()
        ));
    }
    std::fs::write(output, EMBEDDED_HOST_RUNTIME)
        .map_err(|error| format!("cannot write host runtime `{}`: {error}", output.display()))
}

/// Compile LLVM IR text into a static archive at `output` (`snake build
/// --library`).
///
/// The IR must be library-mode IR (no `@main`, snake-internal symbols marked
/// `internal`, only explicit `export "C"` wrappers global). The archive holds
/// only the snake object; the Rust host links the host-compatible runtime
/// archive once via [`write_host_runtime`] (D022).
pub fn compile_ll_to_library(ir: &str, output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err(format!(
            "output directory `{}` does not exist",
            parent.display()
        ));
    }
    let clang = resolve_clang()?;
    // Build inside a unique directory with deterministic member names so the
    // archive is reproducible and never embeds a temporary pid-based name.
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("snake-lib-{}-{counter}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| {
        format!(
            "cannot create temporary directory `{}`: {error}",
            dir.display()
        )
    })?;
    let ll_path = dir.join("snake.ll");
    let obj_path = dir.join("snake.o");
    let archive_path = dir.join("libsnake.a");

    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;

        let mut command = Command::new(&clang);
        command
            .args(CLANG_COMPILE_FLAGS)
            .args(["-fPIC", "-c"])
            .arg(&ll_path)
            .arg("-o")
            .arg(&obj_path);
        let process = command
            .output()
            .map_err(|error| format!("failed to run clang (`{clang}`): {error}"))?;
        if !process.status.success() {
            return Err(format!(
                "clang (`{clang}`) failed with status {}:\n{}",
                process.status,
                String::from_utf8_lossy(&process.stderr).trim_end()
            ));
        }

        let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
        let process = Command::new(&ar)
            .args(["rcs"])
            .arg(&archive_path)
            .arg(&obj_path)
            .output()
            .map_err(|error| format!("failed to run ar (`{ar}`): {error}"))?;
        if !process.status.success() {
            return Err(format!(
                "ar (`{ar}`) failed with status {}:\n{}",
                process.status,
                String::from_utf8_lossy(&process.stderr).trim_end()
            ));
        }
        std::fs::copy(&archive_path, output).map_err(|error| {
            let _ = std::fs::remove_file(output);
            format!("cannot write archive to `{}`: {error}", output.display())
        })?;
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&dir);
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

fn is_shared_library(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some("so")
}
