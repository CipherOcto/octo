//! Toolchain resolution and the Clang link step.
//!
//! Clang resolution order (fixed by docs/design.md):
//! 1. the `OCTO_CLANG` environment variable (an executable name or path),
//! 2. `clang-19` from `PATH`,
//! 3. a clear error. Never silently fall back to `clang`.
//!
//! Runtime archive resolution:
//! 1. `OCTO_RUNTIME` (path to a static archive) if set,
//! 2. otherwise the runtime staticlib embedded into this compiler binary at
//!    build time (compiled from `crates/runtime/src/lib.rs` by `build.rs`).
//!
//! The compiler also embeds a host-compatible runtime static archive compiled
//! from `crates/runtime/src/host.rs` (same `octo_*` C ABI, no panic handler
//! or `rust_eh_personality` shim). `octo runtime --host -o <path>` writes it
//! for Rust `std` hosts that link octo libraries (D022). Library builds emit
//! a static archive containing only the octo object; the runtime is linked
//! once by the host.
//!
//! Both the `.ll` file and an embedded runtime archive are written to unique
//! temporary files and removed after the Clang invocation.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::backend::{self, BackendKind};
use crate::target::{OptLevel, TargetKind, TargetProfile};

/// Runtime symbols exported to Rust shared libraries linked into an octo
/// executable. Kept in sync with `runtime_core.rs` and the IR declarations in
/// `llvm_ir::emit_declarations` (D025). Everything else in the executable is
/// hidden from the dynamic symbol table with a version script.
const RUNTIME_EXPORT_SYMBOLS: [&str; 10] = [
    "octo_abort",
    "octo_alloc",
    "octo_free",
    "octo_print",
    "octo_print_bool",
    "octo_print_int",
    "octo_runtime_finish",
    "octo_str_clone",
    "octo_str_concat",
    "octo_str_eq",
];

/// Canonical freestanding WebAssembly target triple (D029).
pub const WASM_TARGET_TRIPLE: &str = "wasm32-unknown-unknown";

/// Runtime C ABI symbols exported from a `wasm32-unknown-unknown` module so
/// JavaScript/Rust hosts can allocate/free `Str` buffers and run the leak
/// check. Kept in sync with `crates/runtime/src/wasm.rs` (D029).
const WASM_RUNTIME_EXPORT_SYMBOLS: [&str; 3] = ["octo_alloc", "octo_free", "octo_runtime_finish"];

/// Runtime staticlib built by `build.rs`.
const EMBEDDED_RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libocto_runtime.a"));
/// Freestanding wasm32 runtime object built by `build.rs` (zero imports).
const EMBEDDED_WASM_RUNTIME: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/octo_runtime_wasm.o"));
/// Host-compatible runtime archive built by `build.rs` (no panic handler).
const EMBEDDED_HOST_RUNTIME: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/libocto_runtime_host.a"));

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Resolve the Clang executable and return `(command, version output)`.
fn resolve_clang_info() -> Result<(String, String), String> {
    let (command, source) = match std::env::var("OCTO_CLANG") {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Err(
                    "OCTO_CLANG is set but empty; set it to a clang-19 executable or unset it"
                        .to_string(),
                );
            }
            (trimmed.to_string(), "OCTO_CLANG")
        }
        Err(_) => ("clang-19".to_string(), "default"),
    };

    match Command::new(&command).arg("--version").output() {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).into_owned();
            let parsed = crate::llvm_version::parse_clang_version(&version).ok_or_else(|| {
                format!(
                    "cannot parse Clang version from `{command} --version`; \
                     octo needs clang-19 through clang-23 (set OCTO_CLANG)"
                )
            })?;
            crate::llvm_version::check_supported(parsed)?;
            crate::llvm_version::check_features(parsed, crate::llvm_version::REQUIRED_FEATURES)?;
            Ok((command, version))
        }
        Ok(output) => Err(format!(
            "clang from {source} (`{command}`) failed `--version` with status {}; \
             set OCTO_CLANG to a working clang-19",
            output.status
        )),
        Err(error) => Err(format!(
            "cannot run clang from {source} (`{command}`): {error}; \
             install clang-19 or set OCTO_CLANG"
        )),
    }
}

/// Resolve the Clang executable and verify it runs.
pub fn resolve_clang() -> Result<String, String> {
    resolve_clang_info().map(|(command, _)| command)
}

/// Resolve the archive tool (`$AR` or `ar`) and its version output.
fn resolve_ar_info() -> Result<(String, String), String> {
    let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
    let output = Command::new(&ar)
        .arg("--version")
        .output()
        .map_err(|error| format!("failed to run ar (`{ar}`): {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "ar (`{ar}`) failed `--version` with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        ));
    }
    Ok((ar, String::from_utf8_lossy(&output.stdout).into_owned()))
}

/// Format version for the native executable cache. Bump this whenever the
/// cache layout, compile flags, or key composition changes (D030).
const EXE_CACHE_FORMAT: &str = "octo-exe-cache-v1";

/// Format version for the opt-in owned x86-64 executable cache (D283).
const OWNED_EXE_CACHE_FORMAT: &str = "octo-owned-exe-cache-v1";

/// Format version for the opt-in owned x86-64 library archive cache (D309).
const OWNED_LIB_CACHE_FORMAT: &str = "octo-owned-lib-cache-v1";

/// Format versions for separate-compilation module artifacts under the owned
/// x86-64 backend (D380).
const OWNED_MODULE_OBJ_CACHE_FORMAT: &str = "octo-owned-module-obj-cache-v1";
const OWNED_MODULE_LIB_OBJ_CACHE_FORMAT: &str = "octo-owned-module-lib-obj-cache-v1";
const OWNED_MODULE_EXE_CACHE_FORMAT: &str = "octo-owned-module-exe-cache-v1";
const OWNED_MODULE_LIB_CACHE_FORMAT: &str = "octo-owned-module-lib-cache-v1";

/// Format version for the separate-compilation module object cache (D110).
const MODULE_OBJ_CACHE_FORMAT: &str = "octo-module-obj-cache-v1";

/// Format version for the separate-compilation module executable cache (D110).
const MODULE_EXE_CACHE_FORMAT: &str = "octo-module-exe-cache-v1";

/// Format version for the native static-library archive cache (D134).
const LIB_CACHE_FORMAT: &str = "octo-lib-cache-v1";

/// Format version for separate-compilation static-library module objects
/// (D219).
const MODULE_LIB_OBJ_CACHE_FORMAT: &str = "octo-module-lib-obj-cache-v1";

/// Format version for separate-compilation native static-library archives
/// (D219).
const MODULE_LIB_CACHE_FORMAT: &str = "octo-module-lib-cache-v1";

/// Format version for separate-compilation wasm library module objects
/// (D220).
const WASM_MODULE_OBJ_CACHE_FORMAT: &str = "octo-wasm-module-obj-cache-v1";

/// Format version for separate-compilation wasm library modules (D220).
const WASM_MODULE_LIB_CACHE_FORMAT: &str = "octo-wasm-module-lib-cache-v1";

/// Format version for the freestanding wasm library cache (D134).
const WASM_LIB_CACHE_FORMAT: &str = "octo-wasm-lib-cache-v1";

/// Resolve the executable cache root, or `None` when caching is disabled.
///
/// `OCTO_CACHE=0` (also `off`/`false`) disables caching; `OCTO_CACHE_DIR`
/// overrides the directory (an empty value is an error, like `OCTO_CLANG`);
/// otherwise `$XDG_CACHE_HOME/octo` or `$HOME/.cache/octo` is used. If no
/// directory can be resolved, caching is skipped.
fn exe_cache_root() -> Result<Option<PathBuf>, String> {
    if let Ok(value) = std::env::var("OCTO_CACHE") {
        let trimmed = value.trim();
        if trimmed == "0"
            || trimmed.eq_ignore_ascii_case("off")
            || trimmed.eq_ignore_ascii_case("false")
        {
            return Ok(None);
        }
    }
    if let Ok(value) = std::env::var("OCTO_CACHE_DIR") {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(
                "OCTO_CACHE_DIR is set but empty; set it to a directory or unset it".to_string(),
            );
        }
        return Ok(Some(PathBuf::from(trimmed)));
    }
    if let Ok(value) = std::env::var("XDG_CACHE_HOME") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(Some(PathBuf::from(trimmed).join("octo")));
        }
    }
    if let Ok(value) = std::env::var("HOME") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(Some(PathBuf::from(trimmed).join(".cache").join("octo")));
        }
    }
    Ok(None)
}

/// Shared cache root for repository cache artifacts (D473), honoring
/// `OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME` like executable caches.
pub(crate) fn cache_root() -> Result<Option<PathBuf>, String> {
    exe_cache_root()
}

/// Digest of the embedded runtime archive, computed once by `build.rs`.
const EMBEDDED_RUNTIME_DIGEST: &str = env!("OCTO_RUNTIME_DIGEST");

/// Digest of the embedded freestanding wasm32 runtime object, computed by
/// `build.rs` (D134).
const EMBEDDED_WASM_RUNTIME_DIGEST: &str = env!("OCTO_WASM_RUNTIME_DIGEST");

/// The compact runtime identity that participates in a native executable's
/// cache key: the build-time digest for the embedded runtime, or a content
/// digest of the external `OCTO_RUNTIME` archive when set. This avoids
/// hashing the multi-MB embedded archive on every cache lookup.
fn runtime_cache_identity() -> Result<Vec<u8>, String> {
    if let Ok(value) = std::env::var("OCTO_RUNTIME") {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(
                "OCTO_RUNTIME is set but empty; set it to libocto_runtime.a or unset it"
                    .to_string(),
            );
        }
        let path = PathBuf::from(trimmed);
        if !path.is_file() {
            return Err(format!(
                "OCTO_RUNTIME points to `{}`, which is not a file",
                path.display()
            ));
        }
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read OCTO_RUNTIME `{}`: {error}", path.display()))?;
        return Ok(cache_digest(&[b"external-runtime", bytes.as_slice()]).into_bytes());
    }
    Ok(EMBEDDED_RUNTIME_DIGEST.as_bytes().to_vec())
}

/// Deterministic 128-bit (two independent 64-bit SipHash passes) content
/// digest used only as a local cache filename, not as a security boundary.
fn cache_digest(parts: &[&[u8]]) -> String {
    fn pass(salt: &str, parts: &[&[u8]]) -> u64 {
        let mut hasher = DefaultHasher::new();
        salt.hash(&mut hasher);
        for part in parts {
            (part.len() as u64).hash(&mut hasher);
            hasher.write(part);
        }
        hasher.finish()
    }
    format!(
        "{:016x}{:016x}",
        pass("octo-exe-cache-a", parts),
        pass("octo-exe-cache-b", parts)
    )
}

fn module_object_cache_key(
    ir: &str,
    interface_identity: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        MODULE_OBJ_CACHE_FORMAT.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        interface_identity.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn module_library_object_cache_key(
    ir: &str,
    interface_identity: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        MODULE_LIB_OBJ_CACHE_FORMAT.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        interface_identity.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        b"-fPIC".to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn module_library_cache_key(
    modules: &[(String, String, String, String)],
    clang: &str,
    clang_version: &str,
    ar: &str,
    ar_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        MODULE_LIB_CACHE_FORMAT.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        ar.as_bytes().to_vec(),
        ar_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for (name, ir, identity, _) in modules {
        parts.push(name.as_bytes().to_vec());
        parts.push(
            module_library_object_cache_key(ir, identity, clang, clang_version, profile)
                .into_bytes(),
        );
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn wasm_module_object_cache_key(
    ir: &str,
    interface_identity: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        WASM_MODULE_OBJ_CACHE_FORMAT.as_bytes().to_vec(),
        WASM_TARGET_TRIPLE.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        interface_identity.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn wasm_module_library_cache_key(
    modules: &[(String, String, String, String)],
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        WASM_MODULE_LIB_CACHE_FORMAT.as_bytes().to_vec(),
        WASM_TARGET_TRIPLE.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        EMBEDDED_WASM_RUNTIME_DIGEST.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for symbol in WASM_RUNTIME_EXPORT_SYMBOLS {
        parts.push(symbol.as_bytes().to_vec());
    }
    for (name, ir, identity, _) in modules {
        parts.push(name.as_bytes().to_vec());
        parts.push(
            wasm_module_object_cache_key(ir, identity, clang, clang_version, profile).into_bytes(),
        );
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn module_exe_cache_key(
    modules: &[(String, String, String, String)],
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> Result<String, String> {
    let runtime = runtime_cache_identity()?;
    let mut parts: Vec<Vec<u8>> = vec![
        MODULE_EXE_CACHE_FORMAT.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        runtime,
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for (name, ir, identity, _) in modules {
        parts.push(name.as_bytes().to_vec());
        parts.push(ir.as_bytes().to_vec());
        parts.push(identity.as_bytes().to_vec());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    Ok(cache_digest(&refs))
}

fn library_cache_key(
    ir: &str,
    clang: &str,
    clang_version: &str,
    ar: &str,
    ar_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        LIB_CACHE_FORMAT.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        ar.as_bytes().to_vec(),
        ar_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn wasm_library_cache_key(
    ir: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        WASM_LIB_CACHE_FORMAT.as_bytes().to_vec(),
        WASM_TARGET_TRIPLE.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        EMBEDDED_WASM_RUNTIME_DIGEST.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for symbol in WASM_RUNTIME_EXPORT_SYMBOLS {
        parts.push(symbol.as_bytes().to_vec());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn exe_cache_key(
    ir: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> Result<String, String> {
    let runtime = runtime_cache_identity()?;
    let mut parts: Vec<Vec<u8>> = vec![
        EXE_CACHE_FORMAT.as_bytes().to_vec(),
        ir.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        runtime,
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    Ok(cache_digest(&refs))
}

fn owned_exe_cache_key(
    assembly: &str,
    clang: &str,
    clang_version: &str,
    runtime: &[u8],
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_EXE_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        assembly.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        runtime.to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn owned_library_cache_key(
    assembly: &str,
    clang: &str,
    clang_version: &str,
    ar: &str,
    ar_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_LIB_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        assembly.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        ar.as_bytes().to_vec(),
        ar_version.as_bytes().to_vec(),
        b"-fPIC".to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn owned_module_object_cache_key(
    assembly: &str,
    interface_identity: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_MODULE_OBJ_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        assembly.as_bytes().to_vec(),
        interface_identity.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn owned_module_library_object_cache_key(
    assembly: &str,
    interface_identity: &str,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_MODULE_LIB_OBJ_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        assembly.as_bytes().to_vec(),
        interface_identity.as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        b"-fPIC".to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn owned_module_exe_cache_key(
    modules: &[(String, String, String, String)],
    clang: &str,
    clang_version: &str,
    runtime: &[u8],
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_MODULE_EXE_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        runtime.to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for (name, assembly, identity, _) in modules {
        parts.push(name.as_bytes().to_vec());
        parts.push(assembly.as_bytes().to_vec());
        parts.push(identity.as_bytes().to_vec());
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn owned_module_library_cache_key(
    modules: &[(String, String, String, String)],
    clang: &str,
    clang_version: &str,
    ar: &str,
    ar_version: &str,
    profile: TargetProfile,
) -> String {
    let mut parts: Vec<Vec<u8>> = vec![
        OWNED_MODULE_LIB_CACHE_FORMAT.as_bytes().to_vec(),
        BackendKind::OwnedX86_64.identity().as_bytes().to_vec(),
        clang.as_bytes().to_vec(),
        clang_version.as_bytes().to_vec(),
        ar.as_bytes().to_vec(),
        ar_version.as_bytes().to_vec(),
    ];
    for flag in profile.clang_flags() {
        parts.push(flag.into_bytes());
    }
    for (name, assembly, identity, _) in modules {
        parts.push(name.as_bytes().to_vec());
        parts.push(
            owned_module_library_object_cache_key(
                assembly,
                identity,
                clang,
                clang_version,
                profile,
            )
            .into_bytes(),
        );
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    cache_digest(&refs)
}

fn require_target(profile: TargetProfile, expected: TargetKind, what: &str) -> Result<(), String> {
    if profile.target == expected {
        Ok(())
    } else {
        Err(format!(
            "internal error: {what} requires a {} target profile, found {}",
            expected.as_str(),
            profile.target.as_str()
        ))
    }
}

/// Return a cached native executable for `ir`, compiling it on a cache miss.
///
/// Applies only to native executables built without `--link` (linked
/// interop builds always link fresh). Returns `Ok(None)` when caching is
/// disabled, and `Err` when the cache directory or compiler cannot be
/// resolved. Cache entries are content-addressed by the textual IR, the
/// build-time runtime digest (or a content digest of an external
/// `OCTO_RUNTIME` archive), Clang path/version, and compile flags, and are
/// stored atomically under the cache root (D030).
pub fn cached_exe(ir: &str) -> Result<Option<PathBuf>, String> {
    cached_exe_with_profile(ir, TargetProfile::native())
}

/// Like [`cached_exe`] with an explicit D112 target/optimization profile.
/// Compile flags participate in the cache key, so profiles are isolated.
pub fn cached_exe_with_profile(
    ir: &str,
    profile: TargetProfile,
) -> Result<Option<PathBuf>, String> {
    require_target(profile, TargetKind::Native, "native executable cache")?;
    profile.validate()?;
    let Some(root) = exe_cache_root()? else {
        return Ok(None);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let key = exe_cache_key(ir, &clang, &clang_version, profile)?;
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create executable cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("exe-{key}"));
    if target.is_file() {
        return Ok(Some(target));
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_ll_to_exe_with_links_uncached(ir, &temporary, &[], profile) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => Ok(Some(target)),
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(Some(target))
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "cannot store cached executable `{}`: {error}",
                target.display()
            ))
        }
    }
}

/// Emit `ir` to a temporary `.ll` file, compile and link it with the runtime
/// archive into `output` using the resolved Clang.
pub fn compile_ll_to_exe(ir: &str, output: &Path) -> Result<(), String> {
    compile_ll_to_exe_with_links(ir, output, &[])
}

/// Read the explicit `OCTO_BACKEND` opt-in selection from the environment
/// (D259/D276/D283). Unset selects the LLVM default; invalid, empty, or
/// non-UTF-8 values are explicit errors with no fallback.
pub fn backend_from_env() -> Result<BackendKind, String> {
    match std::env::var(backend::BACKEND_ENV) {
        Ok(value) => backend::parse_backend(Some(&value)),
        Err(std::env::VarError::NotPresent) => backend::parse_backend(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!(
            "{} is not valid UTF-8; use `llvm` or `owned`",
            backend::BACKEND_ENV
        )),
    }
}

/// Return a cached opt-in owned x86-64 executable for `assembly`, assembling
/// and linking on a cache miss (D283). The cache key is tagged with the owned
/// backend identity and isolated from the LLVM executable cache; returns
/// `Ok(None)` when caching is disabled.
pub fn cached_owned_exe_with_profile(
    assembly: &str,
    profile: TargetProfile,
) -> Result<Option<PathBuf>, String> {
    require_target(profile, TargetKind::Native, "owned native executable cache")?;
    profile.validate()?;
    let Some(root) = exe_cache_root()? else {
        return Ok(None);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let runtime = runtime_cache_identity()?;
    let key = owned_exe_cache_key(assembly, &clang, &clang_version, &runtime, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create executable cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("exe-{key}"));
    if target.is_file() {
        return Ok(Some(target));
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_asm_to_exe_with_profile(assembly, &temporary, profile) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => Ok(Some(target)),
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(Some(target))
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "cannot store cached executable `{}`: {error}",
                target.display()
            ))
        }
    }
}

/// Assemble owned textual assembly and install the resulting executable at
/// `output`, reusing the backend-tagged owned executable cache when enabled
/// (D283/D378).
pub fn compile_owned_asm_to_exe_with_profile(
    assembly: &str,
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned native executable")?;
    profile.validate()?;
    if let Some(cached) = cached_owned_exe_with_profile(assembly, profile)? {
        return install_cached_exe(&cached, output);
    }
    compile_asm_to_exe_with_profile(assembly, output, profile)
}

/// Assemble owned textual assembly into a native static archive at `output`
/// (`octo build --library` under `OCTO_BACKEND=owned`, D309). The archive
/// contains only the owned object (`octo.o`) with local octo internals and
/// global `export "C"` wrappers; the host links the runtime archive once.
/// Caches archives as backend-tagged `lib-<digest>` entries when enabled.
pub fn compile_owned_asm_to_library_with_profile(
    assembly: &str,
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned native library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
        return compile_owned_asm_to_library_at(assembly, output, &clang, &ar, profile);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let (ar, ar_version) = resolve_ar_info()?;
    let key = owned_library_cache_key(assembly, &clang, &clang_version, &ar, &ar_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("lib-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "archive");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-lib-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_owned_asm_to_library_at(assembly, &temporary, &clang, &ar, profile)
    {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached library archive `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "archive")
}

fn compile_owned_asm_to_library_at(
    assembly: &str,
    output: &Path,
    clang: &str,
    ar: &str,
    profile: TargetProfile,
) -> Result<(), String> {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("octo-owned-lib-{}-{counter}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| {
        format!(
            "cannot create temporary directory `{}`: {error}",
            dir.display()
        )
    })?;
    let asm_path = dir.join("octo.s");
    let obj_path = dir.join("octo.o");
    let archive_path = dir.join("libocto.a");
    let result = (|| -> Result<(), String> {
        std::fs::write(&asm_path, assembly).map_err(|error| {
            format!(
                "cannot write temporary assembly `{}`: {error}",
                asm_path.display()
            )
        })?;
        let mut command = Command::new(clang);
        command
            .args(profile.clang_flags())
            .args(["-fPIC", "-c"])
            .arg(&asm_path)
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
        let process = Command::new(ar)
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

/// Assemble owned textual assembly with the resolved external Clang and link
/// it with the runtime archive into `output` (D276/D277). This is the
/// external-assembler/linker path for the S3 owned x86-64 slice; it does not
/// change the default LLVM pipeline and performs no caching.
pub fn compile_asm_to_exe(assembly: &str, output: &Path) -> Result<(), String> {
    compile_asm_to_exe_with_profile(assembly, output, TargetProfile::native())
}

/// Like [`compile_asm_to_exe`] with an explicit native profile (D378). The
/// profile's Clang flags are forwarded to the external assembler/linker;
/// owned code generation itself remains baseline x86-64.
pub fn compile_asm_to_exe_with_profile(
    assembly: &str,
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned native executable")?;
    profile.validate()?;
    let clang = resolve_clang()?;
    let runtime = resolve_runtime()?;
    let asm_path = temp_path("s");
    let result = (|| -> Result<(), String> {
        std::fs::write(&asm_path, assembly).map_err(|error| {
            format!(
                "cannot write temporary assembly `{}`: {error}",
                asm_path.display()
            )
        })?;
        let mut command = Command::new(&clang);
        command
            .args(profile.clang_flags())
            .arg(&asm_path)
            .arg(runtime.path())
            .arg("-lpthread")
            .arg("-o")
            .arg(output);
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
    let _ = std::fs::remove_file(&asm_path);
    runtime.cleanup();
    result
}

/// Assemble owned textual assembly and link `--link` libraries into `output`
/// (D310). Mirrors the LLVM linked-build rules: canonicalized link paths,
/// shared-library rpaths, and a runtime-ABI-only dynamic export list when a
/// shared library may call back into `octo_*`. Linked builds bypass the owned
/// executable cache.
pub fn compile_asm_to_exe_with_links(
    assembly: &str,
    output: &Path,
    links: &[PathBuf],
) -> Result<(), String> {
    compile_asm_to_exe_with_links_profile(assembly, output, links, TargetProfile::native())
}

/// Like [`compile_asm_to_exe_with_links`] with an explicit native profile
/// (D378), forwarding the profile's Clang flags to the linker driver.
pub fn compile_asm_to_exe_with_links_profile(
    assembly: &str,
    output: &Path,
    links: &[PathBuf],
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(
        profile,
        TargetKind::Native,
        "owned linked native executable",
    )?;
    profile.validate()?;
    let resolved_links = resolve_link_libraries(links)?;
    let has_shared = resolved_links.iter().any(|path| is_shared_library(path));
    let clang = resolve_clang()?;
    let runtime = resolve_runtime()?;
    let asm_path = temp_path("s");
    let exports_path = has_shared.then(|| temp_path("map"));
    let result = (|| -> Result<(), String> {
        std::fs::write(&asm_path, assembly).map_err(|error| {
            format!(
                "cannot write temporary assembly `{}`: {error}",
                asm_path.display()
            )
        })?;
        let mut command = Command::new(&clang);
        command.args(profile.clang_flags()).arg(&asm_path);
        if let Some(exports_path) = &exports_path {
            std::fs::write(exports_path, runtime_export_script()).map_err(|error| {
                format!(
                    "cannot write temporary export script `{}`: {error}",
                    exports_path.display()
                )
            })?;
            command
                .arg("-Wl,--export-dynamic")
                .arg(format!("-Wl,--version-script={}", exports_path.display()));
        }
        append_link_libraries(&mut command, &resolved_links);
        command
            .arg(runtime.path())
            .arg("-lpthread")
            .arg("-o")
            .arg(output);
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
    let _ = std::fs::remove_file(&asm_path);
    if let Some(exports_path) = exports_path {
        let _ = std::fs::remove_file(exports_path);
    }
    runtime.cleanup();
    result
}

/// Like [`compile_ll_to_exe`], also linking user static archives or shared
/// libraries. This is the Rust-interop link path: the octo object comes
/// first, user libraries next, and the runtime last so an archive may
/// reference `octo_alloc`/`octo_free`/`octo_abort`.
///
/// Shared libraries (`.so`, e.g. a Rust `cdylib`) may call back into runtime
/// symbols, so the executable exports exactly the octo runtime C ABI (D025)
/// through a generated version script: `--export-dynamic` alone would also
/// expose octo internals (`octo_fn_*`, drop/clone helpers),
/// `rust_eh_personality`, and `core` symbols process-wide. Each shared library
/// also gets an rpath for its directory. Link paths are canonicalized so the
/// resulting executable does not depend on the link-time working directory.
///
/// Native builds without `--link` go through the warm executable cache
/// (`cached_exe`, D030); linked builds always compile and link fresh. On a
/// cache hit the stored executable is copied to `output`.
pub fn compile_ll_to_exe_with_links(
    ir: &str,
    output: &Path,
    links: &[PathBuf],
) -> Result<(), String> {
    compile_ll_to_exe_with_links_profile(ir, output, links, TargetProfile::native())
}

/// Like [`compile_ll_to_exe_with_links`] with an explicit D112 profile.
pub fn compile_ll_to_exe_with_links_profile(
    ir: &str,
    output: &Path,
    links: &[PathBuf],
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "native executable")?;
    profile.validate()?;
    if links.is_empty()
        && let Some(cached) = cached_exe_with_profile(ir, profile)?
    {
        return install_cached_exe(&cached, output);
    }
    compile_ll_to_exe_with_links_uncached(ir, output, links, profile)
}

fn install_cached_exe(cached: &Path, output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err(format!(
            "output directory `{}` does not exist",
            parent.display()
        ));
    }
    if cached != output {
        std::fs::copy(cached, output)
            .map_err(|error| format!("cannot write executable `{}`: {error}", output.display()))?;
    }
    Ok(())
}

/// Return a cached separate-compilation executable for `modules`, compiling
/// module objects and linking on a cache miss (D110).
///
/// Each module's textual IR is compiled to a cached `obj-<digest>` object;
/// the executable is cached as `exe-<digest>` keyed by the ordered module
/// names/IR/semantic identities, Clang path/version, runtime identity, and
/// compile flags. A changed entry module reuses unchanged imported-module
/// objects. Returns `Ok(None)` when caching is disabled.
pub fn cached_module_exe(
    modules: &[(String, String, String, String)],
) -> Result<Option<PathBuf>, String> {
    cached_module_exe_with_profile(modules, TargetProfile::native())
}

/// Like [`cached_module_exe`] with an explicit D112 profile.
pub fn cached_module_exe_with_profile(
    modules: &[(String, String, String, String)],
    profile: TargetProfile,
) -> Result<Option<PathBuf>, String> {
    require_target(profile, TargetKind::Native, "module executable cache")?;
    profile.validate()?;
    let Some(root) = exe_cache_root()? else {
        return Ok(None);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let key = module_exe_cache_key(modules, &clang, &clang_version, profile)?;
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create executable cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("exe-{key}"));
    if target.is_file() {
        return Ok(Some(target));
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_modules_to_exe_at(
        modules,
        &temporary,
        &[],
        Some(&root),
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::Llvm,
    ) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => Ok(Some(target)),
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(Some(target))
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "cannot store cached executable `{}`: {error}",
                target.display()
            ))
        }
    }
}

/// Compile separate module IR to objects and link them with the runtime into
/// a native executable. `--link` builds bypass the executable and object
/// caches (D030/D110).
pub fn compile_modules_to_exe_with_links(
    modules: &[(String, String, String, String)],
    output: &Path,
    links: &[PathBuf],
) -> Result<(), String> {
    compile_modules_to_exe_with_links_profile(modules, output, links, TargetProfile::native())
}

/// Like [`compile_modules_to_exe_with_links`] with an explicit D112 profile.
pub fn compile_modules_to_exe_with_links_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    links: &[PathBuf],
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(
        profile,
        TargetKind::Native,
        "native multi-module executable",
    )?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    if links.is_empty()
        && let Some(cached) = cached_module_exe_with_profile(modules, profile)?
    {
        return install_cached_exe(&cached, output);
    }
    let (clang, clang_version) = resolve_clang_info()?;
    compile_modules_to_exe_at(
        modules,
        output,
        links,
        None,
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::Llvm,
    )
}

#[derive(Clone, Copy)]
enum ModuleObjectKind {
    Executable,
    Library,
    WasmLibrary,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModuleLanguage {
    Llvm,
    OwnedAsm,
}

struct ModuleObjects {
    paths: Vec<PathBuf>,
    temporary: Vec<PathBuf>,
}

impl ModuleObjects {
    fn cleanup(&self) {
        for path in &self.temporary {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn compile_modules_to_exe_at(
    modules: &[(String, String, String, String)],
    output: &Path,
    links: &[PathBuf],
    cache_root: Option<&Path>,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
    language: ModuleLanguage,
) -> Result<(), String> {
    let objects = build_module_objects(
        ModuleObjectKind::Executable,
        language,
        modules,
        cache_root,
        clang,
        clang_version,
        profile,
    )?;
    let result = link_objects(&objects.paths, output, links, clang, profile);
    objects.cleanup();
    result
}

fn build_module_objects(
    kind: ModuleObjectKind,
    language: ModuleLanguage,
    modules: &[(String, String, String, String)],
    cache_root: Option<&Path>,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
) -> Result<ModuleObjects, String> {
    let mut objects = ModuleObjects {
        paths: Vec::with_capacity(modules.len()),
        temporary: Vec::new(),
    };
    let interfaces = collect_module_interfaces(modules)?;
    let pic = matches!(kind, ModuleObjectKind::Library);
    for (name, ir, identity, interface_text) in modules {
        let expected_artifact = module_interface_artifact_text(name, interface_text, &interfaces)?;
        if let Some(root) = cache_root {
            let key = match (kind, language) {
                (ModuleObjectKind::Executable, ModuleLanguage::Llvm) => {
                    module_object_cache_key(ir, identity, clang, clang_version, profile)
                }
                (ModuleObjectKind::Executable, ModuleLanguage::OwnedAsm) => {
                    owned_module_object_cache_key(ir, identity, clang, clang_version, profile)
                }
                (ModuleObjectKind::Library, ModuleLanguage::Llvm) => {
                    module_library_object_cache_key(ir, identity, clang, clang_version, profile)
                }
                (ModuleObjectKind::Library, ModuleLanguage::OwnedAsm) => {
                    owned_module_library_object_cache_key(
                        ir,
                        identity,
                        clang,
                        clang_version,
                        profile,
                    )
                }
                (ModuleObjectKind::WasmLibrary, _) => {
                    wasm_module_object_cache_key(ir, identity, clang, clang_version, profile)
                }
            };
            let prefix = match (kind, language) {
                (ModuleObjectKind::Executable, ModuleLanguage::Llvm) => "obj-",
                (ModuleObjectKind::Executable, ModuleLanguage::OwnedAsm) => "oobj-",
                (ModuleObjectKind::Library, ModuleLanguage::Llvm) => "lobj-",
                (ModuleObjectKind::Library, ModuleLanguage::OwnedAsm) => "olobj-",
                (ModuleObjectKind::WasmLibrary, _) => "wobj-",
            };
            let target = root.join(format!("{prefix}{key}"));
            let interface_artifact = root.join(format!("iface-{key}"));
            if target.is_file()
                && module_interface_artifact_matches(
                    &interface_artifact,
                    expected_artifact.as_deref().unwrap_or(interface_text),
                )
            {
                objects.paths.push(target);
                continue;
            }
            let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let temporary = root.join(format!(".tmp-obj-{}-{key}-{counter}", std::process::id()));
            let compiled = match (kind, language) {
                (ModuleObjectKind::WasmLibrary, _) => {
                    compile_wasm_module_object(ir, clang, &temporary, profile)
                }
                (_, ModuleLanguage::OwnedAsm) => {
                    compile_asm_to_object(ir, clang, &temporary, profile, pic)
                }
                _ => compile_ll_to_object(ir, clang, &temporary, profile, pic),
            };
            if let Err(error) = compiled {
                let _ = std::fs::remove_file(&temporary);
                objects.cleanup();
                return Err(format!("module `{name}`: {error}"));
            }
            let object_ok = match std::fs::rename(&temporary, &target) {
                Ok(()) => true,
                Err(_) if target.is_file() => {
                    let _ = std::fs::remove_file(&temporary);
                    true
                }
                Err(error) => {
                    let _ = std::fs::remove_file(&temporary);
                    objects.cleanup();
                    return Err(format!(
                        "cannot store cached module object `{}`: {error}",
                        target.display()
                    ));
                }
            };
            if object_ok {
                if let Err(error) = write_module_interface_artifact(
                    &interface_artifact,
                    expected_artifact.as_deref().unwrap_or(interface_text),
                    &key,
                ) {
                    objects.cleanup();
                    return Err(error);
                }
                objects.paths.push(target);
            }
        } else {
            let temporary = temp_path("o");
            let compiled = match (kind, language) {
                (ModuleObjectKind::WasmLibrary, _) => {
                    compile_wasm_module_object(ir, clang, &temporary, profile)
                }
                (_, ModuleLanguage::OwnedAsm) => {
                    compile_asm_to_object(ir, clang, &temporary, profile, pic)
                }
                _ => compile_ll_to_object(ir, clang, &temporary, profile, pic),
            };
            if let Err(error) = compiled {
                let _ = std::fs::remove_file(&temporary);
                objects.cleanup();
                return Err(format!("module `{name}`: {error}"));
            }
            objects.paths.push(temporary.clone());
            objects.temporary.push(temporary);
        }
    }
    Ok(objects)
}

fn collect_module_interfaces(
    modules: &[(String, String, String, String)],
) -> Result<Vec<crate::interface::ModuleInterface>, String> {
    let mut interfaces = Vec::new();
    for (name, _, _, text) in modules {
        if text.is_empty() {
            continue;
        }
        let interface = crate::interface::ModuleInterface::parse(text)
            .map_err(|error| format!("module `{name}` interface: {error}"))?;
        interfaces.push(interface);
    }
    Ok(interfaces)
}

/// Expected persisted interface artifact text for a module (D395): a canonical
/// [`crate::interface::InterfaceArtifact`] carrying the rendered interface, its
/// ordered imported-interface closure trace, and an authenticating digest.
/// Modules without a canonical interface text keep the legacy raw-interface
/// artifact path.
fn module_interface_artifact_text(
    name: &str,
    interface_text: &str,
    interfaces: &[crate::interface::ModuleInterface],
) -> Result<Option<String>, String> {
    if interface_text.is_empty() {
        return Ok(None);
    }
    let interface = interfaces
        .iter()
        .find(|interface| interface.module == name)
        .ok_or_else(|| format!("module `{name}` has no parsed interface"))?;
    let trace = crate::interface::dependency_trace(interfaces, name)
        .map_err(|error| format!("module `{name}`: {error}"))?;
    let artifact = crate::interface::InterfaceArtifact::new(interface.clone(), trace)
        .map_err(|error| format!("module `{name}` interface artifact: {error}"))?;
    Ok(Some(artifact.render()))
}

fn module_interface_artifact_matches(path: &Path, expected: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    if text != expected {
        return false;
    }
    if expected.starts_with(crate::interface::INTERFACE_ARTIFACT_FORMAT) {
        matches!(
            crate::interface::InterfaceArtifact::parse(&text),
            Ok(artifact) if artifact.render() == expected
        )
    } else {
        matches!(
            crate::interface::ModuleInterface::parse(&text),
            Ok(interface) if interface.render() == expected
        )
    }
}

fn write_module_interface_artifact(path: &Path, text: &str, key: &str) -> Result<(), String> {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary =
        path.with_file_name(format!(".tmp-iface-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = std::fs::write(&temporary, text) {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!(
            "cannot write cached module interface `{}`: {error}",
            temporary.display()
        ));
    }
    match std::fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(_) if path.is_file() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(())
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "cannot store cached module interface `{}`: {error}",
                path.display()
            ))
        }
    }
}

fn compile_asm_to_object(
    assembly: &str,
    clang: &str,
    object: &Path,
    profile: TargetProfile,
    pic: bool,
) -> Result<(), String> {
    let asm_path = temp_path("s");
    let result = (|| -> Result<(), String> {
        std::fs::write(&asm_path, assembly).map_err(|error| {
            format!(
                "cannot write temporary assembly `{}`: {error}",
                asm_path.display()
            )
        })?;
        let mut command = Command::new(clang);
        command.args(profile.clang_flags());
        if pic {
            command.arg("-fPIC");
        }
        command.arg("-c").arg(&asm_path).arg("-o").arg(object);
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
    let _ = std::fs::remove_file(&asm_path);
    if result.is_err() {
        let _ = std::fs::remove_file(object);
    }
    result
}

fn compile_ll_to_object(
    ir: &str,
    clang: &str,
    object: &Path,
    profile: TargetProfile,
    pic: bool,
) -> Result<(), String> {
    let ll_path = temp_path("ll");
    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;
        let mut command = Command::new(clang);
        command.args(profile.clang_flags());
        if pic {
            command.arg("-fPIC");
        }
        command.arg("-c").arg(&ll_path).arg("-o").arg(object);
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
    if result.is_err() {
        let _ = std::fs::remove_file(object);
    }
    result
}

fn compile_wasm_module_object(
    ir: &str,
    clang: &str,
    object: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    let ll_path = temp_path("ll");
    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;
        let mut command = Command::new(clang);
        command
            .arg(format!("--target={WASM_TARGET_TRIPLE}"))
            .args(profile.clang_flags())
            .arg("-c")
            .arg(&ll_path)
            .arg("-o")
            .arg(object);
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
    if result.is_err() {
        let _ = std::fs::remove_file(object);
    }
    result
}

fn link_objects(
    objects: &[PathBuf],
    output: &Path,
    links: &[PathBuf],
    clang: &str,
    profile: TargetProfile,
) -> Result<(), String> {
    let resolved_links = resolve_link_libraries(links)?;
    let has_shared = resolved_links.iter().any(|path| is_shared_library(path));
    let runtime = resolve_runtime()?;
    let exports_path = has_shared.then(|| temp_path("map"));

    let result = (|| -> Result<(), String> {
        let mut command = Command::new(clang);
        command.args(profile.clang_flags());
        for object in objects {
            command.arg(object);
        }
        if let Some(exports_path) = &exports_path {
            std::fs::write(exports_path, runtime_export_script()).map_err(|error| {
                format!(
                    "cannot write temporary export script `{}`: {error}",
                    exports_path.display()
                )
            })?;
            command
                .arg("-Wl,--export-dynamic")
                .arg(format!("-Wl,--version-script={}", exports_path.display()));
        }
        append_link_libraries(&mut command, &resolved_links);
        command
            .arg(runtime.path())
            .arg("-lpthread")
            .arg("-o")
            .arg(output);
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

    if let Some(exports_path) = exports_path {
        let _ = std::fs::remove_file(exports_path);
    }
    runtime.cleanup();
    result
}

fn resolve_link_libraries(links: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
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
    Ok(resolved_links)
}

fn append_link_libraries(command: &mut Command, resolved_links: &[PathBuf]) {
    for link in resolved_links {
        command.arg(link);
        if is_shared_library(link)
            && let Some(parent) = link.parent()
        {
            command.arg(format!("-Wl,-rpath,{}", parent.display()));
        }
    }
}

fn compile_ll_to_exe_with_links_uncached(
    ir: &str,
    output: &Path,
    links: &[PathBuf],
    profile: TargetProfile,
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
    let exports_path = has_shared.then(|| temp_path("map"));

    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;

        let mut command = Command::new(&clang);
        command.args(profile.clang_flags()).arg(&ll_path);
        if let Some(exports_path) = &exports_path {
            std::fs::write(exports_path, runtime_export_script()).map_err(|error| {
                format!(
                    "cannot write temporary export script `{}`: {error}",
                    exports_path.display()
                )
            })?;
            command
                .arg("-Wl,--export-dynamic")
                .arg(format!("-Wl,--version-script={}", exports_path.display()));
        }
        for link in &resolved_links {
            command.arg(link);
            if is_shared_library(link)
                && let Some(parent) = link.parent()
            {
                command.arg(format!("-Wl,-rpath,{}", parent.display()));
            }
        }
        command
            .arg(runtime.path())
            .arg("-lpthread")
            .arg("-o")
            .arg(output);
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
    if let Some(exports_path) = exports_path {
        let _ = std::fs::remove_file(exports_path);
    }
    runtime.cleanup();
    result
}

/// Write the host-compatible octo runtime archive to `output`.
///
/// A Rust `std` host links its octo library archive(s) first and this archive
/// last (for example `rustc host.rs -L native=<dir> -l static=libfoo -l
/// static=octo_runtime_host`), so `octo_alloc`/`octo_free`/`octo_abort`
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

/// Return a cached opt-in owned separate-compilation executable for `modules`,
/// assembling and linking each module object on a cache miss (D380). The cache
/// key is tagged with the owned backend identity and isolated from the LLVM
/// executable cache; returns `Ok(None)` when caching is disabled.
pub fn cached_owned_module_exe_with_profile(
    modules: &[(String, String, String, String)],
    profile: TargetProfile,
) -> Result<Option<PathBuf>, String> {
    require_target(profile, TargetKind::Native, "owned module executable cache")?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let Some(root) = exe_cache_root()? else {
        return Ok(None);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let runtime = runtime_cache_identity()?;
    let key = owned_module_exe_cache_key(modules, &clang, &clang_version, &runtime, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create executable cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("oexe-{key}"));
    if target.is_file() {
        return Ok(Some(target));
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_modules_to_exe_at(
        modules,
        &temporary,
        &[],
        Some(&root),
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::OwnedAsm,
    ) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => Ok(Some(target)),
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(Some(target))
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "cannot store cached executable `{}`: {error}",
                target.display()
            ))
        }
    }
}

/// Assemble owned separate-compilation module assembly and link the resulting
/// objects into a native executable at `output`, reusing the backend-tagged
/// owned module executable cache when enabled (D380).
pub fn compile_owned_modules_to_exe_with_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned multi-module executable")?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    if let Some(cached) = cached_owned_module_exe_with_profile(modules, profile)? {
        return install_cached_exe(&cached, output);
    }
    let (clang, clang_version) = resolve_clang_info()?;
    compile_modules_to_exe_at(
        modules,
        output,
        &[],
        None,
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::OwnedAsm,
    )
}

/// Compile separate module IR to a native executable at `output` without
/// consulting or populating the module executable cache (D397).
pub fn compile_modules_to_exe_uncached(
    modules: &[(String, String, String, String)],
    output: &Path,
) -> Result<(), String> {
    let profile = TargetProfile::native();
    require_target(
        profile,
        TargetKind::Native,
        "native multi-module executable",
    )?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let (clang, clang_version) = resolve_clang_info()?;
    compile_modules_to_exe_at(
        modules,
        output,
        &[],
        None,
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::Llvm,
    )
}

/// Like [`compile_modules_to_exe_uncached`] for owned x86-64 module assembly
/// with an explicit native profile (D397).
pub fn compile_owned_modules_to_exe_uncached(
    modules: &[(String, String, String, String)],
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned multi-module executable")?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let (clang, clang_version) = resolve_clang_info()?;
    compile_modules_to_exe_at(
        modules,
        output,
        &[],
        None,
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::OwnedAsm,
    )
}

/// Compile owned separate-compilation module assembly to objects and link
/// them with `--link` libraries and the runtime into `output` (D380). Linked
/// builds bypass the owned module executable and object caches.
pub fn compile_owned_modules_to_exe_with_links_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    links: &[PathBuf],
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(
        profile,
        TargetKind::Native,
        "owned multi-module linked executable",
    )?;
    profile.validate()?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    if links.is_empty()
        && let Some(cached) = cached_owned_module_exe_with_profile(modules, profile)?
    {
        return install_cached_exe(&cached, output);
    }
    let (clang, clang_version) = resolve_clang_info()?;
    compile_modules_to_exe_at(
        modules,
        output,
        links,
        None,
        &clang,
        &clang_version,
        profile,
        ModuleLanguage::OwnedAsm,
    )
}

/// Assemble owned separate-compilation library module assembly into a native
/// static archive at `output` (D380). Per-module `-fPIC` objects and the
/// archive are content-addressed cached under domains isolated from LLVM
/// module artifacts.
pub fn compile_owned_modules_to_library_with_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "owned module library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
        return compile_modules_to_library_at(
            modules,
            output,
            &clang,
            "",
            &ar,
            profile,
            None,
            ModuleLanguage::OwnedAsm,
        );
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let (ar, ar_version) = resolve_ar_info()?;
    let key =
        owned_module_library_cache_key(modules, &clang, &clang_version, &ar, &ar_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("olib-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "archive");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-lib-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_modules_to_library_at(
        modules,
        &temporary,
        &clang,
        &clang_version,
        &ar,
        profile,
        Some(&root),
        ModuleLanguage::OwnedAsm,
    ) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached library archive `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "archive")
}

/// Compile separate-compilation library IR modules to a native static archive
/// (D219). Per-module `-fPIC` objects and the archive are content-addressed
/// cached; cross-module calls resolve inside the archive while non-called
/// user functions and all helpers stay `internal`.
pub fn compile_modules_to_library_with_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "native module library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
        return compile_modules_to_library_at(
            modules,
            output,
            &clang,
            "",
            &ar,
            profile,
            None,
            ModuleLanguage::Llvm,
        );
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let (ar, ar_version) = resolve_ar_info()?;
    let key = module_library_cache_key(modules, &clang, &clang_version, &ar, &ar_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("lib-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "archive");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-lib-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_modules_to_library_at(
        modules,
        &temporary,
        &clang,
        &clang_version,
        &ar,
        profile,
        Some(&root),
        ModuleLanguage::Llvm,
    ) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached library archive `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "archive")
}

fn compile_modules_to_library_at(
    modules: &[(String, String, String, String)],
    output: &Path,
    clang: &str,
    clang_version: &str,
    ar: &str,
    profile: TargetProfile,
    cache_root: Option<&Path>,
    language: ModuleLanguage,
) -> Result<(), String> {
    let objects = build_module_objects(
        ModuleObjectKind::Library,
        language,
        modules,
        cache_root,
        clang,
        clang_version,
        profile,
    )?;
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("octo-module-lib-{}-{counter}", std::process::id()));
    let result = (|| -> Result<(), String> {
        std::fs::create_dir_all(&dir).map_err(|error| {
            format!(
                "cannot create temporary directory `{}`: {error}",
                dir.display()
            )
        })?;
        let mut members = Vec::with_capacity(objects.paths.len());
        for (index, object) in objects.paths.iter().enumerate() {
            let member = dir.join(format!("module-{index}.o"));
            std::fs::copy(object, &member).map_err(|error| {
                format!("cannot stage module object `{}`: {error}", member.display())
            })?;
            members.push(member);
        }
        let archive_path = dir.join("libocto.a");
        let mut command = Command::new(ar);
        command.arg("rcs").arg(&archive_path);
        for member in &members {
            command.arg(member);
        }
        let process = command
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
    objects.cleanup();
    result
}

/// Compile LLVM IR text into a static archive at `output` (`octo build
/// --library`).
///
/// The IR must be library-mode IR (no `@main`, octo-internal symbols marked
/// `internal`, only explicit `export "C"` wrappers global). The archive holds
/// only the octo object; the Rust host links the host-compatible runtime
/// archive once via [`write_host_runtime`] (D022).
pub fn compile_ll_to_library(ir: &str, output: &Path) -> Result<(), String> {
    compile_ll_to_library_with_profile(ir, output, TargetProfile::native())
}

/// Like [`compile_ll_to_library`] with an explicit D112 profile.
///
/// Native static-library archives are content-addressed cached as
/// `lib-<digest>` keyed by IR, Clang path/version, `ar` path/version, and
/// profile flags (D134); warm builds copy the cached archive to `output`.
pub fn compile_ll_to_library_with_profile(
    ir: &str,
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Native, "native library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        let ar = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());
        return compile_ll_to_library_at(ir, output, &clang, &ar, profile);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let (ar, ar_version) = resolve_ar_info()?;
    let key = library_cache_key(ir, &clang, &clang_version, &ar, &ar_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("lib-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "archive");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-lib-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_ll_to_library_at(ir, &temporary, &clang, &ar, profile) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached library archive `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "archive")
}

fn compile_ll_to_library_at(
    ir: &str,
    output: &Path,
    clang: &str,
    ar: &str,
    profile: TargetProfile,
) -> Result<(), String> {
    // Build inside a unique directory with deterministic member names so the
    // archive is reproducible and never embeds a temporary pid-based name.
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("octo-lib-{}-{counter}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| {
        format!(
            "cannot create temporary directory `{}`: {error}",
            dir.display()
        )
    })?;
    let ll_path = dir.join("octo.ll");
    let obj_path = dir.join("octo.o");
    let archive_path = dir.join("libocto.a");

    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;

        let mut command = Command::new(clang);
        command
            .args(profile.clang_flags())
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

        let process = Command::new(ar)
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

fn ensure_output_parent(output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err(format!(
            "output directory `{}` does not exist",
            parent.display()
        ));
    }
    Ok(())
}

fn install_cached_artifact(cached: &Path, output: &Path, what: &str) -> Result<(), String> {
    if cached != output {
        std::fs::copy(cached, output).map_err(|error| {
            let _ = std::fs::remove_file(output);
            format!("cannot write {what} to `{}`: {error}", output.display())
        })?;
    }
    Ok(())
}

/// Compile separate-compilation freestanding wasm32 library IR modules to one
/// zero-import wasm module (D220). Per-module objects cache as `wobj-<digest>`
/// with validated `iface-<key>` artifacts (D395: canonical artifact with
/// interface digest and ordered imported-interface closure trace); the linked
/// module caches as
/// `wasm-<digest>` keyed by ordered module-object keys, target/toolchain,
/// embedded runtime digest, profile flags, and runtime export symbols.
pub fn compile_modules_to_wasm_library_with_profile(
    modules: &[(String, String, String, String)],
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Wasm32, "wasm module library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    if modules.is_empty() {
        return Err("internal error: no modules to compile".to_string());
    }
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        return compile_modules_to_wasm_library_at(modules, output, &clang, "", profile, None);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let key = wasm_module_library_cache_key(modules, &clang, &clang_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create wasm library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("wasm-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "wasm module");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-wasm-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_modules_to_wasm_library_at(
        modules,
        &temporary,
        &clang,
        &clang_version,
        profile,
        Some(&root),
    ) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached wasm module `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "wasm module")
}

fn compile_modules_to_wasm_library_at(
    modules: &[(String, String, String, String)],
    output: &Path,
    clang: &str,
    clang_version: &str,
    profile: TargetProfile,
    cache_root: Option<&Path>,
) -> Result<(), String> {
    let objects = build_module_objects(
        ModuleObjectKind::WasmLibrary,
        ModuleLanguage::Llvm,
        modules,
        cache_root,
        clang,
        clang_version,
        profile,
    )?;
    let runtime_path = temp_path("o");
    let result = (|| -> Result<(), String> {
        std::fs::write(&runtime_path, EMBEDDED_WASM_RUNTIME).map_err(|error| {
            format!(
                "cannot write temporary wasm runtime `{}`: {error}",
                runtime_path.display()
            )
        })?;
        let mut link = Command::new(clang);
        link.arg(format!("--target={WASM_TARGET_TRIPLE}"))
            .arg("-O0")
            .arg("-nostdlib");
        for object in &objects.paths {
            link.arg(object);
        }
        link.arg(&runtime_path)
            .args(["-Wl,--no-entry", "-Wl,--export-memory"]);
        for symbol in WASM_RUNTIME_EXPORT_SYMBOLS {
            link.arg(format!("-Wl,--export={symbol}"));
        }
        link.arg("-o").arg(output);
        let process = link
            .output()
            .map_err(|error| format!("failed to run clang (`{clang}`): {error}"))?;
        if process.status.success() {
            Ok(())
        } else {
            let _ = std::fs::remove_file(output);
            Err(format!(
                "clang (`{clang}`) failed with status {}:\n{}",
                process.status,
                String::from_utf8_lossy(&process.stderr).trim_end()
            ))
        }
    })();
    let _ = std::fs::remove_file(&runtime_path);
    objects.cleanup();
    result
}

/// Compile library-mode LLVM IR text into a freestanding
/// `wasm32-unknown-unknown` WebAssembly module at `output` (D029).
///
/// The module has zero imports and exports:
/// - every `export "C"` function (via `"wasm-export-name"` and `@llvm.used`);
/// - `memory` (`--export-memory`);
/// - `octo_alloc`, `octo_free`, and `octo_runtime_finish` for host-side
///   buffer management and leak checking.
///
/// Clang 19 drives `wasm-ld` itself (`--target=wasm32-unknown-unknown`);
/// `-nostdlib` keeps libc out. Undefined symbols are errors, so a missing
/// runtime symbol or an unsupported extern fails at link time.
pub fn compile_ll_to_wasm_library(ir: &str, output: &Path) -> Result<(), String> {
    compile_ll_to_wasm_library_with_profile(ir, output, TargetProfile::wasm())
}

/// Like [`compile_ll_to_wasm_library`] with an explicit D112 profile.
///
/// Freestanding wasm libraries are content-addressed cached as
/// `wasm-<digest>` keyed by target triple, IR, Clang path/version, embedded
/// wasm runtime digest, profile flags, and runtime export symbols (D134);
/// warm builds copy the cached module to `output`.
pub fn compile_ll_to_wasm_library_with_profile(
    ir: &str,
    output: &Path,
    profile: TargetProfile,
) -> Result<(), String> {
    require_target(profile, TargetKind::Wasm32, "wasm library")?;
    profile.validate()?;
    ensure_output_parent(output)?;
    let Some(root) = exe_cache_root()? else {
        let clang = resolve_clang()?;
        return compile_ll_to_wasm_library_at(ir, output, &clang, profile);
    };
    let (clang, clang_version) = resolve_clang_info()?;
    let key = wasm_library_cache_key(ir, &clang, &clang_version, profile);
    std::fs::create_dir_all(&root).map_err(|error| {
        format!(
            "cannot create wasm library cache directory `{}`: {error}",
            root.display()
        )
    })?;
    let target = root.join(format!("wasm-{key}"));
    if target.is_file() {
        return install_cached_artifact(&target, output, "wasm module");
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".tmp-wasm-{}-{key}-{counter}", std::process::id()));
    if let Err(error) = compile_ll_to_wasm_library_at(ir, &temporary, &clang, profile) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    match std::fs::rename(&temporary, &target) {
        Ok(()) => {}
        Err(_) if target.is_file() => {
            let _ = std::fs::remove_file(&temporary);
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "cannot store cached wasm module `{}`: {error}",
                target.display()
            ));
        }
    }
    install_cached_artifact(&target, output, "wasm module")
}

fn compile_ll_to_wasm_library_at(
    ir: &str,
    output: &Path,
    clang: &str,
    profile: TargetProfile,
) -> Result<(), String> {
    let ll_path = temp_path("ll");
    let object_path = temp_path("o");
    let runtime_path = temp_path("o");

    let run_clang = |command: &mut Command| -> Result<(), String> {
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
    };
    let result = (|| -> Result<(), String> {
        std::fs::write(&ll_path, ir).map_err(|error| {
            format!("cannot write temporary IR `{}`: {error}", ll_path.display())
        })?;
        std::fs::write(&runtime_path, EMBEDDED_WASM_RUNTIME).map_err(|error| {
            format!(
                "cannot write temporary wasm runtime `{}`: {error}",
                runtime_path.display()
            )
        })?;

        if profile.opt == OptLevel::O0 {
            let mut command = Command::new(clang);
            command
                .arg(format!("--target={WASM_TARGET_TRIPLE}"))
                .args(profile.clang_flags())
                .arg("-nostdlib")
                .arg(&ll_path)
                .arg(&runtime_path)
                .args(["-Wl,--no-entry", "-Wl,--export-memory"]);
            for symbol in WASM_RUNTIME_EXPORT_SYMBOLS {
                command.arg(format!("-Wl,--export={symbol}"));
            }
            command.arg("-o").arg(output);
            return run_clang(&mut command);
        }

        // For optimized wasm builds, compile the IR to an object with the
        // selected profile and link it with `-O0`. Passing `-O2`/`-O3` to the
        // Clang link driver makes it invoke an external `wasm-opt` when one is
        // present on PATH (host quirk: an old Binaryen rejects `v128.const`),
        // while LLVM already performed the requested optimization above.
        let mut compile = Command::new(clang);
        compile
            .arg(format!("--target={WASM_TARGET_TRIPLE}"))
            .args(profile.clang_flags())
            .arg("-c")
            .arg(&ll_path)
            .arg("-o")
            .arg(&object_path);
        run_clang(&mut compile)?;

        let mut link = Command::new(clang);
        link.arg(format!("--target={WASM_TARGET_TRIPLE}"))
            .arg("-O0")
            .arg("-nostdlib")
            .arg(&object_path)
            .arg(&runtime_path)
            .args(["-Wl,--no-entry", "-Wl,--export-memory"]);
        for symbol in WASM_RUNTIME_EXPORT_SYMBOLS {
            link.arg(format!("-Wl,--export={symbol}"));
        }
        link.arg("-o").arg(output);
        run_clang(&mut link)
    })();

    let _ = std::fs::remove_file(&ll_path);
    let _ = std::fs::remove_file(&object_path);
    let _ = std::fs::remove_file(&runtime_path);
    result
}

fn runtime_export_script() -> String {
    let mut script = String::from("{\n  global:\n");
    for symbol in RUNTIME_EXPORT_SYMBOLS {
        script.push_str("    ");
        script.push_str(symbol);
        script.push_str(";\n");
    }
    script.push_str("  local:\n    *;\n};\n");
    script
}

enum RuntimeArchive {
    /// Path from `OCTO_RUNTIME`; owned by the user and never deleted.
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
    if let Ok(value) = std::env::var("OCTO_RUNTIME") {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(
                "OCTO_RUNTIME is set but empty; set it to libocto_runtime.a or unset it"
                    .to_string(),
            );
        }
        let path = PathBuf::from(trimmed);
        if path.is_file() {
            return Ok(RuntimeArchive::External(path));
        }
        return Err(format!(
            "OCTO_RUNTIME points to `{}`, which is not a file",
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
    std::env::temp_dir().join(format!("octo-{}-{counter}.{extension}", std::process::id()))
}

fn is_shared_library(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some("so")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_cache_key_is_backend_tagged_and_input_sensitive() {
        let profile = TargetProfile::native();
        let base = owned_exe_cache_key("asm", "clang-19", "19.1", b"runtime", profile);
        assert_eq!(
            base,
            owned_exe_cache_key("asm", "clang-19", "19.1", b"runtime", profile)
        );
        assert_ne!(
            base,
            owned_exe_cache_key("asm2", "clang-19", "19.1", b"runtime", profile)
        );
        assert_ne!(
            base,
            owned_exe_cache_key("asm", "clang-19", "19.1", b"runtime2", profile)
        );
        assert_ne!(
            base,
            owned_exe_cache_key("asm", "clang-19", "20.1", b"runtime", profile)
        );
        assert_ne!(
            base,
            owned_exe_cache_key(
                "asm",
                "clang-19",
                "19.1",
                b"runtime",
                profile.with_opt(OptLevel::O2)
            )
        );
        // The backend identity is part of the hashed key material: dropping it
        // must change the digest.
        let mut parts: Vec<Vec<u8>> = vec![
            OWNED_EXE_CACHE_FORMAT.as_bytes().to_vec(),
            b"asm".to_vec(),
            b"clang-19".to_vec(),
            b"19.1".to_vec(),
            b"runtime".to_vec(),
        ];
        for flag in profile.clang_flags() {
            parts.push(flag.into_bytes());
        }
        let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        assert_ne!(base, cache_digest(&refs));
    }

    #[test]
    fn owned_library_cache_key_is_backend_tagged_and_input_sensitive() {
        let profile = TargetProfile::native();
        let base = owned_library_cache_key("asm", "clang-19", "19.1", "ar", "GNU ar", profile);
        assert_eq!(
            base,
            owned_library_cache_key("asm", "clang-19", "19.1", "ar", "GNU ar", profile)
        );
        assert_ne!(
            base,
            owned_library_cache_key("asm2", "clang-19", "19.1", "ar", "GNU ar", profile)
        );
        assert_ne!(
            base,
            owned_library_cache_key("asm", "clang-19", "19.1", "ar2", "GNU ar", profile)
        );
        assert_ne!(
            base,
            owned_library_cache_key("asm", "clang-19", "19.1", "ar", "GNU ar2", profile)
        );
        let mut parts: Vec<Vec<u8>> = vec![
            OWNED_LIB_CACHE_FORMAT.as_bytes().to_vec(),
            b"asm".to_vec(),
            b"clang-19".to_vec(),
            b"19.1".to_vec(),
            b"ar".to_vec(),
            b"GNU ar".to_vec(),
            b"-fPIC".to_vec(),
        ];
        for flag in profile.clang_flags() {
            parts.push(flag.into_bytes());
        }
        let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        assert_ne!(base, cache_digest(&refs));
    }

    #[test]
    fn owned_module_cache_keys_are_backend_tagged_and_input_sensitive() {
        let profile = TargetProfile::native();
        let modules = vec![(
            "app".to_string(),
            "asm-a".to_string(),
            "id-a".to_string(),
            "iface-a".to_string(),
        )];
        let changed_assembly = vec![(
            "app".to_string(),
            "asm-b".to_string(),
            "id-a".to_string(),
            "iface-a".to_string(),
        )];
        let changed_identity = vec![(
            "app".to_string(),
            "asm-a".to_string(),
            "id-b".to_string(),
            "iface-a".to_string(),
        )];
        let changed_profile = profile.with_opt(OptLevel::O2);

        let object = owned_module_object_cache_key("asm-a", "id-a", "clang-19", "19.1", profile);
        assert_eq!(
            object,
            owned_module_object_cache_key("asm-a", "id-a", "clang-19", "19.1", profile)
        );
        assert_ne!(
            object,
            owned_module_object_cache_key("asm-b", "id-a", "clang-19", "19.1", profile)
        );
        assert_ne!(
            object,
            owned_module_object_cache_key("asm-a", "id-b", "clang-19", "19.1", profile)
        );
        assert_ne!(
            object,
            owned_module_object_cache_key("asm-a", "id-a", "clang-20", "19.1", profile)
        );
        assert_ne!(
            object,
            owned_module_object_cache_key("asm-a", "id-a", "clang-19", "20.1", profile)
        );
        assert_ne!(
            object,
            owned_module_object_cache_key("asm-a", "id-a", "clang-19", "19.1", changed_profile)
        );
        let library_object =
            owned_module_library_object_cache_key("asm-a", "id-a", "clang-19", "19.1", profile);
        assert_eq!(
            library_object,
            owned_module_library_object_cache_key("asm-a", "id-a", "clang-19", "19.1", profile)
        );
        assert_ne!(object, library_object);
        assert_ne!(
            library_object,
            owned_module_library_object_cache_key(
                "asm-a",
                "id-a",
                "clang-19",
                "19.1",
                changed_profile
            )
        );

        let exe = owned_module_exe_cache_key(&modules, "clang-19", "19.1", b"runtime", profile);
        assert_eq!(
            exe,
            owned_module_exe_cache_key(&modules, "clang-19", "19.1", b"runtime", profile)
        );
        assert_ne!(
            exe,
            owned_module_exe_cache_key(&changed_assembly, "clang-19", "19.1", b"runtime", profile)
        );
        assert_ne!(
            exe,
            owned_module_exe_cache_key(&changed_identity, "clang-19", "19.1", b"runtime", profile)
        );
        assert_ne!(
            exe,
            owned_module_exe_cache_key(&modules, "clang-19", "19.1", b"runtime2", profile)
        );
        assert_ne!(
            exe,
            owned_module_exe_cache_key(&modules, "clang-19", "19.1", b"runtime", changed_profile)
        );

        let library =
            owned_module_library_cache_key(&modules, "clang-19", "19.1", "ar", "GNU ar", profile);
        assert_eq!(
            library,
            owned_module_library_cache_key(&modules, "clang-19", "19.1", "ar", "GNU ar", profile)
        );
        assert_ne!(
            library,
            owned_module_library_cache_key(
                &changed_assembly,
                "clang-19",
                "19.1",
                "ar",
                "GNU ar",
                profile
            )
        );
        assert_ne!(
            library,
            owned_module_library_cache_key(
                &changed_identity,
                "clang-19",
                "19.1",
                "ar",
                "GNU ar",
                profile
            )
        );
        assert_ne!(
            library,
            owned_module_library_cache_key(&modules, "clang-19", "19.1", "ar2", "GNU ar", profile)
        );
        assert_ne!(
            library,
            owned_module_library_cache_key(&modules, "clang-19", "19.1", "ar", "GNU ar2", profile)
        );
        assert_ne!(
            library,
            owned_module_library_cache_key(
                &modules,
                "clang-19",
                "19.1",
                "ar",
                "GNU ar",
                changed_profile
            )
        );
    }
}
