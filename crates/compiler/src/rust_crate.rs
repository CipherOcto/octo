//! Generate a native Rust crate for `export "Rust"` snake functions (D026/D027).
//!
//! The generated crate is a normal Rust library package: consumers add it as a
//! path dependency and call `pub fn` items with native Rust types (`i64`,
//! `bool`, `&str`). The public functions call `unsafe extern "Rust"` foreign
//! declarations bound to the snake archive's unmangled export symbols; no
//! `extern "C"` wrapper or `#[repr(C)]` shim is involved.
//!
//! The native Rust ABI is not a stable language ABI. This generator is pinned
//! to the measured profile: Rust 1.96.0, x86-64 Linux, `i64`/`bool`/`&str`
//! parameters and `i64`/`bool`/`()` returns (borrowed `Str` only; owned `Str`
//! returns stay on the C ABI). The generated files carry the package archive
//! `lib/<package>.a` and the host-compatible runtime archive, linked by a
//! generated `build.rs`.

use crate::hir::Ty;
use crate::mir;

/// Generated files for a native Rust crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustCrateFiles {
    pub package_name: String,
    pub cargo_toml: String,
    pub build_rs: String,
    pub lib_rs: String,
    /// Number of `export "Rust"` functions exposed in `lib_rs`.
    pub exported_functions: usize,
}

impl RustCrateFiles {
    /// Static archive file name expected under `<crate>/lib/`.
    pub fn archive_file_name(&self) -> String {
        format!("lib{}.a", self.package_name)
    }
}

/// Native ABI profile recorded in generated crates and docs.
pub const NATIVE_RUST_ABI_PROFILE: &str = "rust-1.96.0-x86_64-unknown-linux-gnu";

/// Derive a crate/package name from a snake source file stem.
///
/// Always prefixed with `snake_` and restricted to lowercase ASCII letters,
/// digits, and `_` so it cannot collide with common crates such as `std` and
/// is a valid Rust package name.
pub fn package_name(stem: &str) -> String {
    let mut sanitized = String::new();
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            sanitized.push(ch.to_ascii_lowercase());
        } else {
            sanitized.push('_');
        }
    }
    if sanitized.is_empty() {
        sanitized.push_str("library");
    }
    format!("snake_{sanitized}")
}

fn rust_param_type(ty: &Ty) -> Result<&'static str, String> {
    match ty {
        Ty::Int => Ok("i64"),
        Ty::Bool => Ok("bool"),
        Ty::Str => Ok("&str"),
        other => Err(format!(
            "type `{}` is not supported by the native Rust ABI",
            other.display()
        )),
    }
}

fn rust_ret_type(ty: &Ty) -> Result<&'static str, String> {
    match ty {
        Ty::None => Ok("()"),
        Ty::Int => Ok("i64"),
        Ty::Bool => Ok("bool"),
        Ty::Str => Err(
            "owned `Str` returns are not supported by the native Rust ABI; use `export \"C\"`"
                .to_string(),
        ),
        other => Err(format!(
            "type `{}` is not supported by the native Rust ABI",
            other.display()
        )),
    }
}

/// Build the generated crate files for all `export "Rust"` functions in
/// `program`. Returns an error when there are no such functions or when an
/// unsupported type slips past the resolver.
pub fn generate_rust_crate(program: &mir::Program, stem: &str) -> Result<RustCrateFiles, String> {
    let package_name = package_name(stem);
    let mut extern_decls = String::new();
    let mut wrappers = String::new();
    let mut exported_functions = 0usize;

    for function in &program.functions {
        if function.export_abi.as_deref() != Some("Rust") {
            continue;
        }
        exported_functions += 1;
        let mut params = Vec::new();
        let mut arg_names = Vec::new();
        let mut call_args = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            let rust_ty = rust_param_type(ty)?;
            let arg_name = format!("arg{index}");
            params.push(format!("{arg_name}: {rust_ty}"));
            arg_names.push(arg_name.clone());
            call_args.push(arg_name);
        }
        let ret_ty = rust_ret_type(&function.ret_ty)?;
        let raw_name = format!("__snake_{}", function.name);
        let params_text = params.join(", ");
        let call_args_text = call_args.join(", ");
        let ret_suffix = if ret_ty == "()" {
            String::new()
        } else {
            format!(" -> {ret_ty}")
        };
        extern_decls.push_str(&format!(
            "    #[link_name = \"{}\"]\n    fn {raw_name}({params_text}){ret_suffix};\n",
            function.name
        ));
        wrappers.push_str(&format!(
            "\n/// Calls the exported snake function `{name}` (`export \"Rust\"`).\n#[inline]\npub fn {name}({params_text}){ret_suffix} {{\n    // SAFETY: the linked snake archive provides `{name}` with the native Rust ABI profile `{profile}`.\n    unsafe {{ {raw_name}({call_args_text}) }}\n}}\n",
            name = function.name,
            profile = NATIVE_RUST_ABI_PROFILE,
        ));
    }

    if exported_functions == 0 {
        return Err(
            "no `export \"Rust\"` functions found; add `export \"Rust\" def ...` or use `build --library` for a raw archive"
                .to_string(),
        );
    }

    let cargo_toml = format!(
        "# Generated by `snake build --rust-crate` (D027).\n# Native Rust ABI profile: {profile}\n[package]\nname = \"{package_name}\"\nversion = \"0.0.1\"\nedition = \"2024\"\nrust-version = \"1.96\"\n\n[lib]\npath = \"src/lib.rs\"\n\n# Standalone package: do not join an enclosing workspace.\n[workspace]\n",
        profile = NATIVE_RUST_ABI_PROFILE,
        package_name = package_name,
    );
    let build_rs = format!(
        "// Generated by `snake build --rust-crate` (D027).\nfn main() {{\n    let manifest_dir = std::env::var(\"CARGO_MANIFEST_DIR\").expect(\"CARGO_MANIFEST_DIR\");\n    println!(\"cargo:rustc-link-search=native={{}}/lib\", manifest_dir);\n    println!(\"cargo:rustc-link-lib=static={package_name}\");\n    println!(\"cargo:rustc-link-lib=static=snake_runtime_host\");\n    println!(\"cargo:rerun-if-changed={{}}/lib/lib{package_name}.a\", manifest_dir);\n    println!(\"cargo:rerun-if-changed={{}}/lib/libsnake_runtime_host.a\", manifest_dir);\n}}\n",
        package_name = package_name,
    );
    let lib_rs = format!(
        "//! Native Rust bindings generated by `snake build --rust-crate` (D027).\n//!\n//! Native Rust ABI profile: `{profile}`. This crate exposes snake\n//! `export \"Rust\"` functions as ordinary Rust `pub fn` items over\n//! `extern \"Rust\"` declarations; it does not use the C ABI. Regenerate the\n//! crate after changing the snake exports.\n\n/// Native Rust ABI profile this crate was generated for.\npub const SNAKE_NATIVE_ABI: &str = \"{profile}\";\n\nunsafe extern \"Rust\" {{\n{extern_decls}}}\n{wrappers}",
        profile = NATIVE_RUST_ABI_PROFILE,
        extern_decls = extern_decls,
        wrappers = wrappers,
    );

    Ok(RustCrateFiles {
        package_name,
        cargo_toml,
        build_rs,
        lib_rs,
        exported_functions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_names_are_safe_rust_identifiers() {
        assert_eq!(package_name("lib-a"), "snake_lib_a");
        assert_eq!(package_name("std"), "snake_std");
        assert_eq!(package_name(""), "snake_library");
        assert_eq!(package_name("123"), "snake_123");
    }
}
