//! Canonical module interface artifacts and deterministic fingerprints (D129).
//!
//! The interface is a target-independent summary of a source module's public
//! declarations (plus exported ABI entry points and extern declarations),
//! captured before monomorphization. Public contract signatures (`requires`/
//! `ensures` clause texts) participate in rendering and fingerprints (D215);
//! the CLI, separate compilation, and caches otherwise keep their existing
//! behavior. Canonical ordering and explicit version prefixes keep
//! fingerprints stable across filesystem/load order, comments, and private
//! body edits.

use std::collections::{BTreeMap, BTreeSet};

use crate::hir::{self, LocalKind};

/// Canonical interface format version (D129). Part of every fingerprint.
pub const INTERFACE_FORMAT: &str = "octo-module-interface-v6";

/// Prefix used for deterministic 128-bit interface fingerprints.
pub const FINGERPRINT_PREFIX: &str = "octo-iface-v6:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceParamMode {
    Value,
    Ref,
    MutRef,
}

impl InterfaceParamMode {
    pub fn as_str(self) -> &'static str {
        match self {
            InterfaceParamMode::Value => "value",
            InterfaceParamMode::Ref => "ref",
            InterfaceParamMode::MutRef => "mut ref",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceParam {
    pub name: String,
    pub mode: InterfaceParamMode,
    pub ty: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceField {
    pub name: String,
    pub ty: String,
    /// Declared with `pub` (D133 field visibility).
    pub visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceVariant {
    pub name: String,
    pub fields: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceTraitMethod {
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<InterfaceParam>,
    pub ret_ty: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterfaceItem {
    Struct {
        name: String,
        type_params: Vec<String>,
        fields: Vec<InterfaceField>,
    },
    Enum {
        name: String,
        type_params: Vec<String>,
        variants: Vec<InterfaceVariant>,
    },
    Function {
        name: String,
        visible: bool,
        symbol: String,
        export_abi: Option<String>,
        type_params: Vec<String>,
        params: Vec<InterfaceParam>,
        ret_ty: String,
        requires: Vec<String>,
        ensures: Vec<String>,
    },
    Method {
        owner: String,
        name: String,
        symbol: String,
        export_abi: Option<String>,
        type_params: Vec<String>,
        params: Vec<InterfaceParam>,
        ret_ty: String,
        requires: Vec<String>,
        ensures: Vec<String>,
    },
    AssociatedFunction {
        owner: String,
        name: String,
        symbol: String,
        export_abi: Option<String>,
        type_params: Vec<String>,
        params: Vec<InterfaceParam>,
        ret_ty: String,
        requires: Vec<String>,
        ensures: Vec<String>,
    },
    Constant {
        name: String,
        ty: String,
        value: String,
    },
    Extern {
        name: String,
        abi: String,
        params: Vec<String>,
        ret_ty: String,
    },
    Trait {
        name: String,
        methods: Vec<InterfaceTraitMethod>,
    },
    Impl {
        trait_name: String,
        type_name: String,
        type_params: Vec<String>,
    },
}

impl InterfaceItem {
    /// Stable canonical ordering key. Each kind/name pair is unique within an
    /// interface and validated before a fingerprint is emitted.
    pub fn sort_key(&self) -> String {
        match self {
            InterfaceItem::Struct { name, .. } => format!("1struct:{name}"),
            InterfaceItem::Enum { name, .. } => format!("2enum:{name}"),
            InterfaceItem::Function { name, .. } => format!("3function:{name}"),
            InterfaceItem::AssociatedFunction { owner, name, .. } => {
                format!("4associated:{owner}.{name}")
            }
            InterfaceItem::Method { owner, name, .. } => format!("5method:{owner}.{name}"),
            InterfaceItem::Constant { name, .. } => format!("6const:{name}"),
            InterfaceItem::Extern { name, .. } => format!("7extern:{name}"),
            InterfaceItem::Trait { name, .. } => format!("8trait:{name}"),
            InterfaceItem::Impl {
                trait_name,
                type_name,
                ..
            } => format!("9impl:{trait_name}:{type_name}"),
        }
    }

    pub fn render(&self) -> String {
        match self {
            InterfaceItem::Struct {
                name,
                type_params,
                fields,
            } => {
                let fields = fields
                    .iter()
                    .map(|field| {
                        let visibility = if field.visible { "pub " } else { "" };
                        format!("{visibility}{}: {}", field.name, field.ty)
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "pub struct {name}{} fields({fields})",
                    render_type_params(type_params)
                )
            }
            InterfaceItem::Enum {
                name,
                type_params,
                variants,
            } => {
                let variants = variants
                    .iter()
                    .map(|variant| {
                        if variant.fields.is_empty() {
                            variant.name.clone()
                        } else {
                            format!("{}({})", variant.name, variant.fields.join(", "))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "pub enum {name}{} variants({variants})",
                    render_type_params(type_params)
                )
            }
            InterfaceItem::Function {
                name,
                visible,
                symbol,
                export_abi,
                type_params,
                params,
                ret_ty,
                requires,
                ensures,
            } => {
                let visibility = if *visible { "pub " } else { "" };
                format!(
                    "{visibility}def {name}{}({}) -> {ret_ty} symbol {symbol}{}{}",
                    render_type_params(type_params),
                    render_params(params),
                    render_export(export_abi),
                    render_contracts(requires, ensures)
                )
            }
            InterfaceItem::Method {
                owner,
                name,
                symbol,
                export_abi,
                type_params,
                params,
                ret_ty,
                requires,
                ensures,
            } => format!(
                "pub def {owner}.{name}{}({}) -> {ret_ty} symbol {symbol}{}{}",
                render_type_params(type_params),
                render_params(params),
                render_export(export_abi),
                render_contracts(requires, ensures)
            ),
            InterfaceItem::AssociatedFunction {
                owner,
                name,
                symbol,
                export_abi,
                type_params,
                params,
                ret_ty,
                requires,
                ensures,
            } => format!(
                "pub def {owner}.{name}{}({}) -> {ret_ty} symbol {symbol}{}{}",
                render_type_params(type_params),
                render_params(params),
                render_export(export_abi),
                render_contracts(requires, ensures)
            ),
            InterfaceItem::Constant { name, ty, value } => {
                format!("pub const {name}: {ty} = {value}")
            }
            InterfaceItem::Extern {
                name,
                abi,
                params,
                ret_ty,
            } => format!("extern \"{abi}\" {name}({}) -> {ret_ty}", params.join(", ")),
            InterfaceItem::Trait { name, methods } => {
                let methods = methods
                    .iter()
                    .map(|method| {
                        format!(
                            "def {}{}({}) -> {}",
                            method.name,
                            render_type_params(&method.type_params),
                            render_params(&method.params),
                            method.ret_ty
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("pub trait {name} methods({methods})")
            }
            InterfaceItem::Impl {
                trait_name,
                type_name,
                type_params,
            } => format!(
                "impl {trait_name} for {type_name}{}",
                render_type_params(type_params)
            ),
        }
    }
}

fn render_type_params(type_params: &[String]) -> String {
    if type_params.is_empty() {
        String::new()
    } else {
        format!("[{}]", type_params.join(", "))
    }
}

fn render_params(params: &[InterfaceParam]) -> String {
    params
        .iter()
        .map(|param| format!("{}: {} {}", param.name, param.mode.as_str(), param.ty))
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_export(export_abi: &Option<String>) -> String {
    match export_abi {
        Some(abi) => format!(" export \"{abi}\""),
        None => String::new(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceReExport {
    pub source: String,
    pub item: InterfaceItem,
}

impl InterfaceReExport {
    fn sort_key(&self) -> String {
        format!("{}:{}", self.source, self.item.sort_key())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleInterface {
    pub module: String,
    pub imports: Vec<String>,
    pub re_exports: Vec<InterfaceReExport>,
    pub items: Vec<InterfaceItem>,
    pub fingerprint: String,
}

impl ModuleInterface {
    fn canonical_payload(&self) -> String {
        let mut out = String::new();
        out.push_str(INTERFACE_FORMAT);
        out.push('\n');
        out.push_str(&format!("module {}\n", self.module));
        for import in &self.imports {
            out.push_str(&format!("import {import}\n"));
        }
        for re_export in &self.re_exports {
            out.push_str(&format!(
                "reexport {} {}\n",
                re_export.source,
                re_export.item.render()
            ));
        }
        for item in &self.items {
            out.push_str(&item.render());
            out.push('\n');
        }
        out
    }

    fn computed_fingerprint(&self) -> String {
        format!(
            "{FINGERPRINT_PREFIX}{:032x}",
            crate::schema::canonical_digest_128(self.canonical_payload().as_bytes())
        )
    }

    /// Full canonical text including the fingerprint line. The payload before
    /// the fingerprint line is what the fingerprint authenticates.
    pub fn render(&self) -> String {
        let mut out = self.canonical_payload();
        out.push_str(&format!("fingerprint {}\n", self.fingerprint));
        out
    }

    /// Parse canonical module-interface text produced by [`ModuleInterface::render`]
    /// (D216). The input must match the current format version and be byte-canonical
    /// apart from an optional final newline; malformed or tampered text is rejected.
    pub fn parse(text: &str) -> Result<ModuleInterface, String> {
        let normalized = if text.ends_with('\n') {
            text.to_string()
        } else {
            format!("{text}\n")
        };
        let body = normalized
            .strip_suffix('\n')
            .ok_or_else(|| "interface text is empty".to_string())?;
        let lines: Vec<&str> = body.split('\n').collect();
        if lines.first().copied() != Some(INTERFACE_FORMAT) {
            return Err(format!(
                "unsupported module interface format: expected `{INTERFACE_FORMAT}`"
            ));
        }
        let mut module: Option<String> = None;
        let mut imports: Vec<String> = Vec::new();
        let mut re_exports: Vec<InterfaceReExport> = Vec::new();
        let mut items: Vec<InterfaceItem> = Vec::new();
        let mut fingerprint: Option<String> = None;
        for (index, line) in lines.iter().enumerate().skip(1) {
            if index + 1 == lines.len() {
                if fingerprint.is_some() {
                    return Err("interface has multiple fingerprint lines".to_string());
                }
                let Some(value) = line.strip_prefix("fingerprint ") else {
                    return Err("final interface line must be `fingerprint <digest>`".to_string());
                };
                if value.is_empty() || value.chars().any(char::is_whitespace) {
                    return Err("malformed interface fingerprint line".to_string());
                }
                fingerprint = Some(value.to_string());
                continue;
            }
            if fingerprint.is_some() {
                return Err("interface fingerprint line must be last".to_string());
            }
            let tokens = lex_interface_line(line, index + 1)?;
            if tokens.is_empty() {
                return Err(format!("interface line {} is empty", index + 1));
            }
            match &tokens[0] {
                InterfaceToken::Word(word) if word == "module" => {
                    if tokens.len() != 2 {
                        return Err(format!("interface line {} has malformed module", index + 1));
                    }
                    let InterfaceToken::Word(name) = &tokens[1] else {
                        return Err(format!("interface line {} has malformed module", index + 1));
                    };
                    if module.replace(name.clone()).is_some() {
                        return Err("interface has multiple module lines".to_string());
                    }
                }
                InterfaceToken::Word(word) if word == "import" => {
                    if tokens.len() != 2 {
                        return Err(format!("interface line {} has malformed import", index + 1));
                    }
                    let InterfaceToken::Word(name) = &tokens[1] else {
                        return Err(format!("interface line {} has malformed import", index + 1));
                    };
                    imports.push(name.clone());
                }
                InterfaceToken::Word(word) if word == "reexport" => {
                    if tokens.len() < 3 {
                        return Err(format!(
                            "interface line {} has malformed re-export",
                            index + 1
                        ));
                    }
                    let InterfaceToken::Word(source) = &tokens[1] else {
                        return Err(format!(
                            "interface line {} has malformed re-export",
                            index + 1
                        ));
                    };
                    let item = parse_interface_item(&tokens[2..])
                        .map_err(|error| format!("interface line {}: {error}", index + 1))?;
                    re_exports.push(InterfaceReExport {
                        source: source.clone(),
                        item,
                    });
                }
                _ => {
                    let item = parse_interface_item(&tokens)
                        .map_err(|error| format!("interface line {}: {error}", index + 1))?;
                    items.push(item);
                }
            }
        }
        let module = module.ok_or_else(|| "interface is missing a module line".to_string())?;
        let fingerprint =
            fingerprint.ok_or_else(|| "interface is missing a fingerprint line".to_string())?;
        let interface = ModuleInterface {
            module,
            imports,
            re_exports,
            items,
            fingerprint,
        };
        interface.validate()?;
        if interface.render() != normalized {
            return Err("interface text is not canonical".to_string());
        }
        Ok(interface)
    }

    /// Check canonical ordering, uniqueness, and fingerprint consistency.
    pub fn validate(&self) -> Result<(), String> {
        if self.module.is_empty() {
            return Err("module interface has an empty module name".to_string());
        }
        let mut previous_import: Option<&str> = None;
        for import in &self.imports {
            if import.is_empty() {
                return Err(format!("module `{}` has an empty import", self.module));
            }
            if let Some(previous) = previous_import
                && previous >= import.as_str()
            {
                return Err(format!(
                    "module `{}` imports are not sorted/unique",
                    self.module
                ));
            }
            previous_import = Some(import.as_str());
        }
        let mut previous_reexport: Option<String> = None;
        for re_export in &self.re_exports {
            if re_export.source.is_empty() {
                return Err(format!(
                    "module `{}` has a re-export with an empty source",
                    self.module
                ));
            }
            let key = re_export.sort_key();
            if let Some(previous) = &previous_reexport
                && previous >= &key
            {
                return Err(format!(
                    "module `{}` re-exports are not sorted/unique",
                    self.module
                ));
            }
            previous_reexport = Some(key);
        }
        let mut previous_key: Option<String> = None;
        for item in &self.items {
            let key = item.sort_key();
            if let Some(previous) = &previous_key
                && previous >= &key
            {
                return Err(format!(
                    "module `{}` interface items are not sorted/unique",
                    self.module
                ));
            }
            previous_key = Some(key);
        }
        let expected = self.computed_fingerprint();
        if self.fingerprint != expected {
            return Err(format!(
                "module `{}` interface fingerprint mismatch",
                self.module
            ));
        }
        Ok(())
    }
}

/// Canonical semantic cache identity for a code-bearing module (D135): the
/// module's own interface fingerprint plus the sorted fingerprints of its
/// direct imports. Missing entries are marked explicitly so an absent
/// interface never collides with a present one.
pub fn cache_identity(interfaces: &[ModuleInterface], module: &str) -> String {
    let fingerprints: BTreeMap<&str, &str> = interfaces
        .iter()
        .map(|interface| (interface.module.as_str(), interface.fingerprint.as_str()))
        .collect();
    let Some(interface) = interfaces.iter().find(|i| i.module == module) else {
        return format!("iface-missing module {module}\n");
    };
    let mut out = String::new();
    out.push_str("iface ");
    out.push_str(&interface.fingerprint);
    out.push('\n');
    for import in &interface.imports {
        out.push_str("import ");
        out.push_str(import);
        out.push(' ');
        out.push_str(
            fingerprints
                .get(import.as_str())
                .copied()
                .unwrap_or("missing"),
        );
        out.push('\n');
    }
    match dependency_trace(interfaces, module) {
        Ok(trace) => {
            for (dep, fingerprint) in trace {
                out.push_str("dep ");
                out.push_str(&dep);
                out.push(' ');
                out.push_str(&fingerprint);
                out.push('\n');
            }
        }
        Err(_) => out.push_str("dep-cycle\n"),
    }
    out
}

/// Deterministic ordered dependency trace for `module`'s interface closure
/// (D395): depth-first post-order over each module's canonical sorted imports,
/// recording every reachable dependency once with its interface fingerprint or
/// `missing`. Returns an error for an interface import cycle.
pub fn dependency_trace(
    interfaces: &[ModuleInterface],
    module: &str,
) -> Result<Vec<(String, String)>, String> {
    let by_name: BTreeMap<&str, &ModuleInterface> = interfaces
        .iter()
        .map(|interface| (interface.module.as_str(), interface))
        .collect();
    let root = by_name
        .get(module)
        .ok_or_else(|| format!("module `{module}` has no interface"))?;
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut visiting: Vec<String> = vec![module.to_string()];
    let mut trace: Vec<(String, String)> = Vec::new();
    for import in &root.imports {
        visit_dependency(import, &by_name, &mut visited, &mut visiting, &mut trace)?;
    }
    Ok(trace)
}

fn visit_dependency(
    name: &str,
    by_name: &BTreeMap<&str, &ModuleInterface>,
    visited: &mut BTreeSet<String>,
    visiting: &mut Vec<String>,
    trace: &mut Vec<(String, String)>,
) -> Result<(), String> {
    if visited.contains(name) {
        return Ok(());
    }
    if visiting.iter().any(|active| active == name) {
        return Err(format!(
            "module interface dependency cycle involving `{name}`"
        ));
    }
    let Some(interface) = by_name.get(name) else {
        visited.insert(name.to_string());
        trace.push((name.to_string(), "missing".to_string()));
        return Ok(());
    };
    visiting.push(name.to_string());
    for import in &interface.imports {
        visit_dependency(import, by_name, visited, visiting, trace)?;
    }
    visiting.pop();
    visited.insert(name.to_string());
    trace.push((name.to_string(), interface.fingerprint.clone()));
    Ok(())
}

/// Canonical per-module query key with its ordered dependency trace (D395).
/// Unlike [`cache_identity`], this returns an error for a missing module
/// interface or a dependency cycle instead of emitting a marker.
pub fn module_query_key(interfaces: &[ModuleInterface], module: &str) -> Result<String, String> {
    let interface = interfaces
        .iter()
        .find(|interface| interface.module == module)
        .ok_or_else(|| format!("module `{module}` has no interface"))?;
    let trace = dependency_trace(interfaces, module)?;
    let mut out = String::new();
    out.push_str("query ");
    out.push_str(&interface.fingerprint);
    out.push('\n');
    for (dep, fingerprint) in trace {
        out.push_str("dep ");
        out.push_str(&dep);
        out.push(' ');
        out.push_str(&fingerprint);
        out.push('\n');
    }
    Ok(out)
}

/// Canonical format for persisted per-module interface artifacts (D395): the
/// rendered module interface plus its ordered imported-interface closure trace
/// and a digest authenticating the whole payload.
pub const INTERFACE_ARTIFACT_FORMAT: &str = "octo-interface-artifact-v1";
/// Prefix used for deterministic 128-bit interface artifact digests.
pub const ARTIFACT_DIGEST_PREFIX: &str = "octo-iface-artifact-v1:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceArtifact {
    pub interface: ModuleInterface,
    pub trace: Vec<(String, String)>,
    pub digest: String,
}

impl InterfaceArtifact {
    fn digest_payload(&self) -> String {
        let mut out = String::new();
        out.push_str(INTERFACE_ARTIFACT_FORMAT);
        out.push('\n');
        out.push_str(&format!("module {}\n", self.interface.module));
        out.push_str(&format!("fingerprint {}\n", self.interface.fingerprint));
        self.push_trace(&mut out);
        out.push_str("interface\n");
        out.push_str(&self.interface.render());
        out
    }

    fn push_trace(&self, out: &mut String) {
        for (dep, fingerprint) in &self.trace {
            out.push_str(&format!("trace {dep} {fingerprint}\n"));
        }
    }

    fn computed_digest(&self) -> String {
        format!(
            "{ARTIFACT_DIGEST_PREFIX}{:032x}",
            crate::schema::canonical_digest_128(self.digest_payload().as_bytes())
        )
    }

    /// Build a canonical artifact for a validated interface and trace.
    pub fn new(interface: ModuleInterface, trace: Vec<(String, String)>) -> Result<Self, String> {
        interface.validate()?;
        for (dep, fingerprint) in &trace {
            if dep.is_empty()
                || fingerprint.is_empty()
                || dep.chars().any(char::is_whitespace)
                || fingerprint.chars().any(char::is_whitespace)
            {
                return Err("malformed interface artifact trace entry".to_string());
            }
        }
        let mut artifact = InterfaceArtifact {
            interface,
            trace,
            digest: String::new(),
        };
        artifact.digest = artifact.computed_digest();
        Ok(artifact)
    }

    /// Full canonical artifact text including the digest line and embedded
    /// interface section.
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(INTERFACE_ARTIFACT_FORMAT);
        out.push('\n');
        out.push_str(&format!("module {}\n", self.interface.module));
        out.push_str(&format!("fingerprint {}\n", self.interface.fingerprint));
        self.push_trace(&mut out);
        out.push_str(&format!("digest {}\n", self.digest));
        out.push_str("interface\n");
        out.push_str(&self.interface.render());
        out
    }

    /// Parse canonical artifact text produced by [`InterfaceArtifact::render`]
    /// (D395). The embedded interface, header consistency, digest, and exact
    /// canonical rendering are validated; malformed or tampered text is
    /// rejected.
    pub fn parse(text: &str) -> Result<InterfaceArtifact, String> {
        let normalized = if text.ends_with('\n') {
            text.to_string()
        } else {
            format!("{text}\n")
        };
        let marker = "\ninterface\n";
        let split = normalized
            .find(marker)
            .ok_or_else(|| "interface artifact is missing the `interface` section".to_string())?;
        let header = &normalized[..split];
        let interface_text = &normalized[split + marker.len()..];
        let lines: Vec<&str> = header.split('\n').collect();
        if lines.first().copied() != Some(INTERFACE_ARTIFACT_FORMAT) {
            return Err(format!(
                "unsupported interface artifact format: expected `{INTERFACE_ARTIFACT_FORMAT}`"
            ));
        }
        if lines.len() < 4 {
            return Err("interface artifact header is truncated".to_string());
        }
        let module = lines[1]
            .strip_prefix("module ")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "interface artifact has a malformed module line".to_string())?;
        let fingerprint = lines[2]
            .strip_prefix("fingerprint ")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "interface artifact has a malformed fingerprint line".to_string())?;
        let mut trace = Vec::new();
        for line in &lines[3..lines.len() - 1] {
            let entry = line
                .strip_prefix("trace ")
                .ok_or_else(|| "interface artifact has a malformed trace line".to_string())?;
            let mut parts = entry.split(' ');
            let dep = parts.next().filter(|value| !value.is_empty());
            let digest = parts.next().filter(|value| !value.is_empty());
            let (Some(dep), Some(digest)) = (dep, digest) else {
                return Err("interface artifact has a malformed trace line".to_string());
            };
            if parts.next().is_some() {
                return Err("interface artifact has a malformed trace line".to_string());
            }
            trace.push((dep.to_string(), digest.to_string()));
        }
        let digest = lines[lines.len() - 1]
            .strip_prefix("digest ")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "interface artifact is missing a digest line".to_string())?;
        let interface = ModuleInterface::parse(interface_text)?;
        if interface.module != module || interface.fingerprint != fingerprint {
            return Err("interface artifact header does not match its interface".to_string());
        }
        let artifact = InterfaceArtifact {
            interface,
            trace,
            digest: digest.to_string(),
        };
        if artifact.digest != artifact.computed_digest() {
            return Err("interface artifact digest mismatch".to_string());
        }
        if artifact.render() != normalized {
            return Err("interface artifact text is not canonical".to_string());
        }
        Ok(artifact)
    }

    /// Whether this artifact records the expected ordered dependency closure.
    pub fn matches_closure(&self, expected: &[(String, String)]) -> bool {
        self.trace == expected
    }
}

struct ModuleBuildData {
    imports: Vec<String>,
    reexport_targets: BTreeSet<String>,
    items: Vec<InterfaceItem>,
}

fn item_is_reexportable(item: &InterfaceItem) -> bool {
    match item {
        InterfaceItem::Struct { .. }
        | InterfaceItem::Enum { .. }
        | InterfaceItem::Method { .. }
        | InterfaceItem::AssociatedFunction { .. }
        | InterfaceItem::Constant { .. }
        | InterfaceItem::Trait { .. }
        | InterfaceItem::Impl { .. } => true,
        InterfaceItem::Function { visible, .. } => *visible,
        InterfaceItem::Extern { .. } => false,
    }
}

fn collect_interface_reexports(
    module: &str,
    own_public: &BTreeMap<String, Vec<InterfaceItem>>,
    reexport_targets: &BTreeMap<String, BTreeSet<String>>,
    cache: &mut BTreeMap<String, Vec<InterfaceReExport>>,
    visiting: &mut BTreeSet<String>,
) -> Result<Vec<InterfaceReExport>, String> {
    if let Some(cached) = cache.get(module) {
        return Ok(cached.clone());
    }
    if !visiting.insert(module.to_string()) {
        return Err(format!(
            "import cycle detected in module interface re-exports involving `{module}`"
        ));
    }
    let mut entries: Vec<InterfaceReExport> = own_public
        .get(module)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|item| InterfaceReExport {
            source: module.to_string(),
            item,
        })
        .collect();
    if let Some(targets) = reexport_targets.get(module) {
        for target in targets {
            let target_entries =
                collect_interface_reexports(target, own_public, reexport_targets, cache, visiting)?;
            for entry in target_entries {
                if let Some(existing) = entries
                    .iter()
                    .find(|item| item.item.sort_key() == entry.item.sort_key())
                {
                    if existing.source == entry.source && existing.item == entry.item {
                        continue;
                    }
                    return Err(format!(
                        "re-exported interface item `{}` conflicts in module `{module}`",
                        entry.item.sort_key()
                    ));
                }
                entries.push(entry);
            }
        }
    }
    entries.sort_by(|a, b| {
        a.source
            .cmp(&b.source)
            .then_with(|| a.item.sort_key().cmp(&b.item.sort_key()))
    });
    visiting.remove(module);
    cache.insert(module.to_string(), entries.clone());
    Ok(entries)
}

/// Build canonical interfaces for all modules in pre-monomorphization HIR and
/// validate that they exactly match public/exported source declarations.
pub(crate) fn build(
    program: &hir::Program,
    module_names: &[String],
    module_imports: &[Vec<(String, bool)>],
) -> Result<Vec<ModuleInterface>, String> {
    if module_names.len() != module_imports.len() {
        return Err("module metadata length mismatch".to_string());
    }
    let mut known_modules: BTreeSet<&str> = BTreeSet::new();
    for name in module_names {
        if name.is_empty() {
            return Err("module interface has an empty module name".to_string());
        }
        if !known_modules.insert(name.as_str()) {
            return Err(format!("duplicate module name `{name}` in interface build"));
        }
    }
    let mut module_data: BTreeMap<String, ModuleBuildData> = BTreeMap::new();
    for (name, imports) in module_names.iter().zip(module_imports.iter()) {
        let mut sorted_imports = BTreeSet::new();
        let mut reexport_targets = BTreeSet::new();
        for (import, reexport) in imports {
            if !known_modules.contains(import.as_str()) {
                return Err(format!(
                    "module `{name}` imports unknown module `{import}` in interface build"
                ));
            }
            sorted_imports.insert(import.clone());
            if *reexport {
                reexport_targets.insert(import.clone());
            }
        }
        module_data.insert(
            name.clone(),
            ModuleBuildData {
                imports: sorted_imports.into_iter().collect(),
                reexport_targets,
                items: Vec::new(),
            },
        );
    }

    let module_for = |name: &str| -> Result<String, String> {
        if known_modules.contains(name) {
            Ok(name.to_string())
        } else {
            Err(format!(
                "declaration references unknown module `{name}` in interface build"
            ))
        }
    };

    for def in &program.structs {
        if !def.visible {
            continue;
        }
        let module = module_for(&def.module)?;
        let item = InterfaceItem::Struct {
            name: def.name.clone(),
            type_params: interface_type_params(&def.type_params, &def.type_param_bounds),
            fields: def
                .fields
                .iter()
                .map(|field| InterfaceField {
                    name: field.name.clone(),
                    ty: field.ty.display(),
                    visible: field.visible,
                })
                .collect(),
        };
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(item);
    }
    for def in &program.enums {
        if !def.visible {
            continue;
        }
        let module = module_for(&def.module)?;
        let item = InterfaceItem::Enum {
            name: def.name.clone(),
            type_params: interface_type_params(&def.type_params, &def.type_param_bounds),
            variants: def
                .variants
                .iter()
                .map(|variant| InterfaceVariant {
                    name: variant.name.clone(),
                    fields: variant.fields.iter().map(hir::Ty::display).collect(),
                })
                .collect(),
        };
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(item);
    }
    let public_traits: BTreeSet<&str> = program
        .traits
        .iter()
        .filter(|trait_def| trait_def.visible)
        .map(|trait_def| trait_def.name.as_str())
        .collect();
    for trait_def in &program.traits {
        if !trait_def.visible {
            continue;
        }
        let module = module_for(&trait_def.module)?;
        let methods: Vec<InterfaceTraitMethod> = trait_def
            .methods
            .iter()
            .map(|method| {
                let params = method
                    .params
                    .iter()
                    .map(|(name, kind, ty)| {
                        let mode = match kind {
                            LocalKind::ParamValue => InterfaceParamMode::Value,
                            LocalKind::ParamRef { mutable: false } => InterfaceParamMode::Ref,
                            LocalKind::ParamRef { mutable: true } => InterfaceParamMode::MutRef,
                            LocalKind::Local => InterfaceParamMode::Value,
                        };
                        InterfaceParam {
                            name: name.clone(),
                            mode,
                            ty: ty.display(),
                        }
                    })
                    .collect();
                InterfaceTraitMethod {
                    name: method.name.clone(),
                    type_params: interface_type_params(
                        &method.type_params,
                        &method.type_param_bounds,
                    ),
                    params,
                    ret_ty: method.ret_ty.display(),
                }
            })
            .collect();
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(InterfaceItem::Trait {
                name: trait_def.name.clone(),
                methods,
            });
    }
    for impl_def in &program.impls {
        if !public_traits.contains(impl_def.trait_name.as_str()) {
            continue;
        }
        let module = module_for(&impl_def.module)?;
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(InterfaceItem::Impl {
                trait_name: impl_def.trait_name.clone(),
                type_name: impl_def.type_name.clone(),
                type_params: interface_type_params(
                    &impl_def.type_params,
                    &impl_def.type_param_bounds,
                ),
            });
    }
    for function in &program.functions {
        if !function.visible && function.export_abi.is_none() {
            continue;
        }
        let module = module_for(&function.module)?;
        let item = function_item(function)?;
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(item);
    }
    for constant in &program.constants {
        if !constant.visible {
            continue;
        }
        let module = module_for(&constant.module)?;
        let item = InterfaceItem::Constant {
            name: constant.name.clone(),
            ty: constant.ty.display(),
            value: render_const_value(&constant.value),
        };
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(item);
    }
    for external in &program.externs {
        let module = module_for(&external.module)?;
        let item = InterfaceItem::Extern {
            name: external.name.clone(),
            abi: external.abi.clone(),
            params: external.params.iter().map(hir::Ty::display).collect(),
            ret_ty: external.ret_ty.display(),
        };
        module_data
            .get_mut(&module)
            .ok_or_else(|| format!("missing interface data for module `{module}`"))?
            .items
            .push(item);
    }

    for (module, data) in module_data.iter_mut() {
        data.items.sort_by_key(InterfaceItem::sort_key);
        for pair in data.items.windows(2) {
            if pair[0].sort_key() == pair[1].sort_key() {
                return Err(format!(
                    "duplicate interface item `{}` in module `{module}`",
                    pair[0].sort_key()
                ));
            }
        }
    }
    let own_public: BTreeMap<String, Vec<InterfaceItem>> = module_data
        .iter()
        .map(|(module, data)| {
            (
                module.clone(),
                data.items
                    .iter()
                    .filter(|item| item_is_reexportable(item))
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    let reexport_targets: BTreeMap<String, BTreeSet<String>> = module_data
        .iter()
        .map(|(module, data)| (module.clone(), data.reexport_targets.clone()))
        .collect();
    let mut reexport_cache = BTreeMap::new();
    let mut reexport_visiting = BTreeSet::new();
    let mut re_exports: BTreeMap<String, Vec<InterfaceReExport>> = BTreeMap::new();
    for module in module_data.keys() {
        let mut entries = collect_interface_reexports(
            module,
            &own_public,
            &reexport_targets,
            &mut reexport_cache,
            &mut reexport_visiting,
        )?;
        entries.retain(|entry| &entry.source != module);
        re_exports.insert(module.clone(), entries);
    }

    let mut interfaces = Vec::with_capacity(module_data.len());
    for (module, data) in module_data {
        let interface_re_exports = re_exports.remove(&module).unwrap_or_default();
        let mut interface = ModuleInterface {
            module,
            imports: data.imports,
            re_exports: interface_re_exports,
            items: data.items,
            fingerprint: String::new(),
        };
        interface.fingerprint = interface.computed_fingerprint();
        interface.validate()?;
        interfaces.push(interface);
    }
    validate_against_program(program, &interfaces)?;
    Ok(interfaces)
}

fn render_contracts(requires: &[String], ensures: &[String]) -> String {
    if requires.is_empty() && ensures.is_empty() {
        return String::new();
    }
    let requires = requires
        .iter()
        .map(|clause| format!("{clause:?}"))
        .collect::<Vec<_>>()
        .join(",");
    let ensures = ensures
        .iter()
        .map(|clause| format!("{clause:?}"))
        .collect::<Vec<_>>()
        .join(",");
    format!(" requires({requires}) ensures({ensures})")
}

fn clause_texts(clauses: &[hir::Clause]) -> Vec<String> {
    clauses.iter().map(|clause| clause.text.clone()).collect()
}

fn render_const_value(value: &hir::ConstValue) -> String {
    match value {
        hir::ConstValue::Int(value) => value.to_string(),
        hir::ConstValue::Bool(value) => value.to_string(),
        hir::ConstValue::Str(value) => format!("{value:?}"),
    }
}

fn function_params(function: &hir::Function) -> Result<Vec<InterfaceParam>, String> {
    let mut params = Vec::with_capacity(function.params.len());
    for &id in &function.params {
        let local = function
            .locals
            .get(id as usize)
            .ok_or_else(|| format!("function `{}` has invalid parameter local", function.name))?;
        let mode = match local.kind {
            LocalKind::ParamValue => InterfaceParamMode::Value,
            LocalKind::ParamRef { mutable: false } => InterfaceParamMode::Ref,
            LocalKind::ParamRef { mutable: true } => InterfaceParamMode::MutRef,
            LocalKind::Local => {
                return Err(format!(
                    "function `{}` parameter is not a parameter local",
                    function.name
                ));
            }
        };
        params.push(InterfaceParam {
            name: local.name.clone(),
            mode,
            ty: local.ty.display(),
        });
    }
    Ok(params)
}

fn is_method_receiver(function: &hir::Function) -> bool {
    function
        .params
        .first()
        .and_then(|id| function.locals.get(*id as usize))
        .is_some_and(|local| local.name == "self")
}

fn function_item(function: &hir::Function) -> Result<InterfaceItem, String> {
    let params = function_params(function)?;
    let ret_ty = function.ret_ty.display();
    let type_params = interface_type_params(&function.type_params, &function.type_param_bounds);
    let requires = clause_texts(&function.requires);
    let ensures = clause_texts(&function.ensures);
    if let Some((owner, name)) = function.name.split_once('.') {
        if is_method_receiver(function) {
            Ok(InterfaceItem::Method {
                owner: owner.to_string(),
                name: name.to_string(),
                symbol: function.symbol.clone(),
                export_abi: function.export_abi.clone(),
                type_params,
                params,
                ret_ty,
                requires,
                ensures,
            })
        } else {
            Ok(InterfaceItem::AssociatedFunction {
                owner: owner.to_string(),
                name: name.to_string(),
                symbol: function.symbol.clone(),
                export_abi: function.export_abi.clone(),
                type_params,
                params,
                ret_ty,
                requires,
                ensures,
            })
        }
    } else {
        Ok(InterfaceItem::Function {
            name: function.name.clone(),
            visible: function.visible,
            symbol: function.symbol.clone(),
            export_abi: function.export_abi.clone(),
            type_params,
            params,
            ret_ty,
            requires,
            ensures,
        })
    }
}

fn full_member_name(function: &hir::Function) -> (&str, String) {
    match function.name.split_once('.') {
        Some((owner, _)) => (owner, function.name.clone()),
        None => ("", function.name.clone()),
    }
}

fn item_full_name(item: &InterfaceItem) -> Option<(&str, String)> {
    match item {
        InterfaceItem::Function { name, .. } => Some(("", name.clone())),
        InterfaceItem::Method { owner, name, .. }
        | InterfaceItem::AssociatedFunction { owner, name, .. } => {
            Some((owner.as_str(), format!("{owner}.{name}")))
        }
        _ => None,
    }
}

fn validate_against_program(
    program: &hir::Program,
    interfaces: &[ModuleInterface],
) -> Result<(), String> {
    let mut by_module: BTreeMap<&str, &ModuleInterface> = BTreeMap::new();
    for interface in interfaces {
        if by_module
            .insert(interface.module.as_str(), interface)
            .is_some()
        {
            return Err(format!(
                "duplicate interface for module `{}`",
                interface.module
            ));
        }
    }
    if by_module.len() != interfaces.len() {
        return Err("module interfaces are not unique/sorted".to_string());
    }
    for interface in interfaces {
        let mut own_keys: BTreeSet<String> = interface
            .items
            .iter()
            .map(InterfaceItem::sort_key)
            .collect();
        for re_export in &interface.re_exports {
            if re_export.source == interface.module {
                return Err(format!(
                    "module `{}` cannot re-export from itself",
                    interface.module
                ));
            }
            if !item_is_reexportable(&re_export.item) {
                return Err(format!(
                    "module `{}` re-exports a non-public interface item",
                    interface.module
                ));
            }
            if !own_keys.insert(re_export.item.sort_key()) {
                return Err(format!(
                    "re-exported interface item `{}` conflicts with another item in module `{}`",
                    re_export.item.sort_key(),
                    interface.module
                ));
            }
            let Some(source_interface) = by_module.get(re_export.source.as_str()) else {
                return Err(format!(
                    "module `{}` re-exports from unknown module `{}`",
                    interface.module, re_export.source
                ));
            };
            if !source_interface
                .items
                .iter()
                .any(|item| item == &re_export.item)
            {
                return Err(format!(
                    "re-exported item `{}` in module `{}` does not match source module `{}`",
                    re_export.item.sort_key(),
                    interface.module,
                    re_export.source
                ));
            }
        }
    }
    let mut symbols: BTreeMap<&str, &str> = BTreeMap::new();
    let mut interface_functions: BTreeMap<(String, String), &InterfaceItem> = BTreeMap::new();
    let mut interface_structs: BTreeMap<String, &InterfaceItem> = BTreeMap::new();
    let mut interface_enums: BTreeMap<String, &InterfaceItem> = BTreeMap::new();
    let mut interface_constants: BTreeMap<String, &InterfaceItem> = BTreeMap::new();
    let mut interface_externs: BTreeMap<(String, String), &InterfaceItem> = BTreeMap::new();
    let mut interface_traits: BTreeMap<(String, String), &InterfaceItem> = BTreeMap::new();
    let mut interface_impls: BTreeMap<(String, String, String), &InterfaceItem> = BTreeMap::new();
    for interface in interfaces {
        for item in &interface.items {
            match item {
                InterfaceItem::Struct { name, .. } => {
                    if interface_structs.insert(name.clone(), item).is_some() {
                        return Err(format!("duplicate struct interface `{name}`"));
                    }
                }
                InterfaceItem::Enum { name, .. } => {
                    if interface_enums.insert(name.clone(), item).is_some() {
                        return Err(format!("duplicate enum interface `{name}`"));
                    }
                }
                InterfaceItem::Function { name, symbol, .. } => {
                    if symbols
                        .insert(symbol.as_str(), interface.module.as_str())
                        .is_some()
                    {
                        return Err(format!("duplicate function symbol `{symbol}`"));
                    }
                    if interface_functions
                        .insert((interface.module.clone(), name.clone()), item)
                        .is_some()
                    {
                        return Err(format!(
                            "duplicate function interface `{name}` in module `{}`",
                            interface.module
                        ));
                    }
                }
                InterfaceItem::Method { owner, symbol, .. }
                | InterfaceItem::AssociatedFunction { owner, symbol, .. } => {
                    if symbols
                        .insert(symbol.as_str(), interface.module.as_str())
                        .is_some()
                    {
                        return Err(format!("duplicate function symbol `{symbol}`"));
                    }
                    let (_, full) = item_full_name(item).expect("function item");
                    if interface_functions
                        .insert((interface.module.clone(), full), item)
                        .is_some()
                    {
                        return Err(format!(
                            "duplicate member interface `{owner}` in module `{}`",
                            interface.module
                        ));
                    }
                }
                InterfaceItem::Constant { name, .. } => {
                    if interface_constants
                        .insert(format!("{}:{name}", interface.module), item)
                        .is_some()
                    {
                        return Err(format!("duplicate constant interface `{name}`"));
                    }
                }
                InterfaceItem::Extern { name, .. } => {
                    if interface_externs
                        .insert((interface.module.clone(), name.clone()), item)
                        .is_some()
                    {
                        return Err(format!("duplicate extern interface `{name}`"));
                    }
                }
                InterfaceItem::Trait { name, .. } => {
                    if interface_traits
                        .insert((interface.module.clone(), name.clone()), item)
                        .is_some()
                    {
                        return Err(format!("duplicate trait interface `{name}`"));
                    }
                }
                InterfaceItem::Impl {
                    trait_name,
                    type_name,
                    ..
                } => {
                    if interface_impls
                        .insert(
                            (
                                interface.module.clone(),
                                trait_name.clone(),
                                type_name.clone(),
                            ),
                            item,
                        )
                        .is_some()
                    {
                        return Err(format!(
                            "duplicate impl interface `{trait_name} for {type_name}`"
                        ));
                    }
                }
            }
        }
    }

    // Function/member signatures, symbols, visibility, and module grouping.
    for function in &program.functions {
        let included = function.visible || function.export_abi.is_some();
        let (owner, full_name) = full_member_name(function);
        let key = (function.module.clone(), full_name.clone());
        match (included, interface_functions.get(&key)) {
            (true, Some(item)) => {
                let expected = function_item(function)?;
                if *item != &expected {
                    return Err(format!(
                        "interface mismatch for function `{}` in module `{}`",
                        function.name, function.module
                    ));
                }
                let symbol = match item {
                    InterfaceItem::Function { symbol, .. }
                    | InterfaceItem::Method { symbol, .. }
                    | InterfaceItem::AssociatedFunction { symbol, .. } => symbol,
                    _ => unreachable!("function item"),
                };
                if symbol != &function.symbol {
                    return Err(format!(
                        "interface symbol mismatch for function `{}`",
                        function.name
                    ));
                }
                if !owner.is_empty() {
                    let _ = owner;
                }
            }
            (true, None) => {
                return Err(format!(
                    "missing interface function `{}` in module `{}`",
                    function.name, function.module
                ));
            }
            (false, Some(_)) => {
                return Err(format!(
                    "private function `{}` leaked into module `{}` interface",
                    function.name, function.module
                ));
            }
            (false, None) => {}
        }
    }
    for ((module, full_name), item) in &interface_functions {
        let found = program.functions.iter().any(|function| {
            &function.module == module
                && &function.name == full_name
                && (function.visible || function.export_abi.is_some())
                && match (item, function.name.split_once('.')) {
                    (
                        InterfaceItem::Method { .. } | InterfaceItem::AssociatedFunction { .. },
                        Some(_),
                    ) => true,
                    (InterfaceItem::Function { .. }, None) => true,
                    _ => false,
                }
        });
        if !found {
            return Err(format!(
                "interface function `{full_name}` in module `{module}` has no source declaration"
            ));
        }
    }

    for def in &program.structs {
        let expected = if def.visible {
            Some(build_struct_item(def))
        } else {
            None
        };
        match (expected, interface_structs.get(&def.name)) {
            (Some(expected), Some(item)) if **item == expected => {}
            (Some(_), _) => {
                return Err(format!(
                    "struct `{}` interface missing or mismatched in module `{}`",
                    def.name, def.module
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "private struct `{}` leaked into module `{}` interface",
                    def.name, def.module
                ));
            }
            (None, None) => {}
        }
    }
    for def in &program.enums {
        let expected = if def.visible {
            Some(build_enum_item(def))
        } else {
            None
        };
        match (expected, interface_enums.get(&def.name)) {
            (Some(expected), Some(item)) if **item == expected => {}
            (Some(_), _) => {
                return Err(format!(
                    "enum `{}` interface missing or mismatched in module `{}`",
                    def.name, def.module
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "private enum `{}` leaked into module `{}` interface",
                    def.name, def.module
                ));
            }
            (None, None) => {}
        }
    }

    for constant in &program.constants {
        let key = format!("{}:{}", constant.module, constant.name);
        let expected = if constant.visible {
            Some(InterfaceItem::Constant {
                name: constant.name.clone(),
                ty: constant.ty.display(),
                value: render_const_value(&constant.value),
            })
        } else {
            None
        };
        match (expected, interface_constants.get(&key)) {
            (Some(expected), Some(item)) if **item == expected => {}
            (Some(_), _) => {
                return Err(format!(
                    "constant `{}` interface missing or mismatched in module `{}`",
                    constant.name, constant.module
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "private constant `{}` leaked into module `{}` interface",
                    constant.name, constant.module
                ));
            }
            (None, None) => {}
        }
    }

    let public_trait_names: BTreeSet<&str> = program
        .traits
        .iter()
        .filter(|trait_def| trait_def.visible)
        .map(|trait_def| trait_def.name.as_str())
        .collect();
    for trait_def in &program.traits {
        let key = (trait_def.module.clone(), trait_def.name.clone());
        let expected = if trait_def.visible {
            Some(InterfaceItem::Trait {
                name: trait_def.name.clone(),
                methods: trait_def
                    .methods
                    .iter()
                    .map(|method| InterfaceTraitMethod {
                        name: method.name.clone(),
                        type_params: interface_type_params(
                            &method.type_params,
                            &method.type_param_bounds,
                        ),
                        params: method
                            .params
                            .iter()
                            .map(|(name, kind, ty)| InterfaceParam {
                                name: name.clone(),
                                mode: match kind {
                                    LocalKind::ParamValue => InterfaceParamMode::Value,
                                    LocalKind::ParamRef { mutable: false } => {
                                        InterfaceParamMode::Ref
                                    }
                                    LocalKind::ParamRef { mutable: true } => {
                                        InterfaceParamMode::MutRef
                                    }
                                    LocalKind::Local => InterfaceParamMode::Value,
                                },
                                ty: ty.display(),
                            })
                            .collect(),
                        ret_ty: method.ret_ty.display(),
                    })
                    .collect(),
            })
        } else {
            None
        };
        match (expected, interface_traits.get(&key)) {
            (Some(expected), Some(item)) if **item == expected => {}
            (Some(_), _) => {
                return Err(format!(
                    "trait `{}` interface missing or mismatched in module `{}`",
                    trait_def.name, trait_def.module
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "private trait `{}` leaked into module `{}` interface",
                    trait_def.name, trait_def.module
                ));
            }
            (None, None) => {}
        }
    }
    for impl_def in &program.impls {
        let key = (
            impl_def.module.clone(),
            impl_def.trait_name.clone(),
            impl_def.type_name.clone(),
        );
        let expected = if public_trait_names.contains(impl_def.trait_name.as_str()) {
            Some(InterfaceItem::Impl {
                trait_name: impl_def.trait_name.clone(),
                type_name: impl_def.type_name.clone(),
                type_params: interface_type_params(
                    &impl_def.type_params,
                    &impl_def.type_param_bounds,
                ),
            })
        } else {
            None
        };
        match (expected, interface_impls.get(&key)) {
            (Some(expected), Some(item)) if **item == expected => {}
            (Some(_), _) => {
                return Err(format!(
                    "impl `{} for {}` interface missing or mismatched in module `{}`",
                    impl_def.trait_name, impl_def.type_name, impl_def.module
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "private-trait impl `{} for {}` leaked into module `{}` interface",
                    impl_def.trait_name, impl_def.type_name, impl_def.module
                ));
            }
            (None, None) => {}
        }
    }
    for external in &program.externs {
        let key = (external.module.clone(), external.name.clone());
        let expected = InterfaceItem::Extern {
            name: external.name.clone(),
            abi: external.abi.clone(),
            params: external.params.iter().map(hir::Ty::display).collect(),
            ret_ty: external.ret_ty.display(),
        };
        match interface_externs.get(&key) {
            Some(item) if **item == expected => {}
            _ => {
                return Err(format!(
                    "extern `{}` interface missing or mismatched in module `{}`",
                    external.name, external.module
                ));
            }
        }
    }
    Ok(())
}

fn interface_type_params(type_params: &[String], bounds: &[Vec<String>]) -> Vec<String> {
    type_params
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let param_bounds = bounds.get(index).map(Vec::as_slice).unwrap_or(&[]);
            if param_bounds.is_empty() {
                name.clone()
            } else {
                format!("{name}: {}", param_bounds.join(" + "))
            }
        })
        .collect()
}

fn build_struct_item(def: &hir::StructDef) -> InterfaceItem {
    InterfaceItem::Struct {
        name: def.name.clone(),
        type_params: interface_type_params(&def.type_params, &def.type_param_bounds),
        fields: def
            .fields
            .iter()
            .map(|field| InterfaceField {
                name: field.name.clone(),
                ty: field.ty.display(),
                visible: field.visible,
            })
            .collect(),
    }
}

fn build_enum_item(def: &hir::EnumDef) -> InterfaceItem {
    InterfaceItem::Enum {
        name: def.name.clone(),
        type_params: interface_type_params(&def.type_params, &def.type_param_bounds),
        variants: def
            .variants
            .iter()
            .map(|variant| InterfaceVariant {
                name: variant.name.clone(),
                fields: variant.fields.iter().map(hir::Ty::display).collect(),
            })
            .collect(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum InterfaceToken {
    Word(String),
    Str(String),
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Eq,
    Arrow,
}

fn lex_interface_line(line: &str, line_no: usize) -> Result<Vec<InterfaceToken>, String> {
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;
    let mut tokens = Vec::new();
    while index < chars.len() {
        let ch = chars[index];
        if ch.is_whitespace() {
            index += 1;
            continue;
        }
        match ch {
            '(' => {
                tokens.push(InterfaceToken::LParen);
                index += 1;
            }
            ')' => {
                tokens.push(InterfaceToken::RParen);
                index += 1;
            }
            '[' => {
                tokens.push(InterfaceToken::LBracket);
                index += 1;
            }
            ']' => {
                tokens.push(InterfaceToken::RBracket);
                index += 1;
            }
            ',' => {
                tokens.push(InterfaceToken::Comma);
                index += 1;
            }
            ':' => {
                tokens.push(InterfaceToken::Colon);
                index += 1;
            }
            '=' => {
                tokens.push(InterfaceToken::Eq);
                index += 1;
            }
            '-' if chars.get(index + 1) == Some(&'>') => {
                tokens.push(InterfaceToken::Arrow);
                index += 2;
            }
            '"' => {
                tokens.push(InterfaceToken::Str(lex_interface_string(
                    &chars, &mut index, line_no,
                )?));
            }
            _ => {
                let start = index;
                while index < chars.len() {
                    let current = chars[index];
                    if current.is_whitespace()
                        || matches!(current, '(' | ')' | '[' | ']' | ',' | ':' | '=' | '"')
                        || (current == '-' && chars.get(index + 1) == Some(&'>'))
                    {
                        break;
                    }
                    index += 1;
                }
                if start == index {
                    return Err(format!(
                        "interface line {line_no}: unexpected character `{ch}`"
                    ));
                }
                tokens.push(InterfaceToken::Word(chars[start..index].iter().collect()));
            }
        }
    }
    Ok(tokens)
}

fn lex_interface_string(
    chars: &[char],
    index: &mut usize,
    line_no: usize,
) -> Result<String, String> {
    *index += 1; // opening quote
    let mut out = String::new();
    while *index < chars.len() {
        let ch = chars[*index];
        *index += 1;
        if ch == '"' {
            return Ok(out);
        }
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(&escape) = chars.get(*index) else {
            return Err(format!(
                "interface line {line_no}: unterminated string escape"
            ));
        };
        *index += 1;
        match escape {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '0' => out.push('\0'),
            'x' => {
                let value = read_hex_chars(chars, index, 2, line_no)?;
                out.push(
                    char::from_u32(value)
                        .ok_or_else(|| format!("interface line {line_no}: invalid `\\x` escape"))?,
                );
            }
            'u' => {
                if chars.get(*index) != Some(&'{') {
                    return Err(format!(
                        "interface line {line_no}: malformed unicode escape"
                    ));
                }
                *index += 1;
                let start = *index;
                while *index < chars.len() && chars[*index] != '}' {
                    *index += 1;
                }
                if *index >= chars.len() || *index == start {
                    return Err(format!(
                        "interface line {line_no}: malformed unicode escape"
                    ));
                }
                let digits: String = chars[start..*index].iter().collect();
                *index += 1;
                let value = u32::from_str_radix(&digits, 16)
                    .map_err(|_| format!("interface line {line_no}: malformed unicode escape"))?;
                out.push(
                    char::from_u32(value).ok_or_else(|| {
                        format!("interface line {line_no}: invalid unicode scalar")
                    })?,
                );
            }
            _ => {
                return Err(format!(
                    "interface line {line_no}: unsupported string escape `\\{escape}`"
                ));
            }
        }
    }
    Err(format!("interface line {line_no}: unterminated string"))
}

fn read_hex_chars(
    chars: &[char],
    index: &mut usize,
    count: usize,
    line_no: usize,
) -> Result<u32, String> {
    if *index + count > chars.len() {
        return Err(format!("interface line {line_no}: incomplete hex escape"));
    }
    let digits: String = chars[*index..*index + count].iter().collect();
    *index += count;
    u32::from_str_radix(&digits, 16)
        .map_err(|_| format!("interface line {line_no}: malformed hex escape"))
}

struct InterfaceParser<'a> {
    tokens: &'a [InterfaceToken],
    pos: usize,
}

impl<'a> InterfaceParser<'a> {
    fn new(tokens: &'a [InterfaceToken]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&InterfaceToken> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<&InterfaceToken> {
        let token = self.tokens.get(self.pos);
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn at(&self, token: &InterfaceToken) -> bool {
        self.peek() == Some(token)
    }

    fn peek_word(&self, word: &str) -> bool {
        matches!(self.peek(), Some(InterfaceToken::Word(value)) if value == word)
    }

    fn expect_token(&mut self, token: InterfaceToken, what: &str) -> Result<(), String> {
        if self.at(&token) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected {what}"))
        }
    }

    fn expect_word(&mut self, expected: &str) -> Result<(), String> {
        if self.peek_word(expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected `{expected}`"))
        }
    }

    fn word(&mut self, what: &str) -> Result<String, String> {
        match self.bump() {
            Some(InterfaceToken::Word(value)) => Ok(value.clone()),
            _ => Err(format!("expected {what}")),
        }
    }

    fn string(&mut self, what: &str) -> Result<String, String> {
        match self.bump() {
            Some(InterfaceToken::Str(value)) => Ok(value.clone()),
            _ => Err(format!("expected {what}")),
        }
    }

    fn finish(&self) -> Result<(), String> {
        if self.pos == self.tokens.len() {
            Ok(())
        } else {
            Err("unexpected trailing tokens".to_string())
        }
    }

    fn parse_type(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(InterfaceToken::LParen) => {
                self.pos += 1;
                let mut elems = Vec::new();
                if self.at(&InterfaceToken::RParen) {
                    return Err("tuple type requires at least two elements".to_string());
                }
                loop {
                    elems.push(self.parse_type()?);
                    if self.at(&InterfaceToken::Comma) {
                        self.pos += 1;
                        if self.at(&InterfaceToken::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
                self.expect_token(InterfaceToken::RParen, "`)` in tuple type")?;
                if elems.len() < 2 {
                    return Err("tuple type requires at least two elements".to_string());
                }
                Ok(format!("({})", elems.join(", ")))
            }
            Some(InterfaceToken::Word(word)) if word == "mut" => {
                self.pos += 1;
                self.expect_word("ref")?;
                let inner = self.parse_type()?;
                Ok(format!("mut ref {inner}"))
            }
            Some(InterfaceToken::Word(word)) if word == "ref" => {
                self.pos += 1;
                let inner = self.parse_type()?;
                Ok(format!("ref {inner}"))
            }
            Some(InterfaceToken::Word(_)) => {
                let name = self.word("type name")?;
                if self.at(&InterfaceToken::LBracket) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.at(&InterfaceToken::RBracket) {
                        return Err("generic type requires arguments".to_string());
                    }
                    loop {
                        args.push(self.parse_type()?);
                        if self.at(&InterfaceToken::Comma) {
                            self.pos += 1;
                            if self.at(&InterfaceToken::RBracket) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                    self.expect_token(InterfaceToken::RBracket, "`]` in generic type")?;
                    Ok(format!("{name}[{}]", args.join(", ")))
                } else {
                    Ok(name)
                }
            }
            _ => Err("expected type".to_string()),
        }
    }

    fn parse_type_list(
        &mut self,
        close: InterfaceToken,
        what: &str,
    ) -> Result<Vec<String>, String> {
        if self.at(&close) {
            self.pos += 1;
            return Ok(Vec::new());
        }
        let mut types = Vec::new();
        loop {
            types.push(self.parse_type()?);
            if self.at(&InterfaceToken::Comma) {
                self.pos += 1;
                if self.at(&close) {
                    break;
                }
                continue;
            }
            break;
        }
        self.expect_token(close, what)?;
        Ok(types)
    }

    fn parse_type_params(&mut self) -> Result<Vec<String>, String> {
        if !self.at(&InterfaceToken::LBracket) {
            return Ok(Vec::new());
        }
        self.pos += 1;
        let mut params = Vec::new();
        if self.at(&InterfaceToken::RBracket) {
            return Err("type parameter list is empty".to_string());
        }
        loop {
            let name = self.word("type parameter")?;
            let param = if self.at(&InterfaceToken::Colon) {
                self.pos += 1;
                let mut bounds = vec![self.word("trait bound")?];
                while self.peek_word("+") {
                    self.pos += 1;
                    bounds.push(self.word("trait bound")?);
                }
                format!("{name}: {}", bounds.join(" + "))
            } else {
                name
            };
            params.push(param);
            if self.at(&InterfaceToken::Comma) {
                self.pos += 1;
                continue;
            }
            break;
        }
        self.expect_token(InterfaceToken::RBracket, "`]` after type parameters")?;
        Ok(params)
    }

    fn parse_params(&mut self) -> Result<Vec<InterfaceParam>, String> {
        self.expect_token(InterfaceToken::LParen, "`(` before parameters")?;
        if self.at(&InterfaceToken::RParen) {
            self.pos += 1;
            return Ok(Vec::new());
        }
        let mut params = Vec::new();
        loop {
            let name = self.word("parameter name")?;
            self.expect_token(InterfaceToken::Colon, "`:` after parameter name")?;
            let mode = if self.peek_word("mut") {
                self.pos += 1;
                self.expect_word("ref")?;
                InterfaceParamMode::MutRef
            } else if self.peek_word("ref") {
                self.pos += 1;
                InterfaceParamMode::Ref
            } else if self.peek_word("value") {
                self.pos += 1;
                InterfaceParamMode::Value
            } else {
                return Err("expected parameter mode `value`, `ref`, or `mut ref`".to_string());
            };
            let ty = self.parse_type()?;
            params.push(InterfaceParam { name, mode, ty });
            if self.at(&InterfaceToken::Comma) {
                self.pos += 1;
                continue;
            }
            break;
        }
        self.expect_token(InterfaceToken::RParen, "`)` after parameters")?;
        Ok(params)
    }

    fn parse_clause_group(&mut self, keyword: &str) -> Result<Option<Vec<String>>, String> {
        if !self.peek_word(keyword) {
            return Ok(None);
        }
        self.pos += 1;
        self.expect_token(InterfaceToken::LParen, "`(` after clause group name")?;
        let mut clauses = Vec::new();
        if !self.at(&InterfaceToken::RParen) {
            loop {
                clauses.push(self.string("quoted clause text")?);
                if self.at(&InterfaceToken::Comma) {
                    self.pos += 1;
                    continue;
                }
                break;
            }
        }
        self.expect_token(InterfaceToken::RParen, "`)` after clauses")?;
        Ok(Some(clauses))
    }
}

fn parse_interface_item(tokens: &[InterfaceToken]) -> Result<InterfaceItem, String> {
    let mut parser = InterfaceParser::new(tokens);
    let visible = if parser.peek_word("pub") {
        parser.pos += 1;
        true
    } else {
        false
    };
    let keyword = parser.word("interface item keyword")?;
    let item = match keyword.as_str() {
        "struct" => {
            let name = parser.word("struct name")?;
            let type_params = parser.parse_type_params()?;
            parser.expect_word("fields")?;
            parser.expect_token(InterfaceToken::LParen, "`(` before fields")?;
            let mut fields = Vec::new();
            if !parser.at(&InterfaceToken::RParen) {
                loop {
                    let field_visible = if parser.peek_word("pub") {
                        parser.pos += 1;
                        true
                    } else {
                        false
                    };
                    let field_name = parser.word("field name")?;
                    parser.expect_token(InterfaceToken::Colon, "`:` after field name")?;
                    let ty = parser.parse_type()?;
                    fields.push(InterfaceField {
                        name: field_name,
                        ty,
                        visible: field_visible,
                    });
                    if parser.at(&InterfaceToken::Comma) {
                        parser.pos += 1;
                        continue;
                    }
                    break;
                }
            }
            parser.expect_token(InterfaceToken::RParen, "`)` after fields")?;
            InterfaceItem::Struct {
                name,
                type_params,
                fields,
            }
        }
        "enum" => {
            let name = parser.word("enum name")?;
            let type_params = parser.parse_type_params()?;
            parser.expect_word("variants")?;
            parser.expect_token(InterfaceToken::LParen, "`(` before variants")?;
            let mut variants = Vec::new();
            if !parser.at(&InterfaceToken::RParen) {
                loop {
                    let variant_name = parser.word("variant name")?;
                    let fields = if parser.at(&InterfaceToken::LParen) {
                        parser.pos += 1;
                        parser
                            .parse_type_list(InterfaceToken::RParen, "`)` after variant fields")?
                    } else {
                        Vec::new()
                    };
                    variants.push(InterfaceVariant {
                        name: variant_name,
                        fields,
                    });
                    if parser.at(&InterfaceToken::Comma) {
                        parser.pos += 1;
                        continue;
                    }
                    break;
                }
            }
            parser.expect_token(InterfaceToken::RParen, "`)` after variants")?;
            InterfaceItem::Enum {
                name,
                type_params,
                variants,
            }
        }
        "trait" => {
            let name = parser.word("trait name")?;
            parser.expect_word("methods")?;
            parser.expect_token(InterfaceToken::LParen, "`(` before trait methods")?;
            let mut methods = Vec::new();
            if !parser.at(&InterfaceToken::RParen) {
                loop {
                    parser.expect_word("def")?;
                    let method_name = parser.word("trait method name")?;
                    let type_params = parser.parse_type_params()?;
                    let params = parser.parse_params()?;
                    parser.expect_token(InterfaceToken::Arrow, "`->` before return type")?;
                    let ret_ty = parser.parse_type()?;
                    methods.push(InterfaceTraitMethod {
                        name: method_name,
                        type_params,
                        params,
                        ret_ty,
                    });
                    if parser.at(&InterfaceToken::Comma) {
                        parser.pos += 1;
                        continue;
                    }
                    break;
                }
            }
            parser.expect_token(InterfaceToken::RParen, "`)` after trait methods")?;
            InterfaceItem::Trait { name, methods }
        }
        "impl" => {
            let trait_name = parser.word("impl trait name")?;
            parser.expect_word("for")?;
            let type_name = parser.word("impl target type")?;
            let type_params = parser.parse_type_params()?;
            InterfaceItem::Impl {
                trait_name,
                type_name,
                type_params,
            }
        }
        "def" => {
            let full_name = parser.word("function name")?;
            let type_params = parser.parse_type_params()?;
            let params = parser.parse_params()?;
            parser.expect_token(InterfaceToken::Arrow, "`->` before return type")?;
            let ret_ty = parser.parse_type()?;
            parser.expect_word("symbol")?;
            let symbol = parser.word("symbol name")?;
            let export_abi = if parser.peek_word("export") {
                parser.pos += 1;
                Some(parser.string("quoted export ABI")?)
            } else {
                None
            };
            let requires = parser.parse_clause_group("requires")?.unwrap_or_default();
            let ensures = parser.parse_clause_group("ensures")?.unwrap_or_default();
            if let Some((owner, name)) = full_name.split_once('.') {
                let owner = owner.to_string();
                let name = name.to_string();
                if params.first().is_some_and(|param| param.name == "self") {
                    InterfaceItem::Method {
                        owner,
                        name,
                        symbol,
                        export_abi,
                        type_params,
                        params,
                        ret_ty,
                        requires,
                        ensures,
                    }
                } else {
                    InterfaceItem::AssociatedFunction {
                        owner,
                        name,
                        symbol,
                        export_abi,
                        type_params,
                        params,
                        ret_ty,
                        requires,
                        ensures,
                    }
                }
            } else {
                InterfaceItem::Function {
                    name: full_name,
                    visible,
                    symbol,
                    export_abi,
                    type_params,
                    params,
                    ret_ty,
                    requires,
                    ensures,
                }
            }
        }
        "const" => {
            let name = parser.word("constant name")?;
            parser.expect_token(InterfaceToken::Colon, "`:` after constant name")?;
            let ty = parser.parse_type()?;
            parser.expect_token(InterfaceToken::Eq, "`=` before constant value")?;
            let value = match parser.bump() {
                Some(InterfaceToken::Str(value)) => format!("{value:?}"),
                Some(InterfaceToken::Word(value)) if value == "true" || value == "false" => {
                    value.clone()
                }
                Some(InterfaceToken::Word(value)) => value
                    .parse::<i64>()
                    .map_err(|_| "invalid constant value".to_string())?
                    .to_string(),
                _ => return Err("expected constant value".to_string()),
            };
            InterfaceItem::Constant { name, ty, value }
        }
        "extern" => {
            let abi = parser.string("quoted extern ABI")?;
            let name = parser.word("extern name")?;
            parser.expect_token(InterfaceToken::LParen, "`(` before extern parameters")?;
            let params =
                parser.parse_type_list(InterfaceToken::RParen, "`)` after extern parameters")?;
            parser.expect_token(InterfaceToken::Arrow, "`->` before extern return type")?;
            let ret_ty = parser.parse_type()?;
            InterfaceItem::Extern {
                name,
                abi,
                params,
                ret_ty,
            }
        }
        other => return Err(format!("unknown interface item `{other}`")),
    };
    parser.finish()?;
    Ok(item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser;
    use crate::resolve::{self, ModuleImport, ModuleInput};

    fn interfaces_for(source: &str) -> Vec<ModuleInterface> {
        crate::compile_to_hir(source, "<interface-test>")
            .expect("source compiles")
            .interfaces
    }

    fn module_input(
        name: &str,
        source_text: &str,
        source_id: u32,
        is_entry: bool,
        imports: &[&str],
    ) -> ModuleInput {
        module_input_with_edges(
            name,
            source_text,
            source_id,
            is_entry,
            &imports
                .iter()
                .map(|module| (*module, false))
                .collect::<Vec<_>>(),
        )
    }

    fn module_input_with_edges(
        name: &str,
        source_text: &str,
        source_id: u32,
        is_entry: bool,
        imports: &[(&str, bool)],
    ) -> ModuleInput {
        let tokens = crate::lexer::lex_with_source(source_text, source_id).expect("lex");
        let program = parser::parse(&tokens).expect("parse");
        ModuleInput {
            name: name.to_string(),
            source: source_id,
            is_entry,
            program,
            imports: imports
                .iter()
                .map(|(module, visible)| ModuleImport {
                    module: (*module).to_string(),
                    alias: None,
                    visible: *visible,
                    span: crate::diag::Span::with_source(source_id, 1, 1),
                })
                .collect(),
        }
    }

    fn synthetic_interface(
        module: &str,
        imports: &[&str],
        constant: Option<(&str, &str)>,
    ) -> ModuleInterface {
        let mut imports: Vec<String> = imports.iter().map(|name| name.to_string()).collect();
        imports.sort();
        let items = constant
            .map(|(name, value)| InterfaceItem::Constant {
                name: name.to_string(),
                ty: "Int".to_string(),
                value: value.to_string(),
            })
            .into_iter()
            .collect();
        let mut interface = ModuleInterface {
            module: module.to_string(),
            imports,
            re_exports: Vec::new(),
            items,
            fingerprint: String::new(),
        };
        interface.fingerprint = interface.computed_fingerprint();
        interface.validate().expect("synthetic interface validates");
        interface
    }

    fn sample_source() -> &'static str {
        r#"module app
pub const LIMIT: Int = 10
pub const GREETING: Str = "hi\n"
pub struct Box[T]:
    value: T
pub enum Maybe[T]:
    Some(T)
    None
struct Secret:
    n: Int
def hidden(x: Int) -> Int:
    return x + 1
extern "C":
    def puts(s: Str) -> Int
export "C" def c_entry(x: Int) -> Int:
    return x
pub def Box.get[T](self: ref Box[T], fallback: T) -> T:
    return fallback
pub def Box.make[T](x: T) -> Box[T]:
    return Box[T](x)
def main():
    print(1)
"#
    }

    #[test]
    fn builds_canonical_public_interface_with_fingerprint() {
        let interfaces = interfaces_for(sample_source());
        assert_eq!(interfaces.len(), 1);
        let interface = &interfaces[0];
        assert_eq!(interface.module, "app");
        assert!(interface.imports.is_empty());
        interface.validate().expect("canonical interface validates");
        assert!(interface.fingerprint.starts_with(FINGERPRINT_PREFIX));
        assert_eq!(interface.fingerprint.len(), FINGERPRINT_PREFIX.len() + 32);
        let rendered = interface.render();
        assert!(rendered.starts_with(INTERFACE_FORMAT));
        assert!(rendered.contains("module app\n"));
        assert!(rendered.contains("pub const GREETING: Str = \"hi\\n\"\n"));
        assert!(rendered.contains("pub const LIMIT: Int = 10\n"));
        assert!(rendered.contains("pub struct Box[T] fields(value: T)\n"));
        assert!(rendered.contains("pub enum Maybe[T] variants(Some(T), None)\n"));
        assert!(rendered.contains(
            "pub def Box.get[T](self: ref Box[T], fallback: value T) -> T symbol octo_fn_Box.get\n"
        ));
        assert!(
            rendered
                .contains("pub def Box.make[T](x: value T) -> Box[T] symbol octo_fn_Box.make\n")
        );
        assert!(
            rendered
                .contains("def c_entry(x: value Int) -> Int symbol octo_fn_c_entry export \"C\"\n")
        );
        assert!(rendered.contains("extern \"C\" puts(Str) -> Int\n"));
        assert!(!rendered.contains("Secret"));
        assert!(!rendered.contains("hidden"));
        assert!(!rendered.contains("def main"));
    }

    #[test]
    fn generic_template_body_edits_stay_out_of_interfaces_and_fingerprints() {
        let body_a = r#"module app
pub def pick[T](a: T, b: T) -> T:
    return a

def main():
    return
"#;
        let body_b = r#"module app
pub def pick[T](a: T, b: T) -> T:
    if True:
        return b
    return a

def main():
    return
"#;
        let base = interfaces_for(body_a);
        let changed = interfaces_for(body_b);
        assert_eq!(base, changed);
        let rendered = base[0].render();
        assert!(
            rendered.contains("pub def pick[T](a: value T, b: value T) -> T symbol octo_fn_pick\n")
        );
        assert!(!rendered.contains("return a"));
        assert!(!rendered.contains("return b"));
        assert!(!rendered.contains("template "));

        let renamed_param = r#"module app
pub def pick[T](left: T, b: T) -> T:
    return left

def main():
    return
"#;
        assert_ne!(interfaces_for(renamed_param), base);
        let changed_contract = r#"module app
pub def pick[T](a: T, b: T) -> T:
    requires True
    return a

def main():
    return
"#;
        assert_ne!(interfaces_for(changed_contract), base);
    }

    #[test]
    fn fingerprints_are_deterministic_and_body_comment_and_order_insensitive() {
        let base = interfaces_for(sample_source());
        let baseline = &base[0];

        let changed_body = r#"module app
pub const LIMIT: Int = 10
pub const GREETING: Str = "hi\n"
pub struct Box[T]:
    value: T
pub enum Maybe[T]:
    Some(T)
    None
struct Secret:
    n: Int
def hidden(x: Int) -> Int:
    return x + 999
extern "C":
    def puts(s: Str) -> Int
export "C" def c_entry(x: Int) -> Int:
    return x * 2
pub def Box.get[T](self: ref Box[T], fallback: T) -> T:
    return fallback
pub def Box.make[T](x: T) -> Box[T]:
    return Box[T](x)
# comment in a private body
def main():
    print(2)
"#;
        assert_eq!(interfaces_for(changed_body), base);

        let reordered = r#"module app
pub const GREETING: Str = "hi\n"
pub const LIMIT: Int = 10
pub enum Maybe[T]:
    Some(T)
    None
pub struct Box[T]:
    value: T
struct Secret:
    n: Int
extern "C":
    def puts(s: Str) -> Int
export "C" def c_entry(x: Int) -> Int:
    return x
def hidden(x: Int) -> Int:
    return x + 1
def main():
    print(1)
pub def Box.make[T](x: T) -> Box[T]:
    return Box[T](x)
pub def Box.get[T](self: ref Box[T], fallback: T) -> T:
    return fallback
"#;
        assert_eq!(interfaces_for(reordered), base);

        let changed_public =
            sample_source().replace("pub const LIMIT: Int = 10", "pub const LIMIT: Int = 11");
        let changed = interfaces_for(&changed_public);
        assert_ne!(changed[0].fingerprint, baseline.fingerprint);
        assert_ne!(changed[0].render(), baseline.render());
        changed[0].validate().expect("changed interface validates");
    }

    #[test]
    fn tracks_struct_field_visibility_in_render_and_fingerprint() {
        let source = r#"module app
pub struct Point:
    pub x: Int
    hidden: Bool

pub def make() -> Point:
    return Point(1, True)

def main():
    print(0)
"#;
        let interfaces = interfaces_for(source);
        let interface = &interfaces[0];
        let rendered = interface.render();
        assert!(rendered.contains("pub struct Point fields(pub x: Int, hidden: Bool)\n"));
        let changed_source = source.replace("    pub x: Int", "    x: Int");
        let changed = interfaces_for(&changed_source);
        assert_ne!(changed[0].fingerprint, interface.fingerprint);
        assert_ne!(changed[0].render(), interface.render());
        changed[0].validate().expect("changed interface validates");
    }

    #[test]
    fn tracks_public_contract_signatures_in_render_and_fingerprint() {
        let source = r#"module app
pub struct Point:
    pub x: Int

pub def clamp(x: Int, lo: Int, hi: Int) -> Int:
    requires lo <= hi
    ensures lo <= result and result <= hi
    if x < lo:
        return lo
    elif x > hi:
        return hi
    else:
        return x

pub def Point.checked(self: ref Point) -> Int:
    requires self.x >= 0
    ensures result >= 0
    return self.x

pub def Point.zero() -> Int:
    requires True
    ensures result == 0
    return 0

def hidden(x: Int) -> Int:
    requires x >= 0
    ensures result >= 0
    return x

def main():
    print(clamp(3, 0, 10))
"#;
        let interface = &interfaces_for(source)[0];
        let rendered = interface.render();
        assert!(rendered.contains(
            "pub def clamp(x: value Int, lo: value Int, hi: value Int) -> Int symbol octo_fn_clamp requires(\"lo <= hi\") ensures(\"lo <= result and result <= hi\")\n"
        ));
        assert!(rendered.contains(
            "pub def Point.checked(self: ref Point) -> Int symbol octo_fn_Point.checked requires(\"self.x >= 0\") ensures(\"result >= 0\")\n"
        ));
        assert!(rendered.contains(
            "pub def Point.zero() -> Int symbol octo_fn_Point.zero requires(\"true\") ensures(\"result == 0\")\n"
        ));
        assert!(!rendered.contains("hidden"));
        interface.validate().expect("contract interface validates");

        let changed_body = source.replace("return lo", "return lo # body comment");
        assert_eq!(interfaces_for(&changed_body)[0], *interface);

        let changed_requires = source.replace("requires lo <= hi", "requires lo < hi");
        let changed = interfaces_for(&changed_requires);
        assert_ne!(changed[0].fingerprint, interface.fingerprint);
        assert_ne!(changed[0].render(), interface.render());
        changed[0]
            .validate()
            .expect("changed contract interface validates");
    }

    #[test]
    fn parses_canonical_interface_text_round_trip() {
        let contract_source = r#"module app
pub def clamp(x: Int, lo: Int, hi: Int) -> Int:
    requires lo <= hi
    ensures lo <= result and result <= hi
    if x < lo:
        return lo
    elif x > hi:
        return hi
    else:
        return x

def main():
    print(clamp(3, 0, 10))
"#;
        for source in [sample_source(), contract_source] {
            let interface = &interfaces_for(source)[0];
            let text = interface.render();
            let parsed = ModuleInterface::parse(&text).expect("canonical text parses");
            assert_eq!(&parsed, interface);
            assert_eq!(parsed.render(), text);
            let without_newline = text.strip_suffix('\n').unwrap();
            assert_eq!(
                ModuleInterface::parse(without_newline).expect("missing final newline is accepted"),
                *interface
            );
        }

        let base = r#"module base
pub const LIMIT: Int = 3
pub struct Bag:
    pub n: Int
pub def make(n: Int) -> Bag:
    requires n >= 0
    return Bag(n)
"#;
        let mid = r#"module mid
pub import "base.octo"
"#;
        let app = r#"module app
import "mid.octo"
def main():
    b = make(2)
    print(b.n + LIMIT)
"#;
        let sources = vec![
            "app.octo".to_string(),
            "mid.octo".to_string(),
            "base.octo".to_string(),
        ];
        let modules = vec![
            module_input("app", app, 0, true, &["mid"]),
            module_input_with_edges("mid", mid, 1, false, &[("base", true)]),
            module_input("base", base, 2, false, &[]),
        ];
        let program = resolve::resolve_modules(&modules, &sources).expect("modules compile");
        for interface in &program.interfaces {
            let text = interface.render();
            let parsed = ModuleInterface::parse(&text).expect("module text parses");
            assert_eq!(&parsed, interface);
            assert_eq!(parsed.render(), text);
        }
    }

    #[test]
    fn rejects_malformed_or_tampered_interface_text() {
        let interface = &interfaces_for(sample_source())[0];
        let text = interface.render();

        let v3 = text.replacen(INTERFACE_FORMAT, "octo-module-interface-v3", 1);
        assert!(ModuleInterface::parse(&v3).is_err());

        let tampered = text.replace(
            &interface.fingerprint,
            &format!("{FINGERPRINT_PREFIX}{:032x}", 0u128),
        );
        assert!(ModuleInterface::parse(&tampered).is_err());

        let noncanonical = text.replace("module app\n", "module  app\n");
        assert!(ModuleInterface::parse(&noncanonical).is_err());

        let malformed = text.replace("pub const LIMIT: Int = 10\n", "pub const LIMIT == 10\n");
        assert!(ModuleInterface::parse(&malformed).is_err());

        assert!(ModuleInterface::parse("").is_err());
        assert!(ModuleInterface::parse("octo-module-interface-v4\n").is_err());
    }

    #[test]
    fn tracks_module_imports_and_public_visibility() {
        let lib = r#"module lib
pub struct Bag:
    pub n: Int
pub def make(n: Int) -> Bag:
    return Bag(n)
struct Secret:
    x: Int
def hidden() -> Int:
    return 1
"#;
        let app = r#"module app
def main():
    b = make(1)
    print(b.n)
"#;
        let modules = vec![
            module_input("app", app, 0, true, &["lib"]),
            module_input("lib", lib, 1, false, &[]),
        ];
        let sources = vec!["app.octo".to_string(), "lib.octo".to_string()];
        let program = resolve::resolve_modules(&modules, &sources).expect("modules compile");
        let interfaces = &program.interfaces;
        assert_eq!(
            interfaces
                .iter()
                .map(|i| i.module.as_str())
                .collect::<Vec<_>>(),
            vec!["app", "lib"]
        );
        let app_interface = interfaces.iter().find(|i| i.module == "app").unwrap();
        let lib_interface = interfaces.iter().find(|i| i.module == "lib").unwrap();
        assert_eq!(app_interface.imports, vec!["lib".to_string()]);
        assert!(app_interface.items.is_empty());
        assert!(lib_interface.imports.is_empty());
        let lib_render = lib_interface.render();
        assert!(lib_render.contains("pub struct Bag fields(pub n: Int)\n"));
        assert!(
            lib_render.contains("pub def make(n: value Int) -> Bag symbol octo_fn_m3_lib_make\n")
        );
        assert!(!lib_render.contains("Secret"));
        assert!(!lib_render.contains("hidden"));
    }

    #[test]
    fn tracks_public_reexports_transitively_and_fingerprint() {
        let base = r#"module base
pub const LIMIT: Int = 3
pub struct Bag:
    pub n: Int
pub def make(n: Int) -> Bag:
    return Bag(n)
def secret() -> Int:
    return 1
"#;
        let mid = r#"module mid
pub import "base.octo"
pub def own() -> Int:
    return LIMIT
"#;
        let app = r#"module app
import "mid.octo"
def main():
    b = make(2)
    print(b.n + LIMIT + own())
"#;
        let sources = vec![
            "app.octo".to_string(),
            "mid.octo".to_string(),
            "base.octo".to_string(),
        ];
        let modules = vec![
            module_input("app", app, 0, true, &["mid"]),
            module_input_with_edges("mid", mid, 1, false, &[("base", true)]),
            module_input("base", base, 2, false, &[]),
        ];
        let program = resolve::resolve_modules(&modules, &sources).expect("modules compile");
        let interfaces = &program.interfaces;
        let mid_interface = interfaces.iter().find(|i| i.module == "mid").unwrap();
        let app_interface = interfaces.iter().find(|i| i.module == "app").unwrap();
        assert!(app_interface.re_exports.is_empty());
        assert_eq!(mid_interface.re_exports.len(), 3);
        assert!(
            mid_interface
                .re_exports
                .iter()
                .all(|entry| entry.source == "base")
        );
        let mid_render = mid_interface.render();
        assert!(mid_render.contains("reexport base pub const LIMIT: Int = 3\n"));
        assert!(mid_render.contains("reexport base pub struct Bag fields(pub n: Int)\n"));
        assert!(mid_render.contains(
            "reexport base pub def make(n: value Int) -> Bag symbol octo_fn_m4_base_make\n"
        ));
        assert!(!mid_render.contains("secret"));

        let changed_base = base.replace("pub const LIMIT: Int = 3", "pub const LIMIT: Int = 4");
        let changed_sources = vec![
            "app.octo".to_string(),
            "mid.octo".to_string(),
            "base.octo".to_string(),
        ];
        let changed_modules = vec![
            module_input("app", app, 0, true, &["mid"]),
            module_input_with_edges("mid", mid, 1, false, &[("base", true)]),
            module_input("base", &changed_base, 2, false, &[]),
        ];
        let changed =
            resolve::resolve_modules(&changed_modules, &changed_sources).expect("changed");
        let changed_mid = changed
            .interfaces
            .iter()
            .find(|i| i.module == "mid")
            .unwrap();
        assert_ne!(changed_mid.fingerprint, mid_interface.fingerprint);
        assert_ne!(changed_mid.render(), mid_interface.render());
        changed_mid.validate().expect("changed mid validates");

        let non_reexport_modules = vec![
            module_input("app", app, 0, true, &["mid"]),
            module_input("mid", mid, 1, false, &["base"]),
            module_input("base", base, 2, false, &[]),
        ];
        assert!(
            resolve::resolve_modules(&non_reexport_modules, &sources).is_err(),
            "non-pub import must not re-export base names"
        );
    }

    #[test]
    fn validation_rejects_tampered_or_unsorted_interfaces() {
        let interfaces = interfaces_for(sample_source());
        let original = interfaces[0].clone();
        original.validate().expect("original validates");

        let mut bad_fingerprint = original.clone();
        bad_fingerprint.fingerprint = format!("{FINGERPRINT_PREFIX}{:032x}", 0u128);
        assert!(bad_fingerprint.validate().is_err());

        let mut unsorted_imports = original.clone();
        unsorted_imports.imports = vec!["z".to_string(), "a".to_string()];
        unsorted_imports.fingerprint = unsorted_imports.computed_fingerprint();
        assert!(unsorted_imports.validate().is_err());

        let mut duplicate_imports = original.clone();
        duplicate_imports.imports = vec!["a".to_string(), "a".to_string()];
        duplicate_imports.fingerprint = duplicate_imports.computed_fingerprint();
        assert!(duplicate_imports.validate().is_err());

        let mut unsorted_items = original.clone();
        unsorted_items.items.reverse();
        unsorted_items.fingerprint = unsorted_items.computed_fingerprint();
        assert!(unsorted_items.validate().is_err());

        let mut duplicate_items = original.clone();
        duplicate_items.items.push(original.items[0].clone());
        duplicate_items.items.sort_by_key(InterfaceItem::sort_key);
        duplicate_items.fingerprint = duplicate_items.computed_fingerprint();
        assert!(duplicate_items.validate().is_err());

        let mut empty_module = original.clone();
        empty_module.module.clear();
        empty_module.fingerprint = empty_module.computed_fingerprint();
        assert!(empty_module.validate().is_err());
    }

    #[test]
    fn cache_identity_tracks_own_and_dependency_interfaces() {
        fn identities(app: &str, lib: &str) -> (String, String) {
            let sources = vec!["app.octo".to_string(), "lib.octo".to_string()];
            let modules = vec![
                module_input("app", app, 0, true, &["lib"]),
                module_input("lib", lib, 1, false, &[]),
            ];
            let program = resolve::resolve_modules(&modules, &sources).expect("modules compile");
            (
                cache_identity(&program.interfaces, "app"),
                cache_identity(&program.interfaces, "lib"),
            )
        }
        let app = "module app\nimport \"lib.octo\"\ndef main():\n    print(f())\n";
        let lib = "module lib\npub def f() -> Int:\n    return 1\n";
        let lib_body = "module lib\npub def f() -> Int:\n    return 2\n";
        let lib_new_public =
            "module lib\npub def f() -> Int:\n    return 1\npub def g() -> Int:\n    return 3\n";
        let lib_new_contract = "module lib\npub def f() -> Int:\n    requires True\n    return 1\n";

        let (base_app, base_lib) = identities(app, lib);
        assert!(base_app.contains("iface octo-iface-v6:"));
        assert!(base_app.contains("import lib octo-iface-v6:"));
        assert!(base_lib.contains("iface octo-iface-v6:"));

        // Changing a public body changes neither fingerprint, so neither
        // cache identity changes.
        let (body_app, body_lib) = identities(app, lib_body);
        assert_eq!(body_app, base_app);
        assert_eq!(body_lib, base_lib);

        // Changing the public interface changes the lib identity and the
        // importing app identity even though app source is unchanged.
        let (new_app, new_lib) = identities(app, lib_new_public);
        assert_ne!(new_lib, base_lib);
        assert_ne!(new_app, base_app);
        assert!(new_app.contains(&new_lib["iface ".len()..new_lib.find('\n').unwrap()]));

        // Changing only a public contract clause changes the lib interface
        // fingerprint and therefore the importing app cache identity too.
        let (contract_app, contract_lib) = identities(app, lib_new_contract);
        assert_ne!(contract_lib, base_lib);
        assert_ne!(contract_app, base_app);
        assert!(
            contract_app.contains(&contract_lib["iface ".len()..contract_lib.find('\n').unwrap()])
        );
    }

    #[test]
    fn dependency_trace_is_ordered_deduped_and_detects_cycles_and_missing() {
        let base = synthetic_interface("base", &[], None);
        let prelude = synthetic_interface("prelude", &[], None);
        let mid = synthetic_interface("mid", &["base", "prelude"], None);
        let zebra = synthetic_interface("zebra", &["base"], None);
        let app = synthetic_interface("app", &["mid", "zebra"], None);
        let interfaces = vec![
            app.clone(),
            mid.clone(),
            zebra,
            base.clone(),
            prelude.clone(),
        ];
        let trace = dependency_trace(&interfaces, "app").expect("acyclic trace");
        let names: Vec<&str> = trace.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["base", "prelude", "mid", "zebra"]);
        assert!(
            trace
                .iter()
                .any(|(name, fp)| name == "base" && fp == &base.fingerprint)
        );
        assert!(
            trace
                .iter()
                .any(|(name, fp)| name == "prelude" && fp == &prelude.fingerprint)
        );
        assert!(
            trace
                .iter()
                .any(|(name, fp)| name == "mid" && fp == &mid.fingerprint)
        );
        assert!(dependency_trace(&interfaces, "base").unwrap().is_empty());

        let missing = synthetic_interface("uses_missing", &["ghost"], None);
        let mut with_missing = interfaces.clone();
        with_missing.push(missing);
        assert_eq!(
            dependency_trace(&with_missing, "uses_missing").unwrap(),
            vec![("ghost".to_string(), "missing".to_string())]
        );

        let cycle_a = synthetic_interface("cycle_a", &["cycle_b"], None);
        let cycle_b = synthetic_interface("cycle_b", &["cycle_a"], None);
        let cyclic = vec![cycle_a, cycle_b];
        let error = dependency_trace(&cyclic, "cycle_a").unwrap_err();
        assert!(error.contains("cycle"), "{error}");
        assert!(module_query_key(&cyclic, "cycle_a").is_err());
        assert!(module_query_key(&interfaces, "absent").is_err());
        assert!(
            cache_identity(&cyclic, "cycle_a").contains("dep-cycle"),
            "cache identity must stay total on cycles"
        );
    }

    #[test]
    fn module_query_keys_track_transitive_interface_changes() {
        let base = synthetic_interface("base", &[], Some(("LIMIT", "1")));
        let mid = synthetic_interface("mid", &["base"], None);
        let app = synthetic_interface("app", &["mid"], None);
        let interfaces = vec![app.clone(), mid, base.clone()];
        let key = module_query_key(&interfaces, "app").unwrap();
        assert!(key.contains(&format!("query {}\n", app.fingerprint)));
        assert!(key.contains(&format!("dep base {}\n", base.fingerprint)));
        assert!(key.contains("dep mid "));

        // Changing only the transitive base interface changes app's ordered
        // query key and cache identity even though mid and app are unchanged.
        let base_changed = synthetic_interface("base", &[], Some(("LIMIT", "2")));
        let changed = vec![app.clone(), interfaces[1].clone(), base_changed.clone()];
        let changed_key = module_query_key(&changed, "app").unwrap();
        assert_ne!(key, changed_key);
        assert!(changed_key.contains(&format!("dep base {}\n", base_changed.fingerprint)));
        assert_ne!(
            cache_identity(&interfaces, "app"),
            cache_identity(&changed, "app")
        );

        // Unchanged interfaces produce byte-identical ordered keys.
        assert_eq!(key, module_query_key(&interfaces, "app").unwrap());
    }

    #[test]
    fn interface_artifacts_authenticate_digest_and_dependency_closure() {
        let base = synthetic_interface("base", &[], None);
        let app = synthetic_interface("app", &["base"], None);
        let interfaces = vec![app.clone(), base.clone()];
        let trace = dependency_trace(&interfaces, "app").unwrap();
        let artifact = InterfaceArtifact::new(app.clone(), trace.clone()).unwrap();
        let text = artifact.render();
        assert!(text.starts_with(INTERFACE_ARTIFACT_FORMAT));
        assert!(text.contains("digest octo-iface-artifact-v1:"));
        assert!(text.contains("interface\nocto-module-interface-v6\nmodule app\n"));
        let parsed = InterfaceArtifact::parse(&text).expect("artifact roundtrip");
        assert_eq!(parsed, artifact);
        assert!(parsed.matches_closure(&trace));
        assert!(!parsed.matches_closure(&[]));
        assert!(parsed.interface.validate().is_ok());
        assert!(
            InterfaceArtifact::parse(text.trim_end_matches('\n'))
                .expect("artifact accepts a missing final newline")
                == artifact
        );

        assert!(InterfaceArtifact::parse(&format!("{text}extra")).is_err());
        assert!(
            InterfaceArtifact::parse(&text.replacen("digest ", "digest 0", 1)).is_err(),
            "tampered digest must be rejected"
        );
        let tampered_trace = text.replacen("trace base ", "trace other ", 1);
        assert!(
            InterfaceArtifact::parse(&tampered_trace).is_err(),
            "tampered trace must fail digest validation"
        );
        let tampered_interface = text.replacen("module app\n", "module other\n", 1);
        assert!(
            InterfaceArtifact::parse(&tampered_interface).is_err(),
            "tampered interface text must be rejected"
        );
        assert!(InterfaceArtifact::parse("").is_err());
        assert!(
            InterfaceArtifact::parse(
                &text.replace(INTERFACE_ARTIFACT_FORMAT, "octo-interface-artifact-v2")
            )
            .is_err()
        );
        assert!(
            InterfaceArtifact::new(app.clone(), vec![("".to_string(), "x".to_string())]).is_err()
        );
        assert!(
            InterfaceArtifact::new(app, vec![("dep".to_string(), "has space".to_string())])
                .is_err()
        );
        assert!(InterfaceArtifact::new(base, vec![]).is_ok());
    }

    #[test]
    fn interface_carries_traits_impls_and_bounds() {
        let sources = vec!["main.octo".to_string()];
        let modules = vec![module_input(
            "app",
            "module app\npub trait Show:\n    def show(self: ref Self) -> Int:\n\npub trait Pick:\n    def pick[U: Show](self: ref Self, value: U) -> U:\n\npub struct Point:\n    pub x: Int\n\npub struct Box[T: Show]:\n    pub value: T\n\nimpl Show for Point:\n    def Point.show(self: ref Point) -> Int:\n        return self.x\n\nimpl[T: Show] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        return 1\n\npub def describe[T: Show](v: ref T) -> Int:\n    return v.show()\n\ndef main():\n    return\n",
            0,
            true,
            &[],
        )];
        let program = resolve::resolve_modules(&modules, &sources).expect("traits resolve");
        let app = program
            .interfaces
            .iter()
            .find(|iface| iface.module == "app")
            .expect("app interface");
        assert!(
            app.render()
                .contains("pub trait Show methods(def show(self: ref Self) -> Int)")
        );
        assert!(app.render().contains(
            "pub trait Pick methods(def pick[U: Show](self: ref Self, value: value U) -> U)"
        ));
        assert!(app.render().contains("impl Show for Point"));
        assert!(app.render().contains("impl Show for Box[T: Show]"));
        assert!(app.render().contains("def describe[T: Show]"));
        let parsed = ModuleInterface::parse(&app.render()).expect("interface parses canonically");
        assert_eq!(&parsed, app);
    }
}
