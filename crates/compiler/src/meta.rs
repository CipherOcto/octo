//! Compile-time reflection schema for declarations (C2.1, D459).
//!
//! This module owns the closed, versioned declaration-metadata schema used by
//! future derive expansion and expansion manifests. It records declaration
//! names, type spellings, visibility, spans, and declared attributes only;
//! function/test bodies, constant expressions, and contract clauses are never
//! included. Canonical encoding goes through `schema::CanonicalRecord`.

use crate::ast::{self, TypeAnn, TypeAnnKind};
use crate::diag::Span;
use crate::schema::{CanonicalRecord, CanonicalValue};

/// Version string for the reflection schema record.
pub const REFLECTION_SCHEMA_VERSION: &str = "octo-reflect-v1";

/// Top-level declaration kind recorded in the reflection schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeclKind {
    Const,
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Test,
}

impl DeclKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DeclKind::Const => "const",
            DeclKind::Function => "function",
            DeclKind::Struct => "struct",
            DeclKind::Enum => "enum",
            DeclKind::Trait => "trait",
            DeclKind::Impl => "impl",
            DeclKind::Test => "test",
        }
    }
}

/// One declared attribute with its canonical argument spellings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrInfo {
    pub name: String,
    pub args: Vec<String>,
    pub span: Span,
}

/// One struct field declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInfo {
    pub name: String,
    pub ty: String,
    pub visible: bool,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One enum variant declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantInfo {
    pub name: String,
    pub fields: Vec<String>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One trait or impl method declaration (signature metadata only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodInfo {
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<(String, String)>,
    pub ret: Option<String>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One top-level declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclInfo {
    pub kind: DeclKind,
    pub name: String,
    pub visible: bool,
    pub type_params: Vec<String>,
    pub params: Vec<(String, String)>,
    pub ret: Option<String>,
    pub ty: Option<String>,
    pub impl_trait: Option<String>,
    pub impl_target: Option<String>,
    pub fields: Vec<FieldInfo>,
    pub variants: Vec<VariantInfo>,
    pub methods: Vec<MethodInfo>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// Closed reflection schema for one parsed module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectionSchema {
    pub module: Option<String>,
    pub declarations: Vec<DeclInfo>,
}

impl ReflectionSchema {
    /// Encode as the versioned canonical record with fixed field order.
    pub fn canonical_record(&self) -> CanonicalRecord {
        CanonicalRecord::new(
            REFLECTION_SCHEMA_VERSION,
            [
                (
                    "module",
                    CanonicalValue::Text(self.module.clone().unwrap_or_default()),
                ),
                (
                    "declarations",
                    CanonicalValue::List(self.declarations.iter().map(decl_value).collect()),
                ),
            ],
        )
    }

    pub fn digest_hex(&self) -> String {
        self.canonical_record().digest_hex()
    }
}

/// Build the reflection schema for a parsed program, ordered by source span.
pub fn reflect_program(program: &ast::Program, module: Option<&str>) -> ReflectionSchema {
    let mut declarations = Vec::new();
    for constant in &program.constants {
        declarations.push(DeclInfo {
            kind: DeclKind::Const,
            name: constant.name.clone(),
            visible: constant.visible,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: Some(type_text(&constant.ty)),
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&constant.attributes),
            span: constant.span,
        });
    }
    for function in &program.functions {
        declarations.push(function_decl(function));
    }
    for decl in &program.structs {
        declarations.push(DeclInfo {
            kind: DeclKind::Struct,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: decl
                .fields
                .iter()
                .map(|field| FieldInfo {
                    name: field.name.clone(),
                    ty: type_text(&field.ty),
                    visible: field.visible,
                    attributes: attr_infos(&field.attributes),
                    span: field.name_span,
                })
                .collect(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.enums {
        declarations.push(DeclInfo {
            kind: DeclKind::Enum,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: decl
                .variants
                .iter()
                .map(|variant| VariantInfo {
                    name: variant.name.clone(),
                    fields: variant.fields.iter().map(type_text).collect(),
                    attributes: attr_infos(&variant.attributes),
                    span: variant.span,
                })
                .collect(),
            methods: Vec::new(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.traits {
        declarations.push(DeclInfo {
            kind: DeclKind::Trait,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: decl
                .methods
                .iter()
                .map(|method| MethodInfo {
                    name: method.name.clone(),
                    type_params: type_param_texts(&method.type_params),
                    params: param_texts(&method.params),
                    ret: method.ret.as_ref().map(type_text),
                    attributes: Vec::new(),
                    span: method.span,
                })
                .collect(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.impls {
        declarations.push(DeclInfo {
            kind: DeclKind::Impl,
            name: format!("{} for {}", decl.trait_name, decl.type_name),
            visible: false,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: Some(decl.trait_name.clone()),
            impl_target: Some(decl.type_name.clone()),
            fields: Vec::new(),
            variants: Vec::new(),
            methods: decl
                .methods
                .iter()
                .map(|method| method_info(method))
                .collect(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for test in &program.tests {
        declarations.push(DeclInfo {
            kind: DeclKind::Test,
            name: test.name.clone(),
            visible: false,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&test.attributes),
            span: test.span,
        });
    }
    declarations.sort_by(|a, b| {
        (
            a.span.source,
            a.span.line,
            a.span.col,
            a.kind,
            a.name.as_str(),
        )
            .cmp(&(
                b.span.source,
                b.span.line,
                b.span.col,
                b.kind,
                b.name.as_str(),
            ))
    });
    ReflectionSchema {
        module: module.map(str::to_string),
        declarations,
    }
}

fn function_decl(function: &ast::Function) -> DeclInfo {
    DeclInfo {
        kind: DeclKind::Function,
        name: function.name.clone(),
        visible: function.visible,
        type_params: type_param_texts(&function.type_params),
        params: param_texts(&function.params),
        ret: function.ret.as_ref().map(type_text),
        ty: None,
        impl_trait: None,
        impl_target: None,
        fields: Vec::new(),
        variants: Vec::new(),
        methods: Vec::new(),
        attributes: attr_infos(&function.attributes),
        span: function.span,
    }
}

fn method_info(method: &ast::Function) -> MethodInfo {
    MethodInfo {
        name: method.name.clone(),
        type_params: type_param_texts(&method.type_params),
        params: param_texts(&method.params),
        ret: method.ret.as_ref().map(type_text),
        attributes: attr_infos(&method.attributes),
        span: method.span,
    }
}

fn attr_infos(attributes: &[ast::Attribute]) -> Vec<AttrInfo> {
    attributes
        .iter()
        .map(|attribute| AttrInfo {
            name: attribute.name.clone(),
            args: attribute.args.iter().map(|arg| arg.text.clone()).collect(),
            span: attribute.span,
        })
        .collect()
}

fn type_param_texts(params: &[ast::TypeParam]) -> Vec<String> {
    params
        .iter()
        .map(|param| {
            if param.bounds.is_empty() {
                param.name.clone()
            } else {
                let bounds: Vec<&str> = param
                    .bounds
                    .iter()
                    .map(|bound| bound.name.as_str())
                    .collect();
                format!("{}: {}", param.name, bounds.join(" + "))
            }
        })
        .collect()
}

fn param_texts(params: &[ast::Param]) -> Vec<(String, String)> {
    params
        .iter()
        .map(|param| (param.name.clone(), type_text(&param.ty)))
        .collect()
}

fn type_text(ty: &TypeAnn) -> String {
    match &ty.kind {
        TypeAnnKind::Name(name) => name.clone(),
        TypeAnnKind::Generic { name, args } => {
            let args: Vec<String> = args.iter().map(type_text).collect();
            format!("{}[{}]", name, args.join(", "))
        }
        TypeAnnKind::Vector { elem, lanes } => format!("Vector[{}, {lanes}]", type_text(elem)),
        TypeAnnKind::Tuple { elems } => {
            let elems: Vec<String> = elems.iter().map(type_text).collect();
            format!("({})", elems.join(", "))
        }
        TypeAnnKind::Ref { mutable, inner } => {
            if *mutable {
                format!("mut ref {}", type_text(inner))
            } else {
                format!("ref {}", type_text(inner))
            }
        }
    }
}

fn span_value(span: Span) -> CanonicalValue {
    CanonicalValue::record([
        ("source", CanonicalValue::Int(i64::from(span.source))),
        ("line", CanonicalValue::Int(i64::from(span.line))),
        ("col", CanonicalValue::Int(i64::from(span.col))),
    ])
}

fn params_value(params: &[(String, String)]) -> CanonicalValue {
    CanonicalValue::List(
        params
            .iter()
            .map(|(name, ty)| {
                CanonicalValue::record([
                    ("name", CanonicalValue::Text(name.clone())),
                    ("ty", CanonicalValue::Text(ty.clone())),
                ])
            })
            .collect(),
    )
}

fn attr_value(attr: &AttrInfo) -> CanonicalValue {
    CanonicalValue::record([
        ("name", CanonicalValue::Text(attr.name.clone())),
        (
            "args",
            CanonicalValue::List(
                attr.args
                    .iter()
                    .map(|arg| CanonicalValue::Text(arg.clone()))
                    .collect(),
            ),
        ),
        ("span", span_value(attr.span)),
    ])
}

fn attrs_value(attributes: &[AttrInfo]) -> CanonicalValue {
    CanonicalValue::List(attributes.iter().map(attr_value).collect())
}

fn decl_value(decl: &DeclInfo) -> CanonicalValue {
    CanonicalValue::record([
        ("kind", CanonicalValue::Text(decl.kind.as_str().to_string())),
        ("name", CanonicalValue::Text(decl.name.clone())),
        ("visible", CanonicalValue::Bool(decl.visible)),
        (
            "type_params",
            CanonicalValue::List(
                decl.type_params
                    .iter()
                    .map(|param| CanonicalValue::Text(param.clone()))
                    .collect(),
            ),
        ),
        ("params", params_value(&decl.params)),
        (
            "ret",
            CanonicalValue::Text(decl.ret.clone().unwrap_or_default()),
        ),
        (
            "ty",
            CanonicalValue::Text(decl.ty.clone().unwrap_or_default()),
        ),
        (
            "impl_trait",
            CanonicalValue::Text(decl.impl_trait.clone().unwrap_or_default()),
        ),
        (
            "impl_target",
            CanonicalValue::Text(decl.impl_target.clone().unwrap_or_default()),
        ),
        (
            "fields",
            CanonicalValue::List(
                decl.fields
                    .iter()
                    .map(|field| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(field.name.clone())),
                            ("ty", CanonicalValue::Text(field.ty.clone())),
                            ("visible", CanonicalValue::Bool(field.visible)),
                            ("attributes", attrs_value(&field.attributes)),
                            ("span", span_value(field.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "variants",
            CanonicalValue::List(
                decl.variants
                    .iter()
                    .map(|variant| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(variant.name.clone())),
                            (
                                "fields",
                                CanonicalValue::List(
                                    variant
                                        .fields
                                        .iter()
                                        .map(|field| CanonicalValue::Text(field.clone()))
                                        .collect(),
                                ),
                            ),
                            ("attributes", attrs_value(&variant.attributes)),
                            ("span", span_value(variant.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "methods",
            CanonicalValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(method.name.clone())),
                            (
                                "type_params",
                                CanonicalValue::List(
                                    method
                                        .type_params
                                        .iter()
                                        .map(|param| CanonicalValue::Text(param.clone()))
                                        .collect(),
                                ),
                            ),
                            ("params", params_value(&method.params)),
                            (
                                "ret",
                                CanonicalValue::Text(method.ret.clone().unwrap_or_default()),
                            ),
                            ("attributes", attrs_value(&method.attributes)),
                            ("span", span_value(method.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("attributes", attrs_value(&decl.attributes)),
        ("span", span_value(decl.span)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;

    fn parse(source: &str) -> ast::Program {
        parser::parse(&lexer::lex(source).expect("source lexes")).expect("source parses")
    }

    fn record_fields(value: &CanonicalValue) -> &[(String, CanonicalValue)] {
        match value {
            CanonicalValue::Record(fields) => fields,
            other => panic!("expected record, got {other:?}"),
        }
    }

    #[test]
    fn reflection_schema_covers_declarations_members_and_attributes() {
        let source = "module app\n\n@derive(Eq, Show)\n@doc(\"point\")\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n\n@flags\nenum Shape:\n    @unit\n    Dot\n    Line(Int, Int)\n\n@marker\ntrait Named:\n    def name(self: ref Self) -> Int:\n\nimpl Named for Point:\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n\n@pure\nconst LIMIT: Int = 3\n\n@entry\npub def helper[T: Eq](value: T, count: Int) -> T:\n    return value\n\n@smoke\ntest \"main\":\n    assert LIMIT > 0\n";
        let program = parse(source);
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        assert_eq!(schema.module.as_deref(), Some("app"));
        let kinds: Vec<DeclKind> = schema.declarations.iter().map(|d| d.kind).collect();
        assert_eq!(
            kinds,
            vec![
                DeclKind::Struct,
                DeclKind::Enum,
                DeclKind::Trait,
                DeclKind::Impl,
                DeclKind::Const,
                DeclKind::Function,
                DeclKind::Test,
            ]
        );
        let point = &schema.declarations[0];
        assert!(point.visible);
        assert_eq!(point.attributes.len(), 2);
        assert_eq!(point.attributes[0].name, "derive");
        assert_eq!(point.attributes[0].args, vec!["Eq", "Show"]);
        assert_eq!(point.fields[0].attributes[0].args, vec!["0", "10"]);
        let shape = &schema.declarations[1];
        assert_eq!(shape.attributes[0].name, "flags");
        assert_eq!(shape.variants[1].fields, vec!["Int", "Int"]);
        assert_eq!(shape.variants[0].attributes[0].name, "unit");
        let named = &schema.declarations[2];
        assert_eq!(named.methods[0].name, "name");
        assert_eq!(
            named.methods[0].params,
            vec![("self".to_string(), "ref Self".to_string())]
        );
        assert_eq!(named.methods[0].ret.as_deref(), Some("Int"));
        let implementation = &schema.declarations[3];
        assert_eq!(implementation.name, "Named for Point");
        assert_eq!(implementation.impl_trait.as_deref(), Some("Named"));
        assert_eq!(implementation.impl_target.as_deref(), Some("Point"));
        assert_eq!(implementation.methods[0].name, "Point.name");
        let limit = &schema.declarations[4];
        assert_eq!(limit.ty.as_deref(), Some("Int"));
        assert_eq!(limit.attributes[0].name, "pure");
        let helper = &schema.declarations[5];
        assert_eq!(helper.type_params, vec!["T: Eq"]);
        assert_eq!(
            helper.params,
            vec![
                ("value".to_string(), "T".to_string()),
                ("count".to_string(), "Int".to_string()),
            ]
        );
        assert_eq!(helper.ret.as_deref(), Some("T"));
        assert_eq!(helper.attributes[0].name, "entry");
        let smoke = &schema.declarations[6];
        assert_eq!(smoke.kind, DeclKind::Test);
        assert_eq!(smoke.name, "main");
        assert_eq!(smoke.attributes[0].name, "smoke");

        let record = schema.canonical_record();
        assert_eq!(record.version, REFLECTION_SCHEMA_VERSION);
        assert_eq!(record.encode(), schema.canonical_record().encode());
        assert_eq!(record.digest_hex().len(), 32);
        let names: Vec<&str> = record
            .fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(names, vec!["module", "declarations"]);
        let CanonicalValue::List(declarations) = &record.fields[1].1 else {
            panic!("declarations must be a list");
        };
        let decl_fields = record_fields(&declarations[0]);
        let decl_names: Vec<&str> = decl_fields.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            decl_names,
            vec![
                "kind",
                "name",
                "visible",
                "type_params",
                "params",
                "ret",
                "ty",
                "impl_trait",
                "impl_target",
                "fields",
                "variants",
                "methods",
                "attributes",
                "span",
            ]
        );
    }

    #[test]
    fn reflection_schema_ignores_bodies_and_const_values() {
        let first = parse(
            "const LIMIT: Int = 3\n\ndef helper(x: Int) -> Int:\n    return x\n\ntest \"t\":\n    assert True\n",
        );
        let second = parse(
            "const LIMIT: Int = 99\n\ndef helper(x: Int) -> Int:\n    return x + 1\n\ntest \"t\":\n    assert LIMIT > 0\n",
        );
        let first_schema = reflect_program(&first, None);
        let second_schema = reflect_program(&second, None);
        assert_eq!(first_schema, second_schema);
        assert_eq!(
            first_schema.canonical_record().encode(),
            second_schema.canonical_record().encode()
        );
    }

    #[test]
    fn reflection_schema_snapshot_digest_is_stable() {
        let program = parse(
            "module app\n\n@marker\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n",
        );
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        assert_eq!(schema.digest_hex(), "bfa2f0979d2d69a9a078e6379f747ba3");
        assert!(
            schema
                .canonical_record()
                .encode()
                .starts_with("v:15:octo-reflect-v1;r:2:{f:6:module=s:3:app;f:12:declarations=l:1:")
        );
    }

    #[test]
    fn reflection_schema_distinguishes_visibility_attributes_and_type_spellings() {
        let base = parse("struct S:\n    x: Int\n");
        let public = parse("pub struct S:\n    pub x: Int\n");
        let attributed = parse("@doc(\"a\")\nstruct S:\n    x: Int\n");
        let typed = parse("struct S:\n    x: Option[List[Int]]\n");
        let digests: Vec<String> = [&base, &public, &attributed, &typed]
            .iter()
            .map(|program| reflect_program(program, None).digest_hex())
            .collect();
        for (index, left) in digests.iter().enumerate() {
            for right in digests.iter().skip(index + 1) {
                assert_ne!(left, right);
            }
        }
    }
}
