//! Line-oriented lexer with Python-style INDENT/DEDENT layout.
//!
//! Layout rules:
//! - Blank lines and comment-only lines do not affect indentation.
//! - Indentation is compared by display width (tab stops every 8 columns).
//! - Tabs and spaces mixed on one line, or mixed between a block and its
//!   enclosing block, are rejected with `E0002`.
//! - The lexer emits `Newline` at the end of every non-blank code line and
//!   synthesizes `Dedent` tokens (and a final `Eof`) at end of file.

use crate::diag::{Code, Diagnostic, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    // Keywords
    Def,
    Module,
    Pub,
    Struct,
    Enum,
    Trait,
    Impl,
    Const,
    Let,
    Return,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Match,
    Case,
    Requires,
    Ensures,
    Invariant,
    Test,
    Assert,
    Import,
    Extern,
    Export,
    Break,
    Continue,
    And,
    Or,
    Not,
    True,
    False,
    // Names and literals
    Ident(String),
    Int(i64),
    Str(String),
    // Punctuation and operators
    LParen,
    RParen,
    LBracket,
    RBracket,
    Colon,
    Comma,
    Dot,
    Assign,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Arrow,
    DotDot,
    Pipe,
    At,
    // Layout
    Newline,
    Indent,
    Dedent,
    Eof,
}

impl TokenKind {
    /// Human-readable description used in "unexpected token" diagnostics.
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Def => "`def`".to_string(),
            TokenKind::Module => "`module`".to_string(),
            TokenKind::Pub => "`pub`".to_string(),
            TokenKind::Struct => "`struct`".to_string(),
            TokenKind::Enum => "`enum`".to_string(),
            TokenKind::Trait => "`trait`".to_string(),
            TokenKind::Impl => "`impl`".to_string(),
            TokenKind::Const => "`const`".to_string(),
            TokenKind::Let => "`let`".to_string(),
            TokenKind::Return => "`return`".to_string(),
            TokenKind::If => "`if`".to_string(),
            TokenKind::Elif => "`elif`".to_string(),
            TokenKind::Else => "`else`".to_string(),
            TokenKind::While => "`while`".to_string(),
            TokenKind::For => "`for`".to_string(),
            TokenKind::In => "`in`".to_string(),
            TokenKind::Match => "`match`".to_string(),
            TokenKind::Case => "`case`".to_string(),
            TokenKind::Requires => "`requires`".to_string(),
            TokenKind::Ensures => "`ensures`".to_string(),
            TokenKind::Invariant => "`invariant`".to_string(),
            TokenKind::Test => "`test`".to_string(),
            TokenKind::Assert => "`assert`".to_string(),
            TokenKind::Import => "`import`".to_string(),
            TokenKind::Extern => "`extern`".to_string(),
            TokenKind::Export => "`export`".to_string(),
            TokenKind::Break => "`break`".to_string(),
            TokenKind::Continue => "`continue`".to_string(),
            TokenKind::And => "`and`".to_string(),
            TokenKind::Or => "`or`".to_string(),
            TokenKind::Not => "`not`".to_string(),
            TokenKind::True => "`True`".to_string(),
            TokenKind::False => "`False`".to_string(),
            TokenKind::Ident(name) => format!("`{name}`"),
            TokenKind::Int(value) => format!("`{value}`"),
            TokenKind::Str(_) => "string literal".to_string(),
            TokenKind::LParen => "`(`".to_string(),
            TokenKind::RParen => "`)`".to_string(),
            TokenKind::LBracket => "`[`".to_string(),
            TokenKind::RBracket => "`]`".to_string(),
            TokenKind::Colon => "`:`".to_string(),
            TokenKind::Comma => "`,`".to_string(),
            TokenKind::Dot => "`.`".to_string(),
            TokenKind::Assign => "`=`".to_string(),
            TokenKind::PlusEq => "`+=`".to_string(),
            TokenKind::MinusEq => "`-=`".to_string(),
            TokenKind::StarEq => "`*=`".to_string(),
            TokenKind::SlashEq => "`/=`".to_string(),
            TokenKind::PercentEq => "`%=`".to_string(),
            TokenKind::Eq => "`==`".to_string(),
            TokenKind::Ne => "`!=`".to_string(),
            TokenKind::Lt => "`<`".to_string(),
            TokenKind::Le => "`<=`".to_string(),
            TokenKind::Gt => "`>`".to_string(),
            TokenKind::Ge => "`>=`".to_string(),
            TokenKind::Plus => "`+`".to_string(),
            TokenKind::Minus => "`-`".to_string(),
            TokenKind::Star => "`*`".to_string(),
            TokenKind::Slash => "`/`".to_string(),
            TokenKind::Percent => "`%`".to_string(),
            TokenKind::Arrow => "`->`".to_string(),
            TokenKind::DotDot => "`..`".to_string(),
            TokenKind::Pipe => "`|`".to_string(),
            TokenKind::At => "`@`".to_string(),
            TokenKind::Newline => "newline".to_string(),
            TokenKind::Indent => "indent".to_string(),
            TokenKind::Dedent => "dedent".to_string(),
            TokenKind::Eof => "end of file".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug)]
struct IndentLevel {
    width: usize,
    /// `Some(' ')` or `Some('\t')` for levels entered by a line; `None` for
    /// the file-level zero indentation.
    style: Option<char>,
}

pub fn lex(source: &str) -> Result<Vec<Token>, Diagnostic> {
    lex_with_source(source, 0)
}

/// Lex `source`, tagging every span with `source_id`.
pub fn lex_with_source(source: &str, source_id: u32) -> Result<Vec<Token>, Diagnostic> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut levels: Vec<IndentLevel> = vec![IndentLevel {
        width: 0,
        style: None,
    }];

    // `split('\n')` yields a final empty element for sources ending in a
    // newline; that element is blank and skipped.
    let lines: Vec<&str> = source.split('\n').collect();
    for (index, raw_line) in lines.iter().enumerate() {
        let line_no = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);

        // Leading whitespace is ASCII, so char count == byte length here.
        let prefix_len = line
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        let rest = &line[prefix_len..];
        if rest.is_empty() || rest.starts_with('#') {
            continue;
        }

        let prefix = &line[..prefix_len];
        let has_space = prefix.contains(' ');
        let has_tab = prefix.contains('\t');
        if has_space && has_tab {
            return Err(Diagnostic::new(
                Code::Indentation,
                Span::with_source(source_id, line_no, 1),
                "mixed tabs and spaces in indentation",
            )
            .with_hint("use spaces consistently for indentation"));
        }
        let style = if has_tab { '\t' } else { ' ' };
        let mut width = 0usize;
        for ch in prefix.chars() {
            if ch == '\t' {
                width += 8 - (width % 8);
            } else {
                width += 1;
            }
        }

        let top = *levels.last().expect("indent stack always has level 0");
        if width > top.width {
            if let Some(parent_style) = top.style
                && parent_style != style
            {
                return Err(mixed_style_error(line_no, source_id));
            }
            levels.push(IndentLevel {
                width,
                style: Some(style),
            });
            tokens.push(Token {
                kind: TokenKind::Indent,
                span: Span::with_source(source_id, line_no, 1),
            });
        } else if width < top.width {
            while width < levels.last().expect("indent stack nonempty").width {
                levels.pop();
                tokens.push(Token {
                    kind: TokenKind::Dedent,
                    span: Span::with_source(source_id, line_no, 1),
                });
            }
            let level = *levels.last().expect("indent stack always has level 0");
            if level.width != width {
                return Err(Diagnostic::new(
                    Code::Indentation,
                    Span::with_source(source_id, line_no, 1),
                    "unindent does not match any outer indentation level",
                )
                .with_hint("align this line with an enclosing block"));
            }
            if let Some(level_style) = level.style
                && level_style != style
            {
                return Err(mixed_style_error(line_no, source_id));
            }
        } else if let Some(level_style) = top.style
            && level_style != style
        {
            return Err(mixed_style_error(line_no, source_id));
        }

        let content: Vec<char> = rest.chars().collect();
        lex_content(
            &content,
            line_no,
            prefix.chars().count(),
            source_id,
            &mut tokens,
        )?;

        tokens.push(Token {
            kind: TokenKind::Newline,
            span: Span::with_source(
                source_id,
                line_no,
                u32::try_from(prefix.chars().count() + content.len() + 1).unwrap_or(u32::MAX),
            ),
        });
    }

    let eof_line = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    let eof_span = Span::with_source(source_id, eof_line, 1);
    while levels.len() > 1 {
        levels.pop();
        tokens.push(Token {
            kind: TokenKind::Dedent,
            span: eof_span,
        });
    }
    tokens.push(Token {
        kind: TokenKind::Eof,
        span: eof_span,
    });
    Ok(tokens)
}

fn mixed_style_error(line: u32, source_id: u32) -> Diagnostic {
    Diagnostic::new(
        Code::Indentation,
        Span::with_source(source_id, line, 1),
        "inconsistent indentation: tabs and spaces mixed in one block",
    )
    .with_hint("use spaces consistently for indentation")
}

fn col_at(col_offset: usize, index: usize) -> u32 {
    u32::try_from(col_offset + index + 1).unwrap_or(u32::MAX)
}

fn span_at(line_no: u32, col_offset: usize, index: usize, source_id: u32) -> Span {
    Span::with_source(source_id, line_no, col_at(col_offset, index))
}

fn lex_content(
    content: &[char],
    line_no: u32,
    col_offset: usize,
    source_id: u32,
    tokens: &mut Vec<Token>,
) -> Result<(), Diagnostic> {
    let mut i = 0usize;
    let at = |idx: usize| content.get(idx).copied();

    while i < content.len() {
        let ch = content[i];
        match ch {
            ' ' | '\t' => i += 1,
            '#' => break,
            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            '[' => {
                tokens.push(Token {
                    kind: TokenKind::LBracket,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            ']' => {
                tokens.push(Token {
                    kind: TokenKind::RBracket,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            ':' => {
                tokens.push(Token {
                    kind: TokenKind::Colon,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            ',' => {
                tokens.push(Token {
                    kind: TokenKind::Comma,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            '|' => {
                tokens.push(Token {
                    kind: TokenKind::Pipe,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            '@' => {
                tokens.push(Token {
                    kind: TokenKind::At,
                    span: span_at(line_no, col_offset, i, source_id),
                });
                i += 1;
            }
            '=' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::Eq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Assign,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '!' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::Ne,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        span_at(line_no, col_offset, i, source_id),
                        "invalid character `!`",
                    )
                    .with_hint("use `!=` for inequality or `not` for boolean negation"));
                }
            }
            '<' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::Le,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Lt,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '>' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::Ge,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Gt,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '+' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::PlusEq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Plus,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '-' => {
                if at(i + 1) == Some('>') {
                    tokens.push(Token {
                        kind: TokenKind::Arrow,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::MinusEq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Minus,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '*' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::StarEq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Star,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '/' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::SlashEq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Slash,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '%' => {
                if at(i + 1) == Some('=') {
                    tokens.push(Token {
                        kind: TokenKind::PercentEq,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Percent,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '.' => {
                if at(i + 1) == Some('.') {
                    tokens.push(Token {
                        kind: TokenKind::DotDot,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Dot,
                        span: span_at(line_no, col_offset, i, source_id),
                    });
                    i += 1;
                }
            }
            '"' => {
                let start_span = span_at(line_no, col_offset, i, source_id);
                let mut value = String::new();
                i += 1;
                let mut closed = false;
                while i < content.len() {
                    let c = content[i];
                    if c == '"' {
                        closed = true;
                        i += 1;
                        break;
                    }
                    if c == '\\' {
                        let esc_span = span_at(line_no, col_offset, i, source_id);
                        let Some(&next) = content.get(i + 1) else {
                            break;
                        };
                        match next {
                            'n' => value.push('\n'),
                            't' => value.push('\t'),
                            'r' => value.push('\r'),
                            '0' => value.push('\0'),
                            '\\' => value.push('\\'),
                            '"' => value.push('"'),
                            other => {
                                return Err(Diagnostic::new(
                                    Code::Syntax,
                                    esc_span,
                                    format!("unknown escape sequence `\\{other}`"),
                                )
                                .with_hint("supported escapes: \\n \\t \\r \\0 \\\\ \\\""));
                            }
                        }
                        i += 2;
                    } else {
                        value.push(c);
                        i += 1;
                    }
                }
                if !closed {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        start_span,
                        "unterminated string literal",
                    )
                    .with_hint("add a closing `\"`"));
                }
                tokens.push(Token {
                    kind: TokenKind::Str(value),
                    span: start_span,
                });
            }
            c if c.is_ascii_digit() => {
                let start_span = span_at(line_no, col_offset, i, source_id);
                let mut text = String::new();
                while i < content.len() && content[i].is_ascii_digit() {
                    text.push(content[i]);
                    i += 1;
                }
                let value = text.parse::<i64>().map_err(|_| {
                    Diagnostic::new(
                        Code::Syntax,
                        start_span,
                        format!("integer literal `{text}` is out of range for Int"),
                    )
                    .with_hint("Int is 64-bit signed")
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(value),
                    span: start_span,
                });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start_span = span_at(line_no, col_offset, i, source_id);
                let mut text = String::new();
                while i < content.len() && (content[i].is_ascii_alphanumeric() || content[i] == '_')
                {
                    text.push(content[i]);
                    i += 1;
                }
                let kind = match text.as_str() {
                    "def" => TokenKind::Def,
                    "module" => TokenKind::Module,
                    "pub" => TokenKind::Pub,
                    "struct" => TokenKind::Struct,
                    "enum" => TokenKind::Enum,
                    "trait" => TokenKind::Trait,
                    "impl" => TokenKind::Impl,
                    "const" => TokenKind::Const,
                    "let" => TokenKind::Let,
                    "return" => TokenKind::Return,
                    "if" => TokenKind::If,
                    "elif" => TokenKind::Elif,
                    "else" => TokenKind::Else,
                    "while" => TokenKind::While,
                    "for" => TokenKind::For,
                    "in" => TokenKind::In,
                    "match" => TokenKind::Match,
                    "case" => TokenKind::Case,
                    "requires" => TokenKind::Requires,
                    "ensures" => TokenKind::Ensures,
                    "invariant" => TokenKind::Invariant,
                    "test" => TokenKind::Test,
                    "assert" => TokenKind::Assert,
                    "import" => TokenKind::Import,
                    "extern" => TokenKind::Extern,
                    "export" => TokenKind::Export,
                    "break" => TokenKind::Break,
                    "continue" => TokenKind::Continue,
                    "and" => TokenKind::And,
                    "or" => TokenKind::Or,
                    "not" => TokenKind::Not,
                    "True" => TokenKind::True,
                    "False" => TokenKind::False,
                    _ => TokenKind::Ident(text),
                };
                tokens.push(Token {
                    kind,
                    span: start_span,
                });
            }
            other => {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    span_at(line_no, col_offset, i, source_id),
                    format!("invalid character `{other}`"),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        lex(source)
            .expect("source should lex")
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    #[test]
    fn emits_indent_dedent_for_a_block() {
        let tokens = kinds("def main():\n    print(\"hello\")\n");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Def,
                TokenKind::Ident("main".into()),
                TokenKind::LParen,
                TokenKind::RParen,
                TokenKind::Colon,
                TokenKind::Newline,
                TokenKind::Indent,
                TokenKind::Ident("print".into()),
                TokenKind::LParen,
                TokenKind::Str("hello".into()),
                TokenKind::RParen,
                TokenKind::Newline,
                TokenKind::Dedent,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_m1_operators_and_keywords() {
        let tokens =
            kinds("x = a + b - c * d / e % f == g != h <= i >= j < k > l and m or not n\n");
        assert_eq!(tokens[0], TokenKind::Ident("x".into()));
        assert_eq!(tokens[1], TokenKind::Assign);
        assert!(tokens.contains(&TokenKind::Plus));
        assert!(tokens.contains(&TokenKind::Minus));
        assert!(tokens.contains(&TokenKind::Star));
        assert!(tokens.contains(&TokenKind::Slash));
        assert!(tokens.contains(&TokenKind::Percent));
        assert!(tokens.contains(&TokenKind::Eq));
        assert!(tokens.contains(&TokenKind::Ne));
        assert!(tokens.contains(&TokenKind::Le));
        assert!(tokens.contains(&TokenKind::Ge));
        assert!(tokens.contains(&TokenKind::Lt));
        assert!(tokens.contains(&TokenKind::Gt));
        assert!(tokens.contains(&TokenKind::And));
        assert!(tokens.contains(&TokenKind::Or));
        assert!(tokens.contains(&TokenKind::Not));
        assert!(!tokens.contains(&TokenKind::DotDot));
    }

    #[test]
    fn lexes_compound_assignment_operators() {
        let tokens = kinds("x += 1\ny -= 2\nz *= 3\nw /= 4\nv %= 5\n");
        assert!(tokens.contains(&TokenKind::PlusEq));
        assert!(tokens.contains(&TokenKind::MinusEq));
        assert!(tokens.contains(&TokenKind::StarEq));
        assert!(tokens.contains(&TokenKind::SlashEq));
        assert!(tokens.contains(&TokenKind::PercentEq));
        // `->` still wins over `-` and `+=` stays distinct from `+`.
        assert!(kinds("def f() -> Int:\n    return 1\n").contains(&TokenKind::Arrow));
        assert!(!kinds("x += 1\n").contains(&TokenKind::Plus));
    }

    #[test]
    fn lexes_arrow_and_range_and_booleans() {
        let tokens = kinds("def f() -> Int:\n    for i in 0..10:\n        return True\n");
        assert!(tokens.contains(&TokenKind::Arrow));
        assert!(tokens.contains(&TokenKind::For));
        assert!(tokens.contains(&TokenKind::In));
        assert!(tokens.contains(&TokenKind::DotDot));
        assert!(tokens.contains(&TokenKind::True));
    }

    #[test]
    fn lexes_pipe_for_or_patterns() {
        let tokens = kinds("x = 1 | 2\n");
        assert!(tokens.contains(&TokenKind::Pipe));
        assert_eq!(TokenKind::Pipe.describe(), "`|`");
    }

    #[test]
    fn rejects_mixed_tabs_and_spaces_on_one_line() {
        let err = lex("def main():\n \tprint(\"hi\")\n").unwrap_err();
        assert_eq!(err.code, Code::Indentation);
        assert_eq!(err.span, Span::new(2, 1));
    }

    #[test]
    fn rejects_mixed_indentation_styles_in_one_block() {
        let err = lex("def main():\n\tprint(\"a\")\n        print(\"b\")\n").unwrap_err();
        assert_eq!(err.code, Code::Indentation);
        assert_eq!(err.span, Span::new(3, 1));
    }

    #[test]
    fn rejects_inconsistent_dedent() {
        let err =
            lex("def main():\n    def f():\n        print(\"a\")\n  print(\"b\")\n").unwrap_err();
        assert_eq!(err.code, Code::Indentation);
        assert_eq!(err.span, Span::new(4, 1));
    }

    #[test]
    fn decodes_string_escapes() {
        let tokens = lex("print(\"a\\n\\t\\\"b\\\\\")").unwrap();
        assert!(
            tokens
                .iter()
                .any(|t| t.kind == TokenKind::Str("a\n\t\"b\\".into()))
        );
    }

    #[test]
    fn rejects_unterminated_string_and_bad_escape() {
        let err = lex("print(\"abc)\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        let err = lex("print(\"\\q\")").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn rejects_integer_overflow() {
        let err = lex("print(999999999999999999999999)").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn lexes_m3_keywords_and_source_ids() {
        let source = "extern \"C\":\n    def rs_add(a: Int, b: Int) -> Int\nexport \"C\" def rs_echo(x: Int) -> Int:\n    return x\nimport \"lib.octo\"\nimport prelude\ndef f() -> Int:\n    requires True\n    ensures result == 1\n    while True:\n        invariant True\n        assert True\n    return 1\ntest \"t\":\n    assert True\n";
        let tokens = lex_with_source(source, 7).unwrap();
        for kind in [
            TokenKind::Extern,
            TokenKind::Export,
            TokenKind::Import,
            TokenKind::Requires,
            TokenKind::Ensures,
            TokenKind::Invariant,
            TokenKind::Assert,
            TokenKind::Test,
        ] {
            assert!(
                tokens.iter().any(|token| token.kind == kind),
                "missing {kind:?}"
            );
        }
        assert!(tokens.iter().all(|token| token.span.source == 7));
    }

    #[test]
    fn lexes_const_keyword() {
        let tokens = lex("pub const MAX: Int = 1\n").unwrap();
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Const));
    }

    #[test]
    fn arbitrary_input_does_not_panic() {
        let samples = [
            "",
            "\0",
            "\"",
            "\\",
            "def main(:\n\t\t\n",
            "def main():\r\n    print(\"hi\")\r\n",
            "é",
            "    ",
            "~~~~",
            "x = 1 .. 2",
            "a != b -> c",
        ];
        for sample in samples {
            let _ = lex(sample);
        }
    }
}
