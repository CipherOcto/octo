//! Diagnostics: stable codes, source spans, messages, and optional fix hints.

/// A 1-based source location. Columns count Unicode scalar values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    /// Index into the program's source table (0 for single-file compilation).
    pub source: u32,
    pub line: u32,
    pub col: u32,
}

impl Span {
    pub const fn new(line: u32, col: u32) -> Self {
        Self {
            source: 0,
            line,
            col,
        }
    }

    pub const fn with_source(source: u32, line: u32, col: u32) -> Self {
        Self { source, line, col }
    }
}

/// Stable diagnostic codes. Record new codes here; do not renumber existing
/// ones.
///
/// - `E0001`: syntax error (lexer or parser)
/// - `E0002`: indentation error (tabs/spaces mixing, inconsistent dedent)
/// - `E0003`: name resolution error (missing `main`, duplicate or unknown name)
/// - `E0004`: type error (argument count or argument type)
/// - `E0005`: control-flow placement error (`break`/`continue` outside a loop)
/// - `E0006`: ownership/borrow error (use after move, borrow conflict)
/// - `E0007`: match pattern error (duplicate or non-exhaustive arms)
/// - `E0008`: import error (missing file, cycle, or unsupported import)
/// - `E0009`: extern/FFI declaration error (unsupported ABI or ABI type)
/// - `E0010`: compile-time constant error (invalid type/expression, cycle,
///   overflow, or division/modulo by zero)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Syntax,
    Indentation,
    Name,
    Type,
    Control,
    Ownership,
    Match,
    Import,
    Extern,
    Const,
}

impl Code {
    pub const fn as_str(self) -> &'static str {
        match self {
            Code::Syntax => "E0001",
            Code::Indentation => "E0002",
            Code::Name => "E0003",
            Code::Type => "E0004",
            Code::Control => "E0005",
            Code::Ownership => "E0006",
            Code::Match => "E0007",
            Code::Import => "E0008",
            Code::Extern => "E0009",
            Code::Const => "E0010",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: Code,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn new(code: Code, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            span,
            message: message.into(),
            hint: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Render in the documented stderr format:
    ///
    /// ```text
    /// error[E0001]: <message>
    ///   --> <path>:<line>:<col>
    ///   help: <hint>
    /// ```
    ///
    /// The `help:` line is omitted when there is no hint.
    pub fn render(&self, path: &str) -> String {
        self.render_with_sources(&[path.to_string()])
    }

    /// Render choosing the source path from the span's source id when the
    /// program was compiled from multiple files.
    pub fn render_with_sources(&self, sources: &[String]) -> String {
        let path = sources
            .get(self.span.source as usize)
            .map(String::as_str)
            .or_else(|| sources.first().map(String::as_str))
            .unwrap_or("<unknown>");
        let mut out = String::new();
        out.push_str(&format!(
            "error[{}]: {}\n  --> {}:{}:{}\n",
            self.code.as_str(),
            self.message,
            path,
            self.span.line,
            self.span.col
        ));
        if let Some(hint) = &self.hint {
            out.push_str(&format!("  help: {hint}\n"));
        }
        out
    }
}
