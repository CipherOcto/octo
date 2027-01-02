//! Recursive-descent parser for the M2 subset.
//!
//! Grammar (M2):
//!
//! ```text
//! program    := NEWLINE* item*
//! item       := struct | enum | const | function
//! struct     := "struct" IDENT ":" NEWLINE INDENT (IDENT ":" type NEWLINE)+ DEDENT
//! enum       := "enum" IDENT ":" NEWLINE INDENT variant+ DEDENT
//! variant    := IDENT ("(" (type ("," type)*)? ")")? NEWLINE
//! const      := ("pub"?) "const" IDENT ":" type "=" expr NEWLINE
//! function   := "def" (IDENT ".")? IDENT "(" params? ")" ("->" type)? ":" block
//! type       := "ref" type | "mut" "ref" type | IDENT ("[" type ("," type)* "]")?
//! statement  := IDENT ":" type "=" expr NEWLINE
//!             | IDENT "=" expr NEWLINE
//!             | place "=" expr NEWLINE
//!             | place ("+=" | "-=" | "*=" | "/=" | "%=") expr NEWLINE
//!             | place ("," place)+ "=" expr ("," expr)+ NEWLINE
//!             | call NEWLINE | methodcall NEWLINE
//!             | "return" expr? NEWLINE
//!             | "if" expr ":" block ("elif" expr ":" block)* ("else" ":" block)?
//!             | "while" expr ":" block
//!             | "for" IDENT "in" expr ".." expr ":" block
//!             | "for" IDENT "in" expr ":" block
//!             | "match" expr ":" NEWLINE INDENT ("case" pattern ":" block)+ DEDENT
//!             | "break" NEWLINE | "continue" NEWLINE
//! pattern    := IDENT ("." IDENT)? ("(" (IDENT ("," IDENT)*)? ")")?
//! expr       := or
//! or         := and ("or" and)*
//! and        := not ("and" not)*
//! not        := "not" not | comparison
//! comparison := additive (("==" | "!=" | "<" | "<=" | ">" | ">=") additive)*
//! additive   := multiplicative (("+" | "-") multiplicative)*
//! multiply   := unary (("*" | "/" | "%") unary)*
//! unary      := "-" unary | postfix
//! postfix    := primary ("." IDENT ("(" args ")")? | "[" expr "]")*
//! primary    := INT | STRING | "True" | "False" | IDENT | call | list | "(" expr ")"
//! ```
//!
//! Comparisons are left-associative and are not chained; use `and` instead.
//! The parser stops at the first syntax error (`E0001`).

use crate::ast::{
    Attribute, AttributeArg, BinOp, Call, Clause, ConstDecl, DestructurePattern, EnumDecl,
    ExportSpec, Expr, ExternBlock, ExternFunction, FieldDecl, Function, ImplDecl, ImportDecl,
    ImportTarget, MatchArm, ModuleDecl, Param, Pattern, Program, Stmt, StructDecl, TestDecl,
    TraitDecl, TraitMethodDecl, TypeAnn, TypeAnnKind, TypeParam, TypeParamBound, UnaryOp,
    VariantDecl,
};
use crate::diag::{Code, Diagnostic, Span};
use crate::lexer::{Token, TokenKind};

pub fn parse(tokens: &[Token]) -> Result<Program, Diagnostic> {
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_n(&self, n: usize) -> &'a Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> &'a Token {
        let tok = self.peek();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn at(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(kind)
    }

    fn skip_newlines(&mut self) {
        while self.at(&TokenKind::Newline) {
            self.bump();
        }
    }

    fn unexpected(&self, expected: &str) -> Diagnostic {
        let tok = self.peek();
        Diagnostic::new(
            Code::Syntax,
            tok.span,
            format!("expected {expected}, found {}", tok.kind.describe()),
        )
    }

    fn expect_kind(&mut self, kind: TokenKind, expected: &str) -> Result<Span, Diagnostic> {
        if self.at(&kind) {
            Ok(self.bump().span)
        } else {
            Err(self.unexpected(expected))
        }
    }

    fn expect_ident(&mut self, expected: &str) -> Result<(String, Span), Diagnostic> {
        match &self.peek().kind {
            TokenKind::Ident(name) => {
                let name = name.clone();
                let span = self.bump().span;
                Ok((name, span))
            }
            _ => Err(self.unexpected(expected)),
        }
    }

    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut program = Program {
            module: None,
            imports: Vec::new(),
            externs: Vec::new(),
            structs: Vec::new(),
            enums: Vec::new(),
            traits: Vec::new(),
            impls: Vec::new(),
            constants: Vec::new(),
            functions: Vec::new(),
            tests: Vec::new(),
        };
        self.skip_newlines();
        let mut seen_item = false;
        while !self.at(&TokenKind::Eof) {
            let attributes = self.parse_attributes()?;
            let has_attributes = !attributes.is_empty();
            match &self.peek().kind {
                TokenKind::Module if !seen_item => {
                    if has_attributes {
                        return Err(self.attribute_target_error("`module`"));
                    }
                    program.module = Some(self.parse_module()?);
                }
                TokenKind::Module => {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        self.peek().span,
                        "`module` must be the first top-level item",
                    )
                    .with_hint("move `module <name>` to the top of the file"));
                }
                TokenKind::Pub => {
                    self.bump(); // `pub`
                    match &self.peek().kind {
                        TokenKind::Def => {
                            let mut function = self.parse_function()?;
                            function.visible = true;
                            function.attributes = attributes;
                            program.functions.push(function);
                        }
                        TokenKind::Struct => {
                            let mut decl = self.parse_struct()?;
                            decl.visible = true;
                            decl.attributes = attributes;
                            program.structs.push(decl);
                        }
                        TokenKind::Enum => {
                            let mut decl = self.parse_enum()?;
                            decl.visible = true;
                            decl.attributes = attributes;
                            program.enums.push(decl);
                        }
                        TokenKind::Trait => {
                            let mut decl = self.parse_trait()?;
                            decl.visible = true;
                            decl.attributes = attributes;
                            program.traits.push(decl);
                        }
                        TokenKind::Const => {
                            let mut decl = self.parse_const()?;
                            decl.visible = true;
                            decl.attributes = attributes;
                            program.constants.push(decl);
                        }
                        TokenKind::Import => {
                            if has_attributes {
                                return Err(self.attribute_target_error("`import`"));
                            }
                            let mut import = self.parse_import()?;
                            import.visible = true;
                            program.imports.push(import);
                        }
                        _ => {
                            return Err(self
                                .unexpected(
                                    "`def`, `struct`, `enum`, `trait`, `const`, or `import` after `pub`",
                                )
                                .with_hint(
                                    "`pub` marks a top-level function, struct, enum, constant, or re-exported import as visible to importing modules",
                                ));
                        }
                    }
                }
                TokenKind::Import => {
                    if has_attributes {
                        return Err(self.attribute_target_error("`import`"));
                    }
                    program.imports.push(self.parse_import()?);
                }
                TokenKind::Extern => {
                    if has_attributes {
                        return Err(self.attribute_target_error("`extern`"));
                    }
                    program.externs.push(self.parse_extern()?);
                }
                TokenKind::Export => {
                    let mut function = self.parse_export_function()?;
                    function.attributes = attributes;
                    program.functions.push(function);
                }
                TokenKind::Def => {
                    let mut function = self.parse_function()?;
                    function.attributes = attributes;
                    program.functions.push(function);
                }
                TokenKind::Struct => {
                    let mut decl = self.parse_struct()?;
                    decl.attributes = attributes;
                    program.structs.push(decl);
                }
                TokenKind::Enum => {
                    let mut decl = self.parse_enum()?;
                    decl.attributes = attributes;
                    program.enums.push(decl);
                }
                TokenKind::Trait => {
                    let mut decl = self.parse_trait()?;
                    decl.attributes = attributes;
                    program.traits.push(decl);
                }
                TokenKind::Impl => {
                    let mut decl = self.parse_impl()?;
                    decl.attributes = attributes;
                    program.impls.push(decl);
                }
                TokenKind::Const => {
                    let mut decl = self.parse_const()?;
                    decl.attributes = attributes;
                    program.constants.push(decl);
                }
                TokenKind::Test => {
                    let mut decl = self.parse_test()?;
                    decl.attributes = attributes;
                    program.tests.push(decl);
                }
                _ => {
                    if has_attributes {
                        return Err(self.attribute_target_error("a declaration"));
                    }
                    return Err(self
                        .unexpected(
                            "`module`, `import`, `extern`, `export`, `pub`, `def`, `struct`, `enum`, `trait`, `impl`, `const`, or `test`",
                        )
                        .with_hint(
                            "top-level items are an optional module header, imports, extern blocks, exported or public functions, functions, structs, enums, traits, impl blocks, constants, or tests",
                        ));
                }
            }
            seen_item = true;
            self.skip_newlines();
        }
        Ok(program)
    }

    fn attribute_target_error(&self, target: &str) -> Diagnostic {
        Diagnostic::new(
            Code::Syntax,
            self.peek().span,
            format!("attribute cannot be attached to {target}"),
        )
        .with_hint(
            "attributes are allowed on top-level declarations, struct fields, enum variants, trait methods, and impl methods",
        )
    }

    fn parse_attributes(&mut self) -> Result<Vec<Attribute>, Diagnostic> {
        let mut attributes = Vec::new();
        while self.at(&TokenKind::At) {
            let span = self.bump().span;
            let (name, name_span) = self
                .expect_ident("attribute name after `@`")
                .map_err(|d| d.with_hint("write `@name` or `@name(arg, ...)` on its own line"))?;
            let mut args = Vec::new();
            if self.at(&TokenKind::LParen) {
                self.bump();
                if !self.at(&TokenKind::RParen) {
                    loop {
                        let arg_span = self.peek().span;
                        let text = match &self.peek().kind {
                            TokenKind::Ident(value) => {
                                let value = value.clone();
                                self.bump();
                                value
                            }
                            TokenKind::Int(value) => {
                                let value = value.to_string();
                                self.bump();
                                value
                            }
                            TokenKind::Str(value) => {
                                let value = quote_attribute_string(value);
                                self.bump();
                                value
                            }
                            TokenKind::True => {
                                self.bump();
                                "True".to_string()
                            }
                            TokenKind::False => {
                                self.bump();
                                "False".to_string()
                            }
                            _ => {
                                return Err(self
                                    .unexpected(
                                        "an attribute argument (identifier, integer, string, or Bool)",
                                    )
                                    .with_hint("write arguments as `@name(A, B)`"));
                            }
                        };
                        args.push(AttributeArg {
                            text,
                            span: arg_span,
                        });
                        if self.at(&TokenKind::Comma) {
                            self.bump();
                            if self.at(&TokenKind::RParen) {
                                return Err(self
                                    .unexpected("another attribute argument after `,`")
                                    .with_hint("remove the trailing comma"));
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RParen, "`)` after attribute arguments")
                    .map_err(|d| d.with_hint("write arguments as `@name(A, B)`"))?;
            }
            self.expect_kind(TokenKind::Newline, "newline after attribute")
                .map_err(|d| {
                    d.with_hint("put each attribute on its own line above the declaration")
                })?;
            attributes.push(Attribute {
                name,
                name_span,
                args,
                span,
            });
        }
        Ok(attributes)
    }

    fn parse_module(&mut self) -> Result<ModuleDecl, Diagnostic> {
        let span = self.bump().span; // `module`
        let (name, name_span) = self
            .expect_ident("module name")
            .map_err(|d| d.with_hint("write `module name` as the first line of the file"))?;
        self.expect_kind(TokenKind::Newline, "newline after module name")
            .map_err(|d| d.with_hint("module names are a single identifier"))?;
        Ok(ModuleDecl {
            name,
            name_span,
            span,
        })
    }

    fn parse_import(&mut self) -> Result<ImportDecl, Diagnostic> {
        let span = self.bump().span; // `import`
        let target = match &self.peek().kind {
            TokenKind::Str(path) => {
                let path = path.clone();
                self.bump();
                ImportTarget::File(path)
            }
            TokenKind::Ident(name) if name == "prelude" => {
                self.bump();
                ImportTarget::Prelude
            }
            _ => {
                return Err(self
                    .unexpected("a quoted file path or `prelude`")
                    .with_hint("write `import \"relative/path.octo\"` or `import prelude`"));
            }
        };
        let alias = match &self.peek().kind {
            TokenKind::Ident(name) if name == "as" => {
                self.bump();
                if self.at(&TokenKind::Star) {
                    let star = self.bump().span;
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        star,
                        "glob imports (`as *`) are not supported",
                    )
                    .with_hint(
                        "import the module with an explicit alias (`import \"path\" as name`), or re-export specific `pub` declarations with `pub import`",
                    ));
                }
                let (alias, alias_span) = self
                    .expect_ident("module alias after `as`")
                    .map_err(|d| d.with_hint("write `import \"relative/path.octo\" as alias`"))?;
                if alias == "as" {
                    return Err(Diagnostic::new(
                        crate::diag::Code::Syntax,
                        alias_span,
                        "module alias cannot be `as`",
                    )
                    .with_hint("choose a distinct module qualifier name"));
                }
                Some(alias)
            }
            _ => None,
        };
        self.expect_kind(TokenKind::Newline, "newline after import")?;
        Ok(ImportDecl {
            target,
            alias,
            visible: false,
            span,
        })
    }

    fn parse_trait(&mut self) -> Result<TraitDecl, Diagnostic> {
        let span = self.bump().span; // `trait`
        let (name, name_span) = self
            .expect_ident("trait name")
            .map_err(|d| d.with_hint("write `trait Name:` with method signatures below"))?;
        self.expect_kind(TokenKind::Colon, "`:` after trait name")
            .map_err(|d| d.with_hint("write `trait Name:` with method signatures below"))?;
        self.expect_kind(TokenKind::Newline, "newline after trait header")?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented trait body")
                .with_hint("declare at least one `def method(self: ...) -> Ret:` signature"));
        }
        self.bump();
        let mut methods = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the trait"));
            }
            let attributes = self.parse_attributes()?;
            if !self.at(&TokenKind::Def) {
                if !attributes.is_empty() {
                    return Err(self.attribute_target_error("a trait method signature"));
                }
                return Err(self
                    .unexpected("a `def` trait method signature")
                    .with_hint("traits contain method signatures only"));
            }
            let def_span = self.bump().span;
            let (method_name, method_span) = self
                .expect_ident("trait method name")
                .map_err(|d| d.with_hint("write `def method(self: ...) -> Ret:`"))?;
            if self.at(&TokenKind::Dot) {
                return Err(self.unexpected("a bare trait method name").with_hint(
                    "trait signatures omit the owner type, e.g. `def show(self: ref Self) -> Int:`",
                ));
            }
            let type_params = self.parse_type_params()?;
            self.expect_kind(TokenKind::LParen, "`(` after trait method name")
                .map_err(|d| d.with_hint("write `def method(self: ...) -> Ret:`"))?;
            let params = self.parse_params()?;
            let ret = self.parse_return_annotation()?;
            self.expect_kind(TokenKind::Colon, "`:` after trait method signature")?;
            self.expect_kind(TokenKind::Newline, "newline after trait method signature")
                .map_err(|d| d.with_hint("trait signatures end at the newline"))?;
            if self.at(&TokenKind::Indent) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "trait methods are signatures only and cannot have bodies",
                )
                .with_hint("move the body into an `impl Trait for Type:` block"));
            }
            methods.push(TraitMethodDecl {
                name: method_name,
                name_span: method_span,
                attributes,
                type_params,
                params,
                ret,
                span: def_span,
            });
        }
        if methods.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                name_span,
                format!("trait `{name}` must declare at least one method signature"),
            ));
        }
        Ok(TraitDecl {
            name,
            name_span,
            visible: false,
            attributes: Vec::new(),
            methods,
            span,
        })
    }

    fn parse_impl(&mut self) -> Result<ImplDecl, Diagnostic> {
        let span = self.bump().span; // `impl`
        let type_params = self.parse_type_params()?;
        let (trait_name, trait_span) = self
            .expect_ident("trait name after `impl`")
            .map_err(|d| d.with_hint("write `impl Trait for Type:`"))?;
        self.expect_kind(TokenKind::For, "`for` after impl trait name")
            .map_err(|d| d.with_hint("write `impl Trait for Type:`"))?;
        let (type_name, type_span) = self
            .expect_ident("type name after `for`")
            .map_err(|d| d.with_hint("impls target a named user type"))?;
        let mut target_args = Vec::new();
        if self.at(&TokenKind::LBracket) {
            self.bump();
            loop {
                let (arg, _arg_span) = self
                    .expect_ident("target type argument")
                    .map_err(|d| d.with_hint("write target type arguments as `[T, U]`"))?;
                target_args.push(arg);
                if self.at(&TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
            self.expect_kind(TokenKind::RBracket, "`]` after impl target arguments")?;
        }
        let impl_param_names: Vec<String> = type_params.iter().map(|tp| tp.name.clone()).collect();
        if type_params.is_empty() {
            if !target_args.is_empty() {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    type_span,
                    "generic impl target requires impl type parameters",
                )
                .with_hint(format!(
                    "write `impl[{args}] {trait_name} for {type_name}[{args}]:`",
                    args = target_args.join(", ")
                )));
            }
        } else if target_args != impl_param_names {
            return Err(Diagnostic::new(
                Code::Syntax,
                type_span,
                format!(
                    "generic impl target must be `{type_name}[{}]` matching the impl parameters",
                    impl_param_names.join(", ")
                ),
            )
            .with_hint(format!(
                "write `impl[{}] {trait_name} for {type_name}[{}]:`",
                impl_param_names.join(", "),
                impl_param_names.join(", ")
            )));
        }
        self.expect_kind(TokenKind::Colon, "`:` after impl header")
            .map_err(|d| {
                d.with_hint("write `impl Trait for Type:` with method definitions below")
            })?;
        self.expect_kind(TokenKind::Newline, "newline after impl header")?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented impl body")
                .with_hint("define the trait methods inside the impl block"));
        }
        self.bump();
        let mut methods = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the impl block"));
            }
            let attributes = self.parse_attributes()?;
            if !self.at(&TokenKind::Def) {
                if !attributes.is_empty() {
                    return Err(self.attribute_target_error("an impl method"));
                }
                return Err(self
                    .unexpected("a `def` impl method")
                    .with_hint("impl blocks contain method definitions only"));
            }
            let mut function = self.parse_function()?;
            function.attributes = attributes;
            if !type_params.is_empty() {
                if function.type_params.is_empty() {
                    function.type_params = type_params.clone();
                } else {
                    if function.type_params.len() < type_params.len()
                        || function
                            .type_params
                            .iter()
                            .zip(&type_params)
                            .any(|(method_param, impl_param)| method_param.name != impl_param.name)
                    {
                        let listed = impl_param_names.join(", ");
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            function.name_span,
                            format!(
                                "impl method `{}` must declare impl type parameters `[{listed}]` first",
                                function.name
                            ),
                        )
                        .with_hint(
                            "list the impl header parameters at the start of the method's type parameters",
                        ));
                    }
                    for (method_param, impl_param) in
                        function.type_params.iter_mut().zip(&type_params)
                    {
                        if method_param.bounds.is_empty() {
                            method_param.bounds = impl_param.bounds.clone();
                        } else if method_param.bounds != impl_param.bounds {
                            return Err(Diagnostic::new(
                                Code::Syntax,
                                method_param.span,
                                format!(
                                    "impl method `{}` type parameter `{}` bounds do not match the impl header",
                                    function.name, method_param.name
                                ),
                            )
                            .with_hint("repeat the impl header bounds or omit them"));
                        }
                    }
                }
            }
            match &function.method_of {
                Some(owner) if owner != &type_name => {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        function.name_span,
                        format!(
                            "impl method `{}` must belong to target type `{type_name}`",
                            function.name
                        ),
                    )
                    .with_hint(format!(
                        "write `def {type_name}.method(...)` or `def method(...)`"
                    )));
                }
                Some(_) => {}
                None => {
                    function.name = format!("{type_name}.{}", function.name);
                    function.method_of = Some(type_name.clone());
                }
            }
            methods.push(function);
        }
        if methods.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                type_span,
                format!("impl block `{trait_name} for {type_name}` defines no methods"),
            ));
        }
        Ok(ImplDecl {
            trait_name,
            trait_span,
            type_name,
            type_span,
            type_params,
            attributes: Vec::new(),
            target_args,
            methods,
            span,
        })
    }

    fn parse_const(&mut self) -> Result<ConstDecl, Diagnostic> {
        let span = self.bump().span; // `const`
        let (name, name_span) = self
            .expect_ident("constant name")
            .map_err(|d| d.with_hint("constants are written `const NAME: Type = expr`"))?;
        self.expect_kind(TokenKind::Colon, "`:` after constant name")
            .map_err(|d| d.with_hint("write `const NAME: Type = expr`"))?;
        let ty = self.parse_type()?;
        self.expect_kind(TokenKind::Assign, "`=` after constant type")
            .map_err(|d| d.with_hint("write `const NAME: Type = expr`"))?;
        let value = self.parse_expr()?;
        self.expect_kind(TokenKind::Newline, "newline after constant value")
            .map_err(|d| d.with_hint("put each constant on its own line"))?;
        Ok(ConstDecl {
            name,
            name_span,
            visible: false,
            attributes: Vec::new(),
            ty,
            value,
            span,
        })
    }

    fn parse_test(&mut self) -> Result<TestDecl, Diagnostic> {
        let span = self.bump().span; // `test`
        let (name, name_span) = match &self.peek().kind {
            TokenKind::Str(name) => {
                let name = name.clone();
                let name_span = self.bump().span;
                (name, name_span)
            }
            _ => {
                return Err(self
                    .unexpected("a quoted test name")
                    .with_hint("write `test \"name\":`"));
            }
        };
        let body = self.parse_block()?;
        Ok(TestDecl {
            name,
            name_span,
            attributes: Vec::new(),
            body,
            span,
        })
    }

    fn parse_struct(&mut self) -> Result<StructDecl, Diagnostic> {
        let span = self.bump().span; // `struct`
        let (name, name_span) = self
            .expect_ident("struct name")
            .map_err(|d| d.with_hint("write `struct Name:` or `struct Name[T]:`"))?;
        let type_params = self.parse_type_params()?;
        self.expect_kind(TokenKind::Colon, "`:` after struct name")?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put fields on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented field list")
                .with_hint("indent fields by one level"));
        }
        self.bump();

        let mut fields = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the struct"));
            }
            let attributes = self.parse_attributes()?;
            let visible = if self.at(&TokenKind::Pub) {
                self.bump();
                true
            } else {
                false
            };
            let (field_name, field_span) = self
                .expect_ident("field name")
                .map_err(|d| d.with_hint("fields are written `[pub] name: Type`"))?;
            self.expect_kind(TokenKind::Colon, "`:` after field name")?;
            let ty = self.parse_type()?;
            self.expect_kind(TokenKind::Newline, "newline after field")
                .map_err(|d| d.with_hint("put each field on its own line"))?;
            fields.push(FieldDecl {
                name: field_name,
                name_span: field_span,
                attributes,
                visible,
                ty,
            });
        }
        if fields.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                name_span,
                format!("struct `{name}` must declare at least one field"),
            )
            .with_hint("add an indented `field: Type` line"));
        }
        Ok(StructDecl {
            name,
            name_span,
            visible: false,
            type_params,
            attributes: Vec::new(),
            fields,
            span,
        })
    }

    fn parse_enum(&mut self) -> Result<EnumDecl, Diagnostic> {
        let span = self.bump().span; // `enum`
        let (name, name_span) = self
            .expect_ident("enum name")
            .map_err(|d| d.with_hint("write `enum Name:` or `enum Name[T]:`"))?;
        let type_params = self.parse_type_params()?;
        self.expect_kind(TokenKind::Colon, "`:` after enum name")?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put variants on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented variant list")
                .with_hint("indent variants by one level"));
        }
        self.bump();

        let mut variants = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the enum"));
            }
            let attributes = self.parse_attributes()?;
            let (variant_name, variant_span) = self
                .expect_ident("variant name")
                .map_err(|d| d.with_hint("variants are written `Name` or `Name(Type, ...)`"))?;
            let mut fields = Vec::new();
            if self.at(&TokenKind::LParen) {
                self.bump();
                if !self.at(&TokenKind::RParen) {
                    loop {
                        fields.push(self.parse_type()?);
                        if self.at(&TokenKind::Comma) {
                            self.bump();
                            if self.at(&TokenKind::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RParen, "`)` after variant fields")?;
            }
            self.expect_kind(TokenKind::Newline, "newline after variant")
                .map_err(|d| d.with_hint("put each variant on its own line"))?;
            variants.push(VariantDecl {
                name: variant_name,
                name_span: variant_span,
                attributes,
                fields,
                span: variant_span,
            });
        }
        if variants.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                name_span,
                format!("enum `{name}` must declare at least one variant"),
            )
            .with_hint("add an indented variant line"));
        }
        Ok(EnumDecl {
            name,
            name_span,
            visible: false,
            type_params,
            attributes: Vec::new(),
            variants,
            span,
        })
    }

    fn parse_extern(&mut self) -> Result<ExternBlock, Diagnostic> {
        let span = self.bump().span; // `extern`
        let (abi, abi_span) = match &self.peek().kind {
            TokenKind::Str(abi) => {
                let abi = abi.clone();
                let abi_span = self.bump().span;
                (abi, abi_span)
            }
            _ => {
                return Err(self
                    .unexpected("a quoted ABI name")
                    .with_hint("write `extern \"C\":` and put declarations on indented lines"));
            }
        };
        self.expect_kind(TokenKind::Colon, "`:` after extern ABI")
            .map_err(|d| d.with_hint("write `extern \"C\":`"))?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put extern declarations on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented extern declaration list")
                .with_hint("indent `def` declarations by one level"));
        }
        self.bump();

        let mut functions = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the extern block"));
            }
            let fn_span = self.expect_kind(TokenKind::Def, "`def`").map_err(|d| {
                d.with_hint("write a bodyless declaration: `def name(...) -> Type`")
            })?;
            let (name, name_span) = self
                .expect_ident("function name")
                .map_err(|d| d.with_hint("extern declarations name a C-ABI symbol"))?;
            self.expect_kind(TokenKind::LParen, "`(` after function name")?;
            let params = self.parse_params()?;
            let ret = self.parse_return_annotation()?;
            self.expect_kind(TokenKind::Newline, "newline after extern declaration")
                .map_err(|d| d.with_hint("extern declarations have no body or `:`"))?;
            functions.push(ExternFunction {
                name,
                name_span,
                params,
                ret,
                span: fn_span,
            });
        }
        if functions.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                abi_span,
                "extern block must declare at least one function",
            )
            .with_hint("add an indented `def name(...)` line"));
        }
        Ok(ExternBlock {
            abi,
            abi_span,
            functions,
            span,
        })
    }

    fn parse_type_params(&mut self) -> Result<Vec<TypeParam>, Diagnostic> {
        if !self.at(&TokenKind::LBracket) {
            return Ok(Vec::new());
        }
        let open = self.bump().span;
        let mut params = Vec::new();
        if self.at(&TokenKind::RBracket) {
            return Err(Diagnostic::new(
                Code::Syntax,
                open,
                "type parameter list requires at least one parameter",
            )
            .with_hint("write type parameters as `[T]` or `[T, U]`"));
        }
        loop {
            let (name, span) = self
                .expect_ident("type parameter name")
                .map_err(|d| d.with_hint("type parameters are identifiers, e.g. `T`"))?;
            let mut bounds = Vec::new();
            if self.at(&TokenKind::Colon) {
                self.bump();
                loop {
                    let (bound, bound_span) = self
                        .expect_ident("trait bound name")
                        .map_err(|d| d.with_hint("write bounds as `[T: TraitA + TraitB]`"))?;
                    bounds.push(TypeParamBound {
                        name: bound,
                        span: bound_span,
                    });
                    if self.at(&TokenKind::Plus) {
                        self.bump();
                        continue;
                    }
                    break;
                }
            }
            params.push(TypeParam { name, span, bounds });
            if self.at(&TokenKind::Comma) {
                self.bump();
                if self.at(&TokenKind::RBracket) {
                    break;
                }
                continue;
            }
            break;
        }
        self.expect_kind(TokenKind::RBracket, "`]` after type parameters")?;
        Ok(params)
    }

    fn parse_params(&mut self) -> Result<Vec<Param>, Diagnostic> {
        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let (param_name, param_span, pattern) = if self.at(&TokenKind::LParen) {
                let pattern = self.parse_destructure_pattern()?;
                let span = pattern.span();
                self.expect_kind(TokenKind::Colon, "`:` after parameter pattern")
                    .map_err(|d| d.with_hint("annotate parameters as `(a, b): (T1, T2)`"))?;
                let name = format!("__param{}", params.len());
                (name, span, Some(pattern))
            } else {
                let (param_name, param_span) = self
                    .expect_ident("parameter name")
                    .map_err(|d| d.with_hint("parameters are written `name: Type`"))?;
                self.expect_kind(TokenKind::Colon, "`:` after parameter name")
                    .map_err(|d| d.with_hint("annotate parameters as `name: Type`"))?;
                (param_name, param_span, None)
            };
            let ty = self.parse_type()?;
            params.push(Param {
                name: param_name,
                name_span: param_span,
                ty,
                pattern,
            });
            if self.at(&TokenKind::Comma) {
                self.bump();
                if self.at(&TokenKind::RParen) {
                    break;
                }
            } else {
                break;
            }
        }
        self.expect_kind(TokenKind::RParen, "`)` after parameters")?;
        Ok(params)
    }

    fn parse_return_annotation(&mut self) -> Result<Option<TypeAnn>, Diagnostic> {
        if self.at(&TokenKind::Arrow) {
            self.bump();
            Ok(Some(self.parse_type()?))
        } else {
            Ok(None)
        }
    }

    fn parse_export_function(&mut self) -> Result<Function, Diagnostic> {
        self.bump(); // `export`
        let (abi, export_span) = match &self.peek().kind {
            TokenKind::Str(abi) => {
                let abi = abi.clone();
                let export_span = self.bump().span;
                (abi, export_span)
            }
            _ => {
                return Err(self
                    .unexpected("a quoted ABI name")
                    .with_hint("write `export \"C\" def name(...):` to expose a C-ABI function"));
            }
        };
        if !self.at(&TokenKind::Def) {
            return Err(self
                .unexpected("`def` after the export ABI")
                .with_hint("write `export \"C\" def name(...):`"));
        }
        let def_span = self.bump().span; // `def`
        let mut function = self.parse_function_after_def(def_span)?;
        function.export = Some(ExportSpec {
            abi,
            span: export_span,
        });
        Ok(function)
    }

    fn parse_function(&mut self) -> Result<Function, Diagnostic> {
        let def_span = self.bump().span; // `def`
        self.parse_function_after_def(def_span)
    }

    fn parse_function_after_def(&mut self, def_span: Span) -> Result<Function, Diagnostic> {
        let (first, first_span) = self
            .expect_ident("function name")
            .map_err(|d| d.with_hint("function names are identifiers, e.g. `def main():`"))?;
        let (name, name_span, method_of) = if self.at(&TokenKind::Dot) {
            self.bump();
            let (method, method_span) = self
                .expect_ident("method name after `.`")
                .map_err(|d| d.with_hint("write `def Type.name(self: ...):`"))?;
            (format!("{first}.{method}"), method_span, Some(first))
        } else {
            (first, first_span, None)
        };
        let type_params = self.parse_type_params()?;
        self.expect_kind(TokenKind::LParen, "`(` after function name")
            .map_err(|d| d.with_hint("functions are written `def name(...):`"))?;
        let params = self.parse_params()?;
        let ret = self.parse_return_annotation()?;

        let (requires, ensures, body) = self.parse_function_body()?;
        Ok(Function {
            name,
            name_span,
            visible: false,
            method_of,
            attributes: Vec::new(),
            type_params,
            params,
            ret,
            export: None,
            requires,
            ensures,
            body,
            span: def_span,
        })
    }

    /// Parse a function body: leading `requires`/`ensures` clauses followed by
    /// at least one executable statement.
    fn parse_function_body(&mut self) -> Result<(Vec<Clause>, Vec<Clause>, Vec<Stmt>), Diagnostic> {
        self.expect_kind(TokenKind::Colon, "`:` to start block")
            .map_err(|d| d.with_hint("add `:` at the end of the header line"))?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put the body on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented block")
                .with_hint("indent the block by a consistent number of spaces"));
        }
        self.bump();
        let mut requires = Vec::new();
        let mut ensures = Vec::new();
        let mut body = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the block"));
            }
            if self.at(&TokenKind::Requires) || self.at(&TokenKind::Ensures) {
                if !body.is_empty() {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        self.peek().span,
                        "contract clauses must appear before statements",
                    )
                    .with_hint("move `requires`/`ensures` to the top of the function body"));
                }
                let is_requires = self.at(&TokenKind::Requires);
                let span = self.bump().span;
                let expr = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after contract clause"));
                }
                self.bump();
                let clause = Clause { span, expr };
                if is_requires {
                    requires.push(clause);
                } else {
                    ensures.push(clause);
                }
                continue;
            }
            if self.at(&TokenKind::Invariant) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "`invariant` is only allowed at the top of a loop body",
                )
                .with_hint("move `invariant` into a `while`/`for` body"));
            }
            body.push(self.parse_stmt()?);
        }
        if body.is_empty() {
            return Err(
                Diagnostic::new(Code::Syntax, self.peek().span, "empty block")
                    .with_hint("a function body needs at least one statement"),
            );
        }
        Ok((requires, ensures, body))
    }

    /// Parse a loop body: leading `invariant` clauses followed by at least one
    /// executable statement.
    fn parse_loop_body(&mut self) -> Result<(Vec<Clause>, Vec<Stmt>), Diagnostic> {
        self.expect_kind(TokenKind::Colon, "`:` to start block")
            .map_err(|d| d.with_hint("add `:` at the end of the header line"))?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put the loop body on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented block")
                .with_hint("indent the block by a consistent number of spaces"));
        }
        self.bump();
        let mut invariants = Vec::new();
        let mut body = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the loop body"));
            }
            if self.at(&TokenKind::Invariant) {
                if !body.is_empty() {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        self.peek().span,
                        "loop invariants must appear before loop statements",
                    )
                    .with_hint("move `invariant` to the top of the loop body"));
                }
                let span = self.bump().span;
                let expr = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after invariant clause"));
                }
                self.bump();
                invariants.push(Clause { span, expr });
                continue;
            }
            if self.at(&TokenKind::Requires) || self.at(&TokenKind::Ensures) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "`requires`/`ensures` belong at the top of a function body",
                )
                .with_hint("move the clause into the enclosing function"));
            }
            body.push(self.parse_stmt()?);
        }
        if body.is_empty() {
            return Err(
                Diagnostic::new(Code::Syntax, self.peek().span, "empty block")
                    .with_hint("a loop body needs at least one statement"),
            );
        }
        Ok((invariants, body))
    }

    fn parse_type(&mut self) -> Result<TypeAnn, Diagnostic> {
        let span = self.peek().span;
        if let TokenKind::Ident(word) = &self.peek().kind {
            if word == "ref" {
                self.bump();
                let inner = self.parse_type()?;
                return Ok(TypeAnn {
                    kind: TypeAnnKind::Ref {
                        mutable: false,
                        inner: Box::new(inner),
                    },
                    span,
                });
            }
            if word == "mut" {
                self.bump();
                let (second, second_span) = self
                    .expect_ident("`ref` after `mut`")
                    .map_err(|d| d.with_hint("write `mut ref T`"))?;
                if second != "ref" {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        second_span,
                        format!("expected `ref` after `mut`, found `{second}`"),
                    )
                    .with_hint("write `mut ref T`"));
                }
                let inner = self.parse_type()?;
                return Ok(TypeAnn {
                    kind: TypeAnnKind::Ref {
                        mutable: true,
                        inner: Box::new(inner),
                    },
                    span,
                });
            }
        }
        if self.at(&TokenKind::LParen) {
            let tuple_span = self.bump().span;
            let first = self.parse_type()?;
            if !self.at(&TokenKind::Comma) {
                self.expect_kind(TokenKind::RParen, "`)` after parenthesized type")
                    .map_err(|d| d.with_hint("write a tuple type `(Int, Bool)`"))?;
                return Ok(first);
            }
            let mut elems = vec![first];
            while self.at(&TokenKind::Comma) {
                self.bump();
                if self.at(&TokenKind::RParen) {
                    break;
                }
                elems.push(self.parse_type()?);
            }
            self.expect_kind(TokenKind::RParen, "`)` to close tuple type")
                .map_err(|d| d.with_hint("separate tuple element types with `,`"))?;
            if elems.len() < 2 {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    tuple_span,
                    "tuple type requires at least two element types",
                )
                .with_hint("write `(Int, Bool)` or use the single type directly"));
            }
            return Ok(TypeAnn {
                kind: TypeAnnKind::Tuple { elems },
                span: tuple_span,
            });
        }
        let (name, name_span) = self
            .expect_ident("type")
            .map_err(|d| d.with_hint("expected a type such as `Int`, `Str`, or `List[Int]`"))?;
        if name == "Vector" && self.at(&TokenKind::LBracket) {
            self.bump();
            let elem = self.parse_type()?;
            self.expect_kind(TokenKind::Comma, "`,` after the vector element type")
                .map_err(|d| d.with_hint("write `Vector[Int, 4]`"))?;
            let lanes = match &self.peek().kind {
                TokenKind::Int(value) => {
                    let value = *value;
                    let span = self.bump().span;
                    if value < 0 || value > i64::from(u32::MAX) {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            span,
                            "vector lane count is out of range",
                        )
                        .with_hint("write a positive integer lane count, e.g. `Vector[Int, 4]`"));
                    }
                    value as u32
                }
                _ => {
                    return Err(self
                        .unexpected("integer lane count")
                        .with_hint("write `Vector[Int, 4]` with a literal lane count"));
                }
            };
            self.expect_kind(TokenKind::RBracket, "`]` to close vector type arguments")?;
            return Ok(TypeAnn {
                kind: TypeAnnKind::Vector {
                    elem: Box::new(elem),
                    lanes,
                },
                span: name_span,
            });
        }
        if self.at(&TokenKind::LBracket) {
            self.bump();
            let mut args = Vec::new();
            if self.at(&TokenKind::RBracket) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    name_span,
                    format!("type `{name}` requires at least one type argument"),
                ));
            }
            loop {
                args.push(self.parse_type()?);
                if self.at(&TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
            self.expect_kind(TokenKind::RBracket, "`]` to close type arguments")?;
            Ok(TypeAnn {
                kind: TypeAnnKind::Generic { name, args },
                span: name_span,
            })
        } else {
            Ok(TypeAnn {
                kind: TypeAnnKind::Name(name),
                span: name_span,
            })
        }
    }

    /// Parse `: NEWLINE INDENT statement+ DEDENT`.
    fn parse_block(&mut self) -> Result<Vec<Stmt>, Diagnostic> {
        self.expect_kind(TokenKind::Colon, "`:` to start block")
            .map_err(|d| d.with_hint("add `:` at the end of the header line"))?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put the block on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented block")
                .with_hint("indent the block by a consistent number of spaces"));
        }
        self.bump();

        let mut body = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the block"));
            }
            if self.at(&TokenKind::Case) {
                return Err(self
                    .unexpected("statement")
                    .with_hint("`case` arms belong directly inside `match`"));
            }
            body.push(self.parse_stmt()?);
        }
        if body.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "empty block",
            ));
        }
        Ok(body)
    }

    fn compound_assign_op(&self) -> Option<(BinOp, Span)> {
        let op = match self.peek().kind {
            TokenKind::PlusEq => BinOp::Add,
            TokenKind::MinusEq => BinOp::Sub,
            TokenKind::StarEq => BinOp::Mul,
            TokenKind::SlashEq => BinOp::Div,
            TokenKind::PercentEq => BinOp::Mod,
            _ => return None,
        };
        Some((op, self.peek().span))
    }

    fn parse_let(&mut self) -> Result<Stmt, Diagnostic> {
        let span = self.bump().span;
        if self.at(&TokenKind::LParen) {
            let pattern = self.parse_destructure_pattern()?;
            self.expect_kind(TokenKind::Assign, "`=` in let destructuring")
                .map_err(|d| d.with_hint("write `let (a, b) = expr`"))?;
            let value = self.parse_expr()?;
            if !self.at(&TokenKind::Newline) {
                return Err(self.unexpected("newline after `let` destructuring"));
            }
            self.bump();
            return Ok(Stmt::LetDestructure {
                pattern,
                value,
                span,
            });
        }
        let (name, name_span) = self
            .expect_ident("variable name after `let`")
            .map_err(|d| d.with_hint("write `let name = expr` or `let (a, b) = expr`"))?;
        if name == "_" {
            return Err(Diagnostic::new(
                Code::Syntax,
                name_span,
                "`let _` is not a supported binding",
            )
            .with_hint("bind a name or use a parenthesized tuple pattern with `_`"));
        }
        let annotation = if self.at(&TokenKind::Colon) {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect_kind(TokenKind::Assign, "`=` in let binding")
            .map_err(|d| d.with_hint("write `let name = expr` or `let name: Type = expr`"))?;
        let value = self.parse_expr()?;
        if !self.at(&TokenKind::Newline) {
            return Err(self.unexpected("newline after let binding"));
        }
        self.bump();
        Ok(Stmt::Let {
            name,
            name_span,
            annotation,
            value,
            span,
        })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        match &self.peek().kind {
            TokenKind::Return => {
                let span = self.bump().span;
                let value = if self.at(&TokenKind::Newline) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after `return`"));
                }
                self.bump();
                Ok(Stmt::Return { value, span })
            }
            TokenKind::If | TokenKind::Elif => self.parse_if(),
            TokenKind::While => {
                self.bump();
                let cond = self.parse_expr()?;
                let (invariants, body) = self.parse_loop_body()?;
                Ok(Stmt::While {
                    cond,
                    invariants,
                    body,
                })
            }
            TokenKind::For => {
                self.bump();
                let (var, var_span) = self
                    .expect_ident("loop variable name")
                    .map_err(|d| d.with_hint("write `for i in 0..n:` or `for x in xs:`"))?;
                self.expect_kind(TokenKind::In, "`in` after loop variable")
                    .map_err(|d| d.with_hint("write `for i in 0..n:` or `for x in xs:`"))?;
                let first = self.parse_expr()?;
                if self.at(&TokenKind::DotDot) {
                    self.bump();
                    let end = self.parse_expr()?;
                    let (invariants, body) = self.parse_loop_body()?;
                    Ok(Stmt::ForRange {
                        var,
                        var_span,
                        start: first,
                        end,
                        invariants,
                        body,
                    })
                } else {
                    let (invariants, body) = self.parse_loop_body()?;
                    Ok(Stmt::ForList {
                        var,
                        var_span,
                        iterable: first,
                        invariants,
                        body,
                    })
                }
            }
            TokenKind::Match => self.parse_match(),
            TokenKind::Break => {
                let span = self.bump().span;
                self.expect_kind(TokenKind::Newline, "newline after `break`")?;
                Ok(Stmt::Break(span))
            }
            TokenKind::Continue => {
                let span = self.bump().span;
                self.expect_kind(TokenKind::Newline, "newline after `continue`")?;
                Ok(Stmt::Continue(span))
            }
            TokenKind::Assert => {
                let span = self.bump().span;
                let cond = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after `assert`"));
                }
                self.bump();
                Ok(Stmt::Assert { cond, span })
            }
            TokenKind::Let => self.parse_let(),
            TokenKind::LParen if self.at_destructure_pattern() => {
                let pattern = self.parse_destructure_pattern()?;
                let span = pattern.span();
                self.expect_kind(TokenKind::Assign, "`=` in tuple destructuring")
                    .map_err(|d| d.with_hint("write `(a, b) = expr`"))?;
                let value = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after tuple destructuring"));
                }
                self.bump();
                Ok(Stmt::Destructure {
                    pattern,
                    value,
                    span,
                })
            }
            TokenKind::Ident(_)
                if matches!(self.peek_n(1).kind, TokenKind::Assign | TokenKind::Colon) =>
            {
                let (name, name_span) = self.expect_ident("variable name").expect("checked");
                let annotation = if self.at(&TokenKind::Colon) {
                    self.bump();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect_kind(TokenKind::Assign, "`=` in assignment")
                    .map_err(|d| d.with_hint("write `name = expr`"))?;
                let value = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after assignment"));
                }
                self.bump();
                Ok(Stmt::Assign {
                    name,
                    name_span,
                    annotation,
                    value,
                })
            }
            _ => {
                let expr = self.parse_expr()?;
                if self.at(&TokenKind::Comma) {
                    if !expr.is_place() {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            expr.span(),
                            "parallel assignment target must be a variable, field, or list element",
                        )
                        .with_hint("write `a, b = b, a` or `p1, p2 = e1, e2`"));
                    }
                    let mut targets = vec![expr];
                    while self.at(&TokenKind::Comma) {
                        self.bump(); // `,`
                        let target = self.parse_expr()?;
                        if !target.is_place() {
                            return Err(Diagnostic::new(
                                Code::Syntax,
                                target.span(),
                                "parallel assignment target must be a variable, field, or list element",
                            )
                            .with_hint("write `a, b = b, a` or `p1, p2 = e1, e2`"));
                        }
                        targets.push(target);
                    }
                    let span = self
                        .expect_kind(TokenKind::Assign, "`=` in parallel assignment")
                        .map_err(|d| d.with_hint("write `p1, p2 = e1, e2`"))?;
                    let mut values = vec![self.parse_expr()?];
                    while self.at(&TokenKind::Comma) {
                        self.bump(); // `,`
                        values.push(self.parse_expr()?);
                    }
                    if !self.at(&TokenKind::Newline) {
                        return Err(self.unexpected("newline after parallel assignment"));
                    }
                    self.bump();
                    if targets.len() != values.len() {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            values[0].span(),
                            format!(
                                "parallel assignment expects {} value(s), found {}",
                                targets.len(),
                                values.len()
                            ),
                        )
                        .with_hint("provide one expression per target; tuple destructuring is not supported"));
                    }
                    if targets.len() == 2
                        && expr_same(&values[0], &targets[1])
                        && expr_same(&values[1], &targets[0])
                    {
                        let second = targets.pop().expect("two targets");
                        let first = targets.pop().expect("one target");
                        return Ok(Stmt::Swap {
                            first,
                            second,
                            span,
                        });
                    }
                    return Ok(Stmt::ParallelAssign {
                        targets,
                        values,
                        span,
                    });
                }
                if self.at(&TokenKind::Assign) {
                    if !expr.is_place() {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            expr.span(),
                            "assignment target must be a variable, field, or list element",
                        )
                        .with_hint("place assignment cannot target call results or literals"));
                    }
                    let span = self.bump().span; // `=`
                    let value = self.parse_expr()?;
                    if !self.at(&TokenKind::Newline) {
                        return Err(self.unexpected("newline after assignment"));
                    }
                    self.bump();
                    return match expr {
                        Expr::Ident(name, name_span) => Ok(Stmt::Assign {
                            name,
                            name_span,
                            annotation: None,
                            value,
                        }),
                        target => Ok(Stmt::AssignPlace {
                            target,
                            value,
                            span,
                        }),
                    };
                }
                if let Some((op, op_span)) = self.compound_assign_op() {
                    if !expr.is_place() {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            expr.span(),
                            "assignment target must be a variable, field, or list element",
                        )
                        .with_hint("compound assignment cannot target call results or literals"));
                    }
                    self.bump(); // compound operator
                    let value = self.parse_expr()?;
                    if !self.at(&TokenKind::Newline) {
                        return Err(self.unexpected("newline after assignment"));
                    }
                    self.bump();
                    return Ok(Stmt::CompoundAssign {
                        target: expr,
                        op,
                        op_span,
                        value,
                    });
                }
                if !matches!(expr, Expr::Call(_) | Expr::MethodCall { .. }) {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        expr.span(),
                        "only function calls are supported as statements",
                    )
                    .with_hint("assign to a variable or call a function"));
                }
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after statement"));
                }
                self.bump();
                Ok(Stmt::Expr(expr))
            }
        }
    }

    /// Lookahead for a parenthesized tuple destructuring statement: a
    /// top-level comma inside the parenthesized pattern followed by `=`.
    /// Keeps existing parenthesized grouping assignments and tuple literals
    /// untouched.
    fn at_destructure_pattern(&self) -> bool {
        if !self.at(&TokenKind::LParen) {
            return false;
        }
        let mut depth = 0usize;
        let mut top_comma = false;
        let mut index = self.pos;
        while index < self.tokens.len() {
            match &self.tokens[index].kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return top_comma
                            && self
                                .tokens
                                .get(index + 1)
                                .is_some_and(|token| matches!(&token.kind, TokenKind::Assign));
                    }
                }
                TokenKind::Comma if depth == 1 => top_comma = true,
                TokenKind::Newline | TokenKind::Eof => return false,
                _ => {}
            }
            index += 1;
        }
        false
    }

    fn parse_destructure_pattern(&mut self) -> Result<DestructurePattern, Diagnostic> {
        self.parse_destructure_tuple()
    }

    fn parse_destructure_elem(&mut self) -> Result<DestructurePattern, Diagnostic> {
        match &self.peek().kind {
            TokenKind::LParen => self.parse_destructure_tuple(),
            TokenKind::Ident(_) => {
                let (name, span) = self.expect_ident("tuple pattern element")?;
                if name == "_" {
                    Ok(DestructurePattern::Wildcard { span })
                } else {
                    Ok(DestructurePattern::Bind { name, span })
                }
            }
            _ => Err(self
                .unexpected("tuple pattern element")
                .with_hint("use identifiers, `_`, or nested `(...)` patterns")),
        }
    }

    fn parse_destructure_tuple(&mut self) -> Result<DestructurePattern, Diagnostic> {
        let span = self
            .expect_kind(TokenKind::LParen, "`(` to start tuple pattern")
            .map_err(|d| d.with_hint("write `(a, b) = expr`"))?;
        if self.at(&TokenKind::RParen) {
            return Err(Diagnostic::new(
                Code::Syntax,
                span,
                "tuple pattern requires at least two elements",
            )
            .with_hint("write `(a, b) = expr`"));
        }
        let mut elems = Vec::new();
        loop {
            elems.push(self.parse_destructure_elem()?);
            if self.at(&TokenKind::Comma) {
                self.bump();
                if self.at(&TokenKind::RParen) {
                    break;
                }
                continue;
            }
            break;
        }
        self.expect_kind(TokenKind::RParen, "`)` to close tuple pattern")
            .map_err(|d| d.with_hint("separate tuple pattern elements with `,`"))?;
        if elems.len() < 2 {
            return Err(Diagnostic::new(
                Code::Syntax,
                span,
                "tuple pattern requires at least two elements",
            )
            .with_hint("write `(a, b) = expr`"));
        }
        Ok(DestructurePattern::Tuple { elems, span })
    }

    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        self.bump(); // `if` or `elif`
        let cond = self.parse_expr()?;
        let then_body = self.parse_block()?;
        let else_body = if self.at(&TokenKind::Elif) {
            Some(vec![self.parse_if()?])
        } else if self.at(&TokenKind::Else) {
            self.bump();
            Some(self.parse_block()?)
        } else {
            None
        };
        Ok(Stmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    fn parse_match(&mut self) -> Result<Stmt, Diagnostic> {
        let span = self.bump().span; // `match`
        let scrutinee = self.parse_expr()?;
        self.expect_kind(TokenKind::Colon, "`:` after match expression")
            .map_err(|d| d.with_hint("write `match expr:`"))?;
        self.expect_kind(TokenKind::Newline, "newline after `:`")
            .map_err(|d| d.with_hint("put `case` arms on indented lines below"))?;
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented `case` list")
                .with_hint("indent each `case` arm by one level"));
        }
        self.bump();
        let mut arms = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                self.bump();
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(self.unexpected("dedent to end the match"));
            }
            let arm_span = self
                .expect_kind(TokenKind::Case, "`case`")
                .map_err(|d| d.with_hint("each arm starts with `case Pattern:`"))?;
            let pattern = self.parse_pattern()?;
            let guard = if self.at(&TokenKind::If) {
                self.bump();
                Some(self.parse_expr()?)
            } else {
                None
            };
            let body = self.parse_block()?;
            arms.push(MatchArm {
                pattern,
                guard,
                body,
                span: arm_span,
            });
        }
        if arms.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                span,
                "`match` must have at least one `case` arm",
            ));
        }
        Ok(Stmt::Match {
            scrutinee,
            arms,
            span,
        })
    }

    fn parse_pattern(&mut self) -> Result<Pattern, Diagnostic> {
        let first = self.parse_pattern_atom()?;
        if !self.at(&TokenKind::Pipe) {
            return Ok(first);
        }
        let span = first.span();
        let mut alternatives = vec![first];
        while self.at(&TokenKind::Pipe) {
            self.bump();
            alternatives.push(self.parse_pattern_atom()?);
        }
        Ok(Pattern::Or { alternatives, span })
    }

    fn parse_pattern_atom(&mut self) -> Result<Pattern, Diagnostic> {
        match &self.peek().kind {
            TokenKind::LParen => self.parse_tuple_match_pattern(),
            TokenKind::Minus => {
                let span = self.bump().span;
                match &self.peek().kind {
                    TokenKind::Int(value) => {
                        let value = *value;
                        self.bump();
                        let Some(value) = value.checked_neg() else {
                            return Err(Diagnostic::new(
                                Code::Syntax,
                                span,
                                "integer pattern literal out of range",
                            ));
                        };
                        Ok(Pattern::Int { value, span })
                    }
                    _ => Err(self
                        .unexpected("integer literal after `-` in pattern")
                        .with_hint("negative patterns look like `-1`")),
                }
            }
            TokenKind::Int(value) => {
                let value = *value;
                let span = self.bump().span;
                Ok(Pattern::Int { value, span })
            }
            TokenKind::True => {
                let span = self.bump().span;
                Ok(Pattern::Bool { value: true, span })
            }
            TokenKind::False => {
                let span = self.bump().span;
                Ok(Pattern::Bool { value: false, span })
            }
            TokenKind::Str(value) => {
                let value = value.clone();
                let span = self.bump().span;
                Ok(Pattern::Str { value, span })
            }
            TokenKind::Ident(_) => {
                let (first, first_span) = self.expect_ident("pattern")?;
                if first == "ref" && matches!(&self.peek().kind, TokenKind::Ident(_)) {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        first_span,
                        "reference patterns are not supported",
                    )
                    .with_hint("bind values by value or match a cloned scrutinee"));
                }
                if self.at(&TokenKind::Dot) {
                    self.bump();
                    let (second, second_span) = self
                        .expect_ident("variant name after `.`")
                        .map_err(|d| d.with_hint("write `Enum.Variant`"))?;
                    let bindings = self.parse_pattern_bindings()?;
                    return Ok(Pattern::Variant {
                        qualifier: Some(first),
                        name: second,
                        name_span: second_span,
                        bindings,
                        span: first_span,
                    });
                }
                if self.at(&TokenKind::LParen) {
                    let bindings = self.parse_pattern_bindings()?;
                    return Ok(Pattern::Variant {
                        qualifier: None,
                        name: first,
                        name_span: first_span,
                        bindings,
                        span: first_span,
                    });
                }
                if first == "_" {
                    Ok(Pattern::Wildcard { span: first_span })
                } else {
                    Ok(Pattern::Ident {
                        name: first,
                        span: first_span,
                    })
                }
            }
            _ => Err(self.unexpected("pattern").with_hint(
                "patterns look like `_`, literals, `(p1, p2)`, `Some(x)`, `None`, or `Shape.Circle(r)`",
            )),
        }
    }

    fn parse_pattern_bindings(&mut self) -> Result<Vec<DestructurePattern>, Diagnostic> {
        let mut bindings = Vec::new();
        if self.at(&TokenKind::LParen) {
            self.bump();
            if !self.at(&TokenKind::RParen) {
                loop {
                    bindings.push(self.parse_destructure_elem().map_err(|d| {
                        d.with_hint(
                            "bind variant fields with identifiers or tuple patterns, e.g. `Some(v)` or `Pair.P((a, b))`",
                        )
                    })?);
                    if self.at(&TokenKind::Comma) {
                        self.bump();
                        if self.at(&TokenKind::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            self.expect_kind(TokenKind::RParen, "`)` after pattern bindings")?;
        }
        Ok(bindings)
    }

    fn parse_tuple_match_pattern(&mut self) -> Result<Pattern, Diagnostic> {
        let span = self.expect_kind(TokenKind::LParen, "`(` to start tuple pattern")?;
        if self.at(&TokenKind::RParen) {
            return Err(Diagnostic::new(
                Code::Syntax,
                span,
                "tuple pattern requires at least two elements",
            )
            .with_hint("write `(p1, p2)`"));
        }
        let mut elems = Vec::new();
        loop {
            elems.push(self.parse_pattern()?);
            if self.at(&TokenKind::Comma) {
                self.bump();
                if self.at(&TokenKind::RParen) {
                    break;
                }
                continue;
            }
            break;
        }
        self.expect_kind(TokenKind::RParen, "`)` to close tuple pattern")
            .map_err(|d| d.with_hint("separate tuple pattern elements with `,`"))?;
        if elems.len() < 2 {
            return Err(Diagnostic::new(
                Code::Syntax,
                span,
                "tuple pattern requires at least two elements",
            )
            .with_hint("write `(p1, p2)`"));
        }
        Ok(Pattern::Tuple { elems, span })
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_and()?;
        while self.at(&TokenKind::Or) {
            let op_span = self.bump().span;
            let rhs = self.parse_and()?;
            lhs = Expr::Binary {
                op: BinOp::Or,
                op_span,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_not()?;
        while self.at(&TokenKind::And) {
            let op_span = self.bump().span;
            let rhs = self.parse_not()?;
            lhs = Expr::Binary {
                op: BinOp::And,
                op_span,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Expr, Diagnostic> {
        if self.at(&TokenKind::Not) {
            let op_span = self.bump().span;
            let expr = self.parse_not()?;
            Ok(Expr::Unary {
                op: UnaryOp::Not,
                op_span,
                expr: Box::new(expr),
            })
        } else {
            self.parse_comparison()
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_additive()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Eq => BinOp::Eq,
                TokenKind::Ne => BinOp::Ne,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            let op_span = self.bump().span;
            let rhs = self.parse_additive()?;
            lhs = Expr::Binary {
                op,
                op_span,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_additive(&mut self) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_multiplicative()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let op_span = self.bump().span;
            let rhs = self.parse_multiplicative()?;
            lhs = Expr::Binary {
                op,
                op_span,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            let op_span = self.bump().span;
            let rhs = self.parse_unary()?;
            lhs = Expr::Binary {
                op,
                op_span,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        if self.at(&TokenKind::Minus) {
            let op_span = self.bump().span;
            let expr = self.parse_unary()?;
            Ok(Expr::Unary {
                op: UnaryOp::Neg,
                op_span,
                expr: Box::new(expr),
            })
        } else {
            let atom = self.parse_primary()?;
            self.parse_postfix(atom)
        }
    }

    fn parse_postfix(&mut self, mut expr: Expr) -> Result<Expr, Diagnostic> {
        loop {
            if self.at(&TokenKind::Dot) {
                self.bump();
                let (member, member_span, numeric) = match &self.peek().kind {
                    TokenKind::Int(value) if *value >= 0 => {
                        let value = *value;
                        let span = self.bump().span;
                        (value.to_string(), span, true)
                    }
                    _ => {
                        let (name, span) = self
                            .expect_ident("field or method name after `.`")
                            .map_err(|d| {
                                d.with_hint("write `value.field`, `value.clone()`, or `tuple.0`")
                            })?;
                        (name, span, false)
                    }
                };
                if numeric {
                    if self.at(&TokenKind::LParen) {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            member_span,
                            format!("tuple field `{member}` is not callable"),
                        )
                        .with_hint("tuple fields are accessed with `tuple.0`, not called"));
                    }
                    expr = Expr::Field {
                        base: Box::new(expr),
                        field: member,
                        field_span: member_span,
                        span: member_span,
                    };
                    continue;
                }
                if self.at(&TokenKind::LParen) {
                    let args = self.parse_call_args()?;
                    expr = Expr::MethodCall {
                        receiver: Box::new(expr),
                        method: member,
                        method_span: member_span,
                        type_args: Vec::new(),
                        args,
                        span: member_span,
                    };
                } else if self.at_call_type_args() {
                    let type_args = self.parse_type_args()?;
                    let args = self.parse_call_args()?;
                    expr = Expr::MethodCall {
                        receiver: Box::new(expr),
                        method: member,
                        method_span: member_span,
                        type_args,
                        args,
                        span: member_span,
                    };
                } else {
                    expr = Expr::Field {
                        base: Box::new(expr),
                        field: member,
                        field_span: member_span,
                        span: member_span,
                    };
                }
            } else if self.at(&TokenKind::LBracket) {
                let span = self.bump().span;
                let index = self.parse_expr()?;
                self.expect_kind(TokenKind::RBracket, "`]` after index")
                    .map_err(|d| d.with_hint("write `xs[i]`"))?;
                expr = Expr::Index {
                    base: Box::new(expr),
                    index: Box::new(index),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let tok = self.peek();
        match &tok.kind {
            TokenKind::Int(value) => {
                let value = *value;
                let span = self.bump().span;
                Ok(Expr::Int(value, span))
            }
            TokenKind::True => {
                let span = self.bump().span;
                Ok(Expr::Bool(true, span))
            }
            TokenKind::False => {
                let span = self.bump().span;
                Ok(Expr::Bool(false, span))
            }
            TokenKind::Str(value) => {
                let value = value.clone();
                let span = self.bump().span;
                Ok(Expr::Str(value, span))
            }
            TokenKind::Ident(name) => {
                let name = name.clone();
                let span = self.bump().span;
                if self.at(&TokenKind::LParen) {
                    let args = self.parse_call_args()?;
                    Ok(Expr::Call(Call {
                        callee: name,
                        callee_span: span,
                        type_args: Vec::new(),
                        args,
                        span,
                    }))
                } else if self.at_call_type_args() {
                    let type_args = self.parse_type_args()?;
                    let args = self.parse_call_args()?;
                    Ok(Expr::Call(Call {
                        callee: name,
                        callee_span: span,
                        type_args,
                        args,
                        span,
                    }))
                } else {
                    Ok(Expr::Ident(name, span))
                }
            }
            TokenKind::LBracket => {
                let span = self.bump().span;
                let mut items = Vec::new();
                if !self.at(&TokenKind::RBracket) {
                    loop {
                        items.push(self.parse_expr()?);
                        if self.at(&TokenKind::Comma) {
                            self.bump();
                            if self.at(&TokenKind::RBracket) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RBracket, "`]` to close list literal")
                    .map_err(|d| d.with_hint("separate list items with `,`"))?;
                Ok(Expr::ListLit { items, span })
            }
            TokenKind::LParen => {
                let span = self.bump().span;
                let first = self.parse_expr()?;
                if self.at(&TokenKind::Comma) {
                    let mut items = vec![first];
                    while self.at(&TokenKind::Comma) {
                        self.bump();
                        if self.at(&TokenKind::RParen) {
                            break;
                        }
                        items.push(self.parse_expr()?);
                    }
                    if !self.at(&TokenKind::RParen) {
                        return Err(self
                            .unexpected("`)` to close tuple literal")
                            .with_hint("separate tuple items with `,`"));
                    }
                    self.bump();
                    if items.len() < 2 {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            span,
                            "tuple literal requires at least two elements",
                        )
                        .with_hint("write `(a, b)` or use the single expression directly"));
                    }
                    return Ok(Expr::TupleLit { items, span });
                }
                if !self.at(&TokenKind::RParen) {
                    return Err(self
                        .unexpected("`)` to close parenthesized expression")
                        .with_hint("add `)`"));
                }
                self.bump();
                Ok(first)
            }
            _ => Err(self.unexpected("expression")),
        }
    }

    /// Lookahead for explicit call type arguments: `Name[Types](`. Brackets
    /// may nest for compound types such as `List[Int]`, and the call `(` must
    /// immediately follow the matching `]` so `xs[i]` stays an index.
    fn at_call_type_args(&self) -> bool {
        if !self.at(&TokenKind::LBracket) {
            return false;
        }
        let mut depth = 0usize;
        let mut index = self.pos;
        while index < self.tokens.len() {
            match &self.tokens[index].kind {
                TokenKind::LBracket => depth += 1,
                TokenKind::RBracket => {
                    depth -= 1;
                    if depth == 0 {
                        return self
                            .tokens
                            .get(index + 1)
                            .is_some_and(|token| matches!(&token.kind, TokenKind::LParen));
                    }
                }
                TokenKind::Eof => return false,
                _ => {}
            }
            index += 1;
        }
        false
    }

    fn parse_type_args(&mut self) -> Result<Vec<TypeAnn>, Diagnostic> {
        self.expect_kind(TokenKind::LBracket, "`[` to start type arguments")
            .map_err(|d| d.with_hint("write `f[Int](...)`"))?;
        let mut args = Vec::new();
        loop {
            args.push(self.parse_type()?);
            if self.at(&TokenKind::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        self.expect_kind(TokenKind::RBracket, "`]` to close type arguments")
            .map_err(|d| d.with_hint("write `f[Int](...)`"))?;
        Ok(args)
    }

    fn parse_call_args(&mut self) -> Result<Vec<Expr>, Diagnostic> {
        self.bump(); // `(`
        let mut args = Vec::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if self.at(&TokenKind::Comma) {
                    self.bump();
                    if self.at(&TokenKind::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        if !self.at(&TokenKind::RParen) {
            return Err(self
                .unexpected("`)` to close call")
                .with_hint("add `)` to close the call, or separate arguments with `,`"));
        }
        self.bump();
        Ok(args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;

    fn parse_str(source: &str) -> Result<Program, Diagnostic> {
        parse(&lexer::lex(source)?)
    }

    #[test]
    fn parses_hello_program() {
        let program = parse_str("def main():\n    print(\"hello\")\n").unwrap();
        assert_eq!(program.functions.len(), 1);
        let f = &program.functions[0];
        assert_eq!(f.name, "main");
        assert_eq!(f.body.len(), 1);
        match &f.body[0] {
            Stmt::Expr(Expr::Call(call)) => {
                assert_eq!(call.callee, "print");
                assert_eq!(call.args.len(), 1);
            }
            other => panic!("unexpected statement: {other:?}"),
        }
    }

    #[test]
    fn parses_struct_and_enum_declarations() {
        let program = parse_str(
            "struct Point:\n    x: Int\n    y: Int\n\nenum Shape:\n    Circle(Int)\n    Empty\n\ndef main():\n    p = Point(1, 2)\n    s = Shape.Circle(p.x)\n",
        )
        .unwrap();
        assert_eq!(program.structs.len(), 1);
        assert_eq!(program.structs[0].fields.len(), 2);
        assert_eq!(program.enums.len(), 1);
        assert_eq!(program.enums[0].variants.len(), 2);
    }

    #[test]
    fn parses_types_generics_and_refs() {
        let program = parse_str(
            "def f(xs: List[Int], p: ref Point, n: mut ref Int) -> Option[Int]:\n    return None\n\ndef main():\n    return\n",
        )
        .unwrap();
        let f = &program.functions[0];
        assert_eq!(f.params.len(), 3);
        assert!(matches!(
            &f.params[0].ty.kind,
            TypeAnnKind::Generic { name, args } if name == "List" && args.len() == 1
        ));
        assert!(matches!(
            &f.params[1].ty.kind,
            TypeAnnKind::Ref { mutable: false, .. }
        ));
        assert!(matches!(
            &f.params[2].ty.kind,
            TypeAnnKind::Ref { mutable: true, .. }
        ));
    }

    #[test]
    fn parses_vector_type_annotations() {
        let program = parse_str(
            "def f(a: Vector[Int, 4], b: Vector[Bool, 2]) -> Vector[Int, 4]:\n    return a\n\ndef main():\n    return\n",
        )
        .unwrap();
        let f = &program.functions[0];
        match &f.params[0].ty.kind {
            TypeAnnKind::Vector { elem, lanes } => {
                assert_eq!(*lanes, 4);
                assert!(matches!(elem.kind, TypeAnnKind::Name(ref name) if name == "Int"));
            }
            other => panic!("unexpected type: {other:?}"),
        }
        match &f.params[1].ty.kind {
            TypeAnnKind::Vector { elem, lanes } => {
                assert_eq!(*lanes, 2);
                assert!(matches!(elem.kind, TypeAnnKind::Name(ref name) if name == "Bool"));
            }
            other => panic!("unexpected type: {other:?}"),
        }
        match f.ret.as_ref().map(|ret| &ret.kind) {
            Some(TypeAnnKind::Vector { lanes, .. }) => assert_eq!(*lanes, 4),
            other => panic!("unexpected return type: {other:?}"),
        }
        for bad in [
            "def f(a: Vector[Int]):\n    return\n",
            "def f(a: Vector[Int, n]):\n    return\n",
            "def f(a: Vector):\n    return\n",
        ] {
            if let Err(error) = parse_str(bad) {
                assert_eq!(error.code, Code::Syntax, "{bad:?}");
            }
        }
        assert!(parse_str("def f(a: Vector[Int, n]):\n    return\n").is_err());
        assert!(parse_str("def f(a: Vector[Int]):\n    return\n").is_err());
    }

    #[test]
    fn parses_generic_function_type_parameters() {
        let program = parse_str(
            "def id[T](x: T) -> T:\n    return x\n\ndef pair[A, B](a: A, b: B) -> B:\n    return b\n",
        )
        .unwrap();
        let id = &program.functions[0];
        assert_eq!(id.type_params.len(), 1);
        assert_eq!(id.type_params[0].name, "T");
        let pair = &program.functions[1];
        let names: Vec<&str> = pair.type_params.iter().map(|tp| tp.name.as_str()).collect();
        assert_eq!(names, vec!["A", "B"]);

        let err = parse_str("def empty[]() -> Int:\n    return 0\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("type parameter list requires"));
    }

    #[test]
    fn parses_generic_struct_and_enum_declarations() {
        let program = parse_str(
            "struct Box[T]:\n    v: T\n\nstruct Pair[A, B]:\n    first: A\n    second: B\n\nenum Maybe[T]:\n    Some(T)\n    None\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.structs.len(), 2);
        assert_eq!(program.structs[0].type_params.len(), 1);
        assert_eq!(program.structs[0].type_params[0].name, "T");
        let pair: Vec<&str> = program.structs[1]
            .type_params
            .iter()
            .map(|tp| tp.name.as_str())
            .collect();
        assert_eq!(pair, vec!["A", "B"]);
        assert_eq!(program.enums.len(), 1);
        assert_eq!(program.enums[0].type_params.len(), 1);
        assert_eq!(program.enums[0].type_params[0].name, "T");

        let err = parse_str("struct Box[]:\n    v: Int\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("type parameter list requires"));
        let err = parse_str("enum Maybe[]:\n    None\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("type parameter list requires"));
    }

    #[test]
    fn parses_export_functions() {
        let program = parse_str(
            "export \"C\" def add(a: Int, b: Int) -> Int:\n    return a + b\n\nexport \"C\" def ping():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.functions.len(), 2);
        assert_eq!(program.functions[0].name, "add");
        let export = program.functions[0].export.as_ref().unwrap();
        assert_eq!(export.abi, "C");
        assert_eq!(program.functions[0].params.len(), 2);
        assert!(program.functions[1].export.is_some());
        assert!(program.functions[1].ret.is_none());

        let err = parse_str("export \"C\" def \n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        let err = parse_str("export def x():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        let err = parse_str("export \"C\" x():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn parses_native_rust_abi_declarations_and_exports() {
        let program = parse_str(
            "extern \"Rust\":\n    def native_add(a: Int, b: Int) -> Int\n    def native_len(text: Str) -> Int\n\nexport \"Rust\" def native_not(flag: Bool) -> Bool:\n    return not flag\n",
        )
        .unwrap();
        assert_eq!(program.externs.len(), 1);
        assert_eq!(program.externs[0].abi, "Rust");
        assert_eq!(program.externs[0].functions.len(), 2);
        assert_eq!(program.externs[0].functions[1].name, "native_len");
        assert_eq!(program.functions.len(), 1);
        let export = program.functions[0].export.as_ref().unwrap();
        assert_eq!(export.abi, "Rust");
        assert_eq!(program.functions[0].name, "native_not");
    }

    #[test]
    fn parses_module_header_and_public_declarations() {
        let program = parse_str(
            "module app\n\npub struct P:\n    x: Int\n\npub enum E:\n    A\n\npub def f() -> Int:\n    return 1\n\ndef g():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.module.as_ref().unwrap().name, "app");
        assert!(program.structs[0].visible);
        assert!(program.enums[0].visible);
        assert!(program.functions[0].visible);
        assert!(!program.functions[1].visible);

        let err = parse_str("def main():\n    return\n\nmodule app\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("`module` must be the first top-level item")
        );
        let reexport = parse_str("pub import \"a.octo\"\n").unwrap();
        assert!(reexport.imports[0].visible);
        let err = parse_str("pub test \"x\":\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains(
            "expected `def`, `struct`, `enum`, `trait`, `const`, or `import` after `pub`"
        ));
        let err = parse_str("pub export \"C\" def f():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn parses_struct_field_visibility() {
        let program =
            parse_str("pub struct Pair:\n    pub a: Int\n    b: Bool\n\ndef main():\n    return\n")
                .unwrap();
        let fields = &program.structs[0].fields;
        assert_eq!(fields.len(), 2);
        assert!(fields[0].visible);
        assert!(!fields[1].visible);
        let err =
            parse_str("pub struct Bad:\n    pub : Int\n\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("expected field name"));
    }

    #[test]
    fn parses_struct_method_declarations_and_calls() {
        let program = parse_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return self.x + self.y\n\ndef main():\n    p = Point(1, 2)\n    print(p.norm())\n",
        )
        .unwrap();
        assert_eq!(program.functions.len(), 2);
        let method = &program.functions[0];
        assert_eq!(method.name, "Point.norm");
        assert_eq!(method.method_of.as_deref(), Some("Point"));
        assert_eq!(method.params[0].name, "self");
        assert!(program.functions[1].method_of.is_none());
    }

    #[test]
    fn parses_place_assignment_targets() {
        let program = parse_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef main():\n    p = Point(1, 2)\n    p.x = 5\n    xs = [1, 2]\n    xs[0] = p.x\n",
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(
            &body[1],
            Stmt::AssignPlace {
                target: Expr::Field { field, .. },
                ..
            } if field == "x"
        ));
        assert!(matches!(
            &body[3],
            Stmt::AssignPlace {
                target: Expr::Index { .. },
                ..
            }
        ));
        let err = parse_str(
            "struct Point:\n    x: Int\n\ndef make() -> Point:\n    return Point(1)\n\ndef main():\n    make().x = 2\n",
        )
        .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("assignment target"));
    }

    #[test]
    fn parses_compound_assignment_statements() {
        let program = parse_str(
            "struct Point:\n    x: Int\n\ndef main():\n    x = 1\n    x += 2\n    p = Point(3)\n    p.x -= 1\n    xs = [1, 2]\n    xs[0] *= 5\n    x /= 2\n    x %= 2\n",
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(
            &body[1],
            Stmt::CompoundAssign { target: Expr::Ident(name, _), op: BinOp::Add, .. } if name == "x"
        ));
        assert!(matches!(
            &body[3],
            Stmt::CompoundAssign { target: Expr::Field { field, .. }, op: BinOp::Sub, .. } if field == "x"
        ));
        assert!(matches!(
            &body[5],
            Stmt::CompoundAssign {
                target: Expr::Index { .. },
                op: BinOp::Mul,
                ..
            }
        ));
        assert!(matches!(
            &body[6],
            Stmt::CompoundAssign { op: BinOp::Div, .. }
        ));
        assert!(matches!(
            &body[7],
            Stmt::CompoundAssign { op: BinOp::Mod, .. }
        ));

        let err =
            parse_str("def f() -> Int:\n    return 1\n\ndef main():\n    f() += 1\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("assignment target"));
    }

    #[test]
    fn parses_swap_statements_only_in_reversed_place_form() {
        let program = parse_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef main():\n    a = 1\n    b = 2\n    a, b = b, a\n    p = Point(1, 2)\n    xs = [1, 2]\n    p.x, xs[0] = xs[0], p.x\n",
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(
            &body[2],
            Stmt::Swap {
                first: Expr::Ident(a, _),
                second: Expr::Ident(b, _),
                ..
            } if a == "a" && b == "b"
        ));
        assert!(matches!(
            &body[5],
            Stmt::Swap {
                first: Expr::Field { field, .. },
                second: Expr::Index { .. },
                ..
            } if field == "x"
        ));

        let err = parse_str("def main():\n    a = 1\n    b = 2\n    a, b = b\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("parallel assignment expects 2 value(s), found 1")
        );

        let err = parse_str("def f() -> Int:\n    return 1\n\ndef main():\n    f(), 1 = 1, f()\n")
            .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("parallel assignment target"));
    }

    #[test]
    fn parses_parallel_assignment_statements() {
        let program = parse_str(
            "def main():\n    a = 1\n    b = 2\n    c = 3\n    a, b = a + 1, b + 1\n    a, b, c = c, a, b\n", 
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(
            &body[3],
            Stmt::ParallelAssign { targets, values, .. }
                if targets.len() == 2 && values.len() == 2
        ));
        assert!(matches!(
            &body[4],
            Stmt::ParallelAssign { targets, values, .. }
                if targets.len() == 3 && values.len() == 3
        ));
    }

    #[test]
    fn parses_tuple_destructuring_statements() {
        let program = parse_str(
            "def main():\n    p = (1, True)\n    (a, b) = p\n    (c, (d, _)) = (2, (3, 4))\n    (e) = 5\n",
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(
            &body[1],
            Stmt::Destructure {
                pattern: DestructurePattern::Tuple { elems, .. },
                value: Expr::Ident(name, _),
                ..
            } if name == "p" && elems.len() == 2
        ));
        assert!(matches!(
            &body[2],
            Stmt::Destructure {
                pattern: DestructurePattern::Tuple { elems, .. },
                value: Expr::TupleLit { items, .. },
                ..
            } if elems.len() == 2 && items.len() == 2
        ));
        let pattern = match &body[2] {
            Stmt::Destructure { pattern, .. } => pattern,
            other => panic!("unexpected statement: {other:?}"),
        };
        let DestructurePattern::Tuple { elems, .. } = pattern else {
            panic!("expected tuple pattern");
        };
        assert!(matches!(
            &elems[1],
            DestructurePattern::Tuple { elems, .. } if matches!(&elems[1], DestructurePattern::Wildcard { .. })
        ));
        // Parenthesized single-identifier grouping assignment stays an assign.
        assert!(matches!(
            &body[3],
            Stmt::Assign { name, .. } if name == "e"
        ));

        let err = parse_str("def main():\n    (a,) = (1, 2)\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("tuple pattern requires at least two elements")
        );

        let err = parse_str("def main():\n    (a, 1) = (1, 2)\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("expected tuple pattern element"));

        let program = parse_str("def main():\n    a = 1\n    b = 2\n    a, b = b, a\n").unwrap();
        assert!(matches!(&program.functions[0].body[2], Stmt::Swap { .. }));
    }

    #[test]
    fn parses_let_bindings_and_let_tuple_patterns() {
        let program = parse_str(
            "def main():\n    let x = 1\n    let y: Int = x + 1\n    let (a, b) = (x, y)\n    let (c, (d, _)) = (a, (b, x))\n    print(d)\n",
        )
        .unwrap();
        let body = &program.functions[0].body;
        assert!(matches!(&body[0], Stmt::Let { name, annotation: None, .. } if name == "x"));
        assert!(matches!(
            &body[1],
            Stmt::Let {
                name,
                annotation: Some(_),
                ..
            } if name == "y"
        ));
        assert!(matches!(
            &body[2],
            Stmt::LetDestructure {
                pattern: DestructurePattern::Tuple { elems, .. },
                ..
            } if elems.len() == 2
        ));
        assert!(matches!(
            &body[3],
            Stmt::LetDestructure {
                pattern: DestructurePattern::Tuple { elems, .. },
                ..
            } if elems.len() == 2
        ));

        let err = parse_str("def main():\n    let _ = 1\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("`let _` is not a supported binding"));
        let err = parse_str("def main():\n    let (a,) = (1, 2)\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("tuple pattern requires at least two elements")
        );
    }

    #[test]
    fn parses_extern_block() {
        let program = parse_str(
            "extern \"C\":\n    def rs_add(a: Int, b: Int) -> Int\n    def rs_not(flag: Bool) -> Bool\n\ndef main():\n    print(rs_add(1, 2))\n",
        )
        .unwrap();
        assert_eq!(program.externs.len(), 1);
        let block = &program.externs[0];
        assert_eq!(block.abi, "C");
        assert_eq!(block.functions.len(), 2);
        assert_eq!(block.functions[0].name, "rs_add");
        assert_eq!(block.functions[0].params.len(), 2);
        assert_eq!(
            block.functions[0].ret.as_ref().unwrap().kind,
            TypeAnnKind::Name("Int".to_string())
        );
        assert_eq!(block.functions[1].name, "rs_not");
        assert_eq!(block.functions.len(), 2);
    }

    #[test]
    fn parses_contracts_invariants_tests_and_imports() {
        let program = parse_str(
            "import \"lib/math.octo\"\nimport prelude\n\ndef f(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x\n    while x > 0:\n        invariant x >= 0\n        assert x >= 0\n    return x\n\ntest \"works\":\n    assert f(1) == 1\n",
        )
        .unwrap();
        assert_eq!(program.imports.len(), 2);
        assert!(matches!(
            &program.imports[0].target,
            ImportTarget::File(path) if path == "lib/math.octo"
        ));
        assert!(matches!(&program.imports[1].target, ImportTarget::Prelude));
        let f = &program.functions[0];
        assert_eq!(f.requires.len(), 1);
        assert_eq!(f.ensures.len(), 1);
        match &f.body[0] {
            Stmt::While {
                invariants, body, ..
            } => {
                assert_eq!(invariants.len(), 1);
                assert!(matches!(body[0], Stmt::Assert { .. }));
            }
            other => panic!("unexpected statement: {other:?}"),
        }
        assert_eq!(program.tests.len(), 1);
        assert_eq!(program.tests[0].name, "works");
    }

    #[test]
    fn parses_tuple_types_literals_and_numeric_fields() {
        let program = parse_str(
            "def pair(a: Int, b: Str) -> (Int, Str):\n    return (a, b)\n\ndef main():\n    p: (Int, Str) = (1, \"x\" + \"\")\n    print(p.0)\n    q = (2, True)\n",
        )
        .unwrap();
        match &program.functions[0].ret {
            Some(TypeAnn {
                kind: TypeAnnKind::Tuple { elems },
                ..
            }) => assert_eq!(elems.len(), 2),
            other => panic!("expected tuple return type, found {other:?}"),
        }
        match &program.functions[0].body[0] {
            Stmt::Return {
                value: Some(Expr::TupleLit { items, .. }),
                ..
            } => {
                assert_eq!(items.len(), 2)
            }
            other => panic!("expected tuple literal return, found {other:?}"),
        }
        match &program.functions[1].body[0] {
            Stmt::Assign {
                annotation:
                    Some(TypeAnn {
                        kind: TypeAnnKind::Tuple { elems },
                        ..
                    }),
                value: Expr::TupleLit { items, .. },
                ..
            } => {
                assert_eq!(elems.len(), 2);
                assert_eq!(items.len(), 2);
            }
            other => panic!("expected annotated tuple assignment, found {other:?}"),
        }
        match &program.functions[1].body[1] {
            Stmt::Expr(Expr::Call(call)) => match &call.args[0] {
                Expr::Field { field, .. } => assert_eq!(field, "0"),
                other => panic!("expected numeric tuple field, found {other:?}"),
            },
            other => panic!("expected print call, found {other:?}"),
        }

        // Parenthesized expressions remain grouping, not one-element tuples.
        let program = parse_str("def main():\n    x = (1 + 2) * 3\n").unwrap();
        assert!(matches!(
            &program.functions[0].body[0],
            Stmt::Assign {
                value: Expr::Binary { .. },
                ..
            }
        ));
        let err = parse_str("def main():\n    x = (1,)\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("tuple literal requires at least two"));
        let err = parse_str("def main():\n    x: (Int,) = 1\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("tuple type requires at least two"));
        let err =
            parse_str("def main():\n    p: (Int, Bool) = (1, True)\n    p.0()\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("tuple field `0` is not callable"));
    }

    #[test]
    fn parses_import_aliases_and_rejects_malformed_alias() {
        let program = parse_str(
            "import \"lib/math.octo\" as math\nimport prelude as p\npub import \"lib/math.octo\"\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.imports.len(), 3);
        assert_eq!(program.imports[0].alias.as_deref(), Some("math"));
        assert!(!program.imports[0].visible);
        assert_eq!(program.imports[1].alias.as_deref(), Some("p"));
        assert!(!program.imports[1].visible);
        assert!(program.imports[2].visible);
        assert!(program.imports[2].alias.is_none());

        let err =
            parse_str("import \"lib/math.octo\" as\n\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("expected module alias after `as`"));

        let err =
            parse_str("import \"lib/math.octo\" as as\n\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("module alias cannot be `as`"));

        let err =
            parse_str("import \"lib/math.octo\" as *\n\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("glob imports (`as *`) are not supported")
        );
        assert!(
            err.hint
                .as_deref()
                .is_some_and(|hint| hint.contains("explicit alias"))
        );
    }

    #[test]
    fn rejects_contract_clauses_after_statements() {
        let err =
            parse_str("def f(x: Int) -> Int:\n    y = x\n    requires y >= 0\n    return y\n")
                .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(
            err.message
                .contains("contract clauses must appear before statements")
        );
    }

    #[test]
    fn parses_const_declarations() {
        let program = parse_str(
            "const A: Int = 1 + 2\npub const NAME: Str = \"octo\"\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.constants.len(), 2);
        assert_eq!(program.constants[0].name, "A");
        assert!(!program.constants[0].visible);
        assert_eq!(program.constants[1].name, "NAME");
        assert!(program.constants[1].visible);
        assert!(matches!(program.constants[0].value, Expr::Binary { .. }));
        assert!(matches!(
            program.constants[1].ty.kind,
            TypeAnnKind::Name(ref name) if name == "Str"
        ));
    }

    #[test]
    fn rejects_malformed_const_declaration() {
        let err = parse_str("const A = 1\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("expected `:` after constant name"));
        let err = parse_str("pub const\ndef main():\n    return\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn parses_or_patterns_in_tuple_matches() {
        let program = parse_str(
            "def main():\n    p = (1, True)\n    match p:\n        case (1 | 2, True | False):\n            print(1)\n",
        )
        .unwrap();
        let Stmt::Match { arms, .. } = &program.functions[0].body[1] else {
            panic!("expected match statement");
        };
        let Pattern::Tuple { elems, .. } = &arms[0].pattern else {
            panic!("expected tuple pattern");
        };
        let Pattern::Or { alternatives, .. } = &elems[0] else {
            panic!("expected or-pattern");
        };
        assert_eq!(alternatives.len(), 2);
        assert!(matches!(alternatives[0], Pattern::Int { value: 1, .. }));
        assert!(matches!(alternatives[1], Pattern::Int { value: 2, .. }));
        assert!(matches!(elems[1], Pattern::Or { .. }));

        let err = parse_str(
            "def main():\n    p = (1, 2)\n    match p:\n        case (1 |, 2):\n            print(1)\n",
        )
        .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn parses_tuple_match_patterns() {
        let program = parse_str(
            "def main():\n    p = (1, True)\n    match p:\n        case (1, True):\n            print(1)\n        case ((-2, \"a\"), _):\n            print(2)\n",
        )
        .unwrap();
        let Stmt::Match { arms, .. } = &program.functions[0].body[1] else {
            panic!("expected match statement");
        };
        assert_eq!(arms.len(), 2);
        match &arms[0].pattern {
            Pattern::Tuple { elems, .. } => {
                assert!(matches!(elems[0], Pattern::Int { value: 1, .. }));
                assert!(matches!(elems[1], Pattern::Bool { value: true, .. }));
            }
            other => panic!("expected tuple pattern, found {other:?}"),
        }
        match &arms[1].pattern {
            Pattern::Tuple { elems, .. } => match &elems[0] {
                Pattern::Tuple { elems: inner, .. } => {
                    assert!(matches!(inner[0], Pattern::Int { value: -2, .. }));
                    assert!(matches!(inner[1], Pattern::Str { .. }));
                }
                other => panic!("expected nested tuple pattern, found {other:?}"),
            },
            other => panic!("expected tuple pattern, found {other:?}"),
        }
        let err =
            parse_str("def main():\n    match (1, 2):\n        case (1):\n            return\n")
                .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("at least two elements"));
    }

    #[test]
    fn parses_tuple_match_guards() {
        let program = parse_str(
            "def main():\n    p = (1, 2)\n    match p:\n        case (x, y) if x < y:\n            print(1)\n        case (x, y):\n            print(y)\n",
        )
        .unwrap();
        let Stmt::Match { arms, .. } = &program.functions[0].body[1] else {
            panic!("expected match statement");
        };
        assert_eq!(arms.len(), 2);
        let guard = arms[0].guard.as_ref().expect("first arm has guard");
        assert!(matches!(guard, Expr::Binary { .. }));
        assert!(arms[1].guard.is_none());
    }

    #[test]
    fn parses_enum_variant_tuple_patterns() {
        let program = parse_str(
            "enum E:\n    P((Int, Str))\n\ndef main():\n    match E.P((1, \"x\")):\n        case E.P((a, s)):\n            print(a)\n",
        )
        .unwrap();
        let Stmt::Match { arms, .. } = &program.functions[0].body[0] else {
            panic!("expected match statement");
        };
        let Pattern::Variant { bindings, .. } = &arms[0].pattern else {
            panic!("expected variant pattern");
        };
        assert_eq!(bindings.len(), 1);
        let DestructurePattern::Tuple { elems, .. } = &bindings[0] else {
            panic!("expected tuple field pattern");
        };
        assert!(matches!(elems[0], DestructurePattern::Bind { ref name, .. } if name == "a"));
        assert!(matches!(elems[1], DestructurePattern::Bind { ref name, .. } if name == "s"));
        let err = parse_str(
            "def main():\n    match Some((1, 2)):\n        case Some((a)):\n            return\n",
        )
        .unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert!(err.message.contains("at least two elements"));
    }

    #[test]
    fn parses_match_for_list_and_postfix() {
        let program = parse_str(
            "def main():\n    xs = [1, 2]\n    for x in xs:\n        print(x)\n    y = xs[0].clone()\n    match Some(y):\n        case Some(v):\n            print(v)\n        case None:\n            print(0)\n",
        )
        .unwrap();
        assert_eq!(program.functions[0].body.len(), 4);
    }

    #[test]
    fn parses_explicit_call_type_arguments_and_indexing() {
        let program = parse_str(
            "def f[T](x: T) -> T:\n    return x\n\ndef main():\n    xs = [1, 2]\n    i = 0\n    a = xs[i]\n    b = f[Int](xs[0])\n    c = value.method[List[Int]](1)\n    d = Type.assoc[Vector[Int, 4]]()\n",
        )
        .unwrap();
        let body = &program.functions[1].body;
        let values: Vec<&Expr> = body
            .iter()
            .map(|stmt| match stmt {
                Stmt::Assign { value, .. } => value,
                other => panic!("unexpected statement: {other:?}"),
            })
            .collect();
        assert!(matches!(values[2], Expr::Index { .. }));
        match values[3] {
            Expr::Call(call) => {
                assert_eq!(call.callee, "f");
                assert_eq!(call.type_args.len(), 1);
                assert!(matches!(
                    call.type_args[0].kind,
                    TypeAnnKind::Name(ref name) if name == "Int"
                ));
            }
            other => panic!("expected explicit generic call, found {other:?}"),
        }
        match values[4] {
            Expr::MethodCall {
                method, type_args, ..
            } => {
                assert_eq!(method, "method");
                assert!(matches!(
                    &type_args[0].kind,
                    TypeAnnKind::Generic { name, args }
                        if name == "List" && matches!(args[0].kind, TypeAnnKind::Name(ref inner) if inner == "Int")
                ));
            }
            other => panic!("expected explicit method call, found {other:?}"),
        }
        match values[5] {
            Expr::MethodCall {
                method, type_args, ..
            } => {
                assert_eq!(method, "assoc");
                assert!(matches!(
                    &type_args[0].kind,
                    TypeAnnKind::Vector { elem, lanes }
                        if *lanes == 4 && matches!(elem.kind, TypeAnnKind::Name(ref inner) if inner == "Int")
                ));
            }
            other => panic!("expected explicit associated call, found {other:?}"),
        }
    }
    #[test]
    fn parses_tuple_parameter_patterns() {
        let program = parse_str(
            "def sum_pair((a, b): (Int, Int)) -> Int:\n    return a + b\n\ndef main():\n    print(sum_pair((1, 2)))\n",
        )
        .unwrap();
        let f = &program.functions[0];
        assert_eq!(f.params.len(), 1);
        assert_eq!(f.params[0].name, "__param0");
        assert!(f.params[0].pattern.is_some());
        assert!(matches!(
            f.params[0].pattern,
            Some(DestructurePattern::Tuple { .. })
        ));
        assert!(matches!(
            &f.params[0].ty.kind,
            TypeAnnKind::Tuple { elems } if elems.len() == 2
        ));

        let diag = parse_str("def f((a): Int):\n    return\n").unwrap_err();
        assert!(diag.message.contains("at least two elements"));
    }

    #[test]
    fn rejects_reference_patterns_explicitly() {
        let diag = parse_str("def f(x: Int) -> Int:\n    match (x, True):\n        case (ref y, True):\n            return 1\n        case (_, False):\n            return 2\n\ndef main():\n    print(f(1))\n")
            .unwrap_err();
        assert!(
            diag.message
                .contains("reference patterns are not supported"),
            "{diag:?}"
        );
    }

    #[test]
    fn parses_traits_impls_and_type_parameter_bounds() {
        let program = parse_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct Point:\n    x: Int\n\nimpl Show for Point:\n    def show(self: ref Point) -> Int:\n        return self.x\n\ndef describe[T: Show](v: ref T) -> Int:\n    return v.show()\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(program.traits.len(), 1);
        let show = &program.traits[0];
        assert_eq!(show.name, "Show");
        assert_eq!(show.methods.len(), 1);
        assert_eq!(show.methods[0].name, "show");
        assert_eq!(show.methods[0].params[0].name, "self");
        assert_eq!(program.impls.len(), 1);
        let imp = &program.impls[0];
        assert_eq!(imp.trait_name, "Show");
        assert_eq!(imp.type_name, "Point");
        assert_eq!(imp.methods[0].name, "Point.show");
        assert_eq!(program.functions[0].type_params[0].bounds.len(), 1);
        assert_eq!(program.functions[0].type_params[0].bounds[0].name, "Show");

        let multi = parse_str(
            "def pair[T: Show + Eq](a: T, b: T) -> Int:\n    return 0\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(multi.functions[0].type_params[0].bounds.len(), 2);

        let diag = parse_str("trait Bad:\n    def f(self: ref Self) -> Int:\n        return 1\n")
            .unwrap_err();
        assert!(
            diag.message.contains("trait methods are signatures only"),
            "{diag:?}"
        );
        let generic = parse_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n    def pick[U: Show](self: ref Self, fallback: U) -> U:\n\nstruct Box[T]:\n    value: T\n\nimpl[T: Show] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        return 1\n    def Box.pick[T, U: Show](self: ref Box[T], fallback: U) -> U:\n        return fallback\n\ndef main():\n    return\n",
        )
        .unwrap();
        assert_eq!(generic.traits[0].methods[1].type_params[0].name, "U");
        assert_eq!(generic.impls[0].type_params.len(), 1);
        assert_eq!(generic.impls[0].target_args, vec!["T".to_string()]);
        assert_eq!(generic.impls[0].methods[0].type_params.len(), 1);
        assert_eq!(
            generic.impls[0].methods[0].type_params[0].bounds[0].name,
            "Show"
        );
        assert_eq!(generic.impls[0].methods[1].type_params.len(), 2);
        let diag = parse_str(
            "impl Missing for Box[T]:\n    def Box.f(self: ref Box[T]) -> Int:\n        return 1\n",
        )
        .unwrap_err();
        assert!(
            diag.message
                .contains("generic impl target requires impl type parameters"),
            "{diag:?}"
        );
        let diag = parse_str(
            "impl[T] Show for Box[U]:\n    def Box.f(self: ref Box[T]) -> Int:\n        return 1\n",
        )
        .unwrap_err();
        assert!(
            diag.message
                .contains("generic impl target must be `Box[T]`"),
            "{diag:?}"
        );
        let diag = parse_str(
            "struct Box[T]:\n    value: T\n\nimpl[T] Show for Box[T]:\n    def Box.f[U](self: ref Box[U]) -> Int:\n        return 1\n",
        )
        .unwrap_err();
        assert!(
            diag.message
                .contains("must declare impl type parameters `[T]` first"),
            "{diag:?}"
        );
        let diag = parse_str("impl Show for Point:\n    return 1\n").unwrap_err();
        assert!(
            diag.message.contains("expected a `def` impl method"),
            "{diag:?}"
        );
    }

    #[test]
    fn parses_attributes_on_declarations_fields_and_variants() {
        let program = parse_str(
            "@derive(Eq, Show)\n@doc(\"point\")\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Int\n\n@flags\nenum Color:\n    @deprecated(\"old\")\n    Red\n    Blue\n\n@pure\nconst LIMIT: Int = 3\n\n@entry\ndef main():\n    return\n\n@smoke\ntest \"main\":\n    assert True\n",
        )
        .unwrap();
        let point = &program.structs[0];
        assert!(point.visible);
        assert_eq!(point.attributes.len(), 2);
        assert_eq!(point.attributes[0].name, "derive");
        let derive_args: Vec<&str> = point.attributes[0]
            .args
            .iter()
            .map(|arg| arg.text.as_str())
            .collect();
        assert_eq!(derive_args, vec!["Eq", "Show"]);
        assert_eq!(point.attributes[1].name, "doc");
        assert_eq!(point.attributes[1].args[0].text, "\"point\"");
        assert_eq!(point.fields[0].attributes[0].name, "range");
        let range_args: Vec<&str> = point.fields[0].attributes[0]
            .args
            .iter()
            .map(|arg| arg.text.as_str())
            .collect();
        assert_eq!(range_args, vec!["0", "10"]);
        assert!(point.fields[1].attributes.is_empty());
        assert_eq!(program.enums[0].attributes[0].name, "flags");
        assert_eq!(
            program.enums[0].variants[0].attributes[0].name,
            "deprecated"
        );
        assert_eq!(program.constants[0].attributes[0].name, "pure");
        assert_eq!(program.functions[0].attributes[0].name, "entry");
        assert_eq!(program.tests[0].attributes[0].name, "smoke");

        let probe = parse_str("@flag(True, False, id7)\ndef main():\n    return\n").unwrap();
        let args: Vec<&str> = probe.functions[0].attributes[0]
            .args
            .iter()
            .map(|arg| arg.text.as_str())
            .collect();
        assert_eq!(args, vec!["True", "False", "id7"]);
    }

    #[test]
    fn parses_attributes_on_trait_and_impl_methods() {
        let program = parse_str(
            "@marker\ntrait Named:\n    @doc(\"signature\")\n    @pure\n    def name(self: ref Self) -> Int:\n\nstruct Point:\n    x: Int\n\nimpl Named for Point:\n    @entry\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n",
        )
        .unwrap();
        let method = &program.traits[0].methods[0];
        assert_eq!(method.attributes.len(), 2);
        assert_eq!(method.attributes[0].name, "doc");
        assert_eq!(method.attributes[0].args[0].text, "\"signature\"");
        assert_eq!(method.attributes[1].name, "pure");
        let implementation = &program.impls[0].methods[0];
        assert_eq!(implementation.name, "Point.name");
        assert_eq!(implementation.attributes.len(), 1);
        assert_eq!(implementation.attributes[0].name, "entry");
    }

    #[test]
    fn rejects_invalid_attribute_syntax() {
        let cases = [
            (
                "@tag(1,)\ndef main():\n    return\n",
                "another attribute argument",
            ),
            (
                "@tag(a b)\ndef main():\n    return\n",
                "`)` after attribute arguments",
            ),
            ("@1\ndef main():\n    return\n", "attribute name after `@`"),
            ("@tag def main():\n    return\n", "newline after attribute"),
            (
                "@tag\nmodule app\n\ndef main():\n    return\n",
                "cannot be attached to `module`",
            ),
            (
                "@tag\nimport prelude\n\ndef main():\n    return\n",
                "cannot be attached to `import`",
            ),
            (
                "@tag\nextern \"C\":\n    def f() -> Int\n",
                "cannot be attached to `extern`",
            ),
            (
                "@tag\ntrait Named:\n    @bad\n    x: Int\n\ndef main():\n    return\n",
                "cannot be attached to a trait method signature",
            ),
            (
                "@tag\nstruct Point:\n    x: Int\n\nimpl Tagged for Point:\n    @bad\n    x = 1\n\ndef main():\n    return\n",
                "cannot be attached to an impl method",
            ),
        ];
        for (source, needle) in cases {
            let error = parse_str(source).unwrap_err();
            assert_eq!(error.code, Code::Syntax, "{source:?}");
            assert!(
                error.message.contains(needle),
                "expected {needle:?} in {:?}",
                error.message
            );
        }
    }
}

/// Structural expression equality ignoring spans, used by the swap parser.
fn expr_same(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Int(x, _), Expr::Int(y, _)) => x == y,
        (Expr::Bool(x, _), Expr::Bool(y, _)) => x == y,
        (Expr::Str(x, _), Expr::Str(y, _)) => x == y,
        (Expr::Ident(x, _), Expr::Ident(y, _)) => x == y,
        (
            Expr::Unary {
                op: ox, expr: ex, ..
            },
            Expr::Unary {
                op: oy, expr: ey, ..
            },
        ) => ox == oy && expr_same(ex, ey),
        (
            Expr::Binary {
                op: ox,
                lhs: lx,
                rhs: rx,
                ..
            },
            Expr::Binary {
                op: oy,
                lhs: ly,
                rhs: ry,
                ..
            },
        ) => ox == oy && expr_same(lx, ly) && expr_same(rx, ry),
        (
            Expr::Field {
                base: bx,
                field: fx,
                ..
            },
            Expr::Field {
                base: by,
                field: fy,
                ..
            },
        ) => fx == fy && expr_same(bx, by),
        (
            Expr::Index {
                base: bx,
                index: ix,
                ..
            },
            Expr::Index {
                base: by,
                index: iy,
                ..
            },
        ) => expr_same(bx, by) && expr_same(ix, iy),
        _ => false,
    }
}

fn quote_attribute_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}
