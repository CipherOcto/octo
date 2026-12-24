//! Line-oriented lexer with Python-style INDENT/DEDENT layout.
//!
//! Layout rules (M0):
//! - Blank lines and comment-only lines do not affect indentation.
//! - Indentation is compared by display width (tab stops every 8 columns).
//! - Tabs and spaces mixed on one line, or mixed between a block and its
//!   enclosing block, are rejected with `E0002`.
//! - The lexer emits `Newline` at the end of every non-blank code line and
//!   synthesizes `Dedent` tokens (and a final `Eof`) at end of file.

use crate::diag::{Code, Diagnostic, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Def,
    Return,
    Ident(String),
    Int(i64),
    Str(String),
    LParen,
    RParen,
    Colon,
    Comma,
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
            TokenKind::Return => "`return`".to_string(),
            TokenKind::Ident(name) => format!("`{name}`"),
            TokenKind::Int(value) => format!("`{value}`"),
            TokenKind::Str(_) => "string literal".to_string(),
            TokenKind::LParen => "`(`".to_string(),
            TokenKind::RParen => "`)`".to_string(),
            TokenKind::Colon => "`:`".to_string(),
            TokenKind::Comma => "`,`".to_string(),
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
                Span::new(line_no, 1),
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
                return Err(mixed_style_error(line_no));
            }
            levels.push(IndentLevel {
                width,
                style: Some(style),
            });
            tokens.push(Token {
                kind: TokenKind::Indent,
                span: Span::new(line_no, 1),
            });
        } else if width < top.width {
            while width < levels.last().expect("indent stack nonempty").width {
                levels.pop();
                tokens.push(Token {
                    kind: TokenKind::Dedent,
                    span: Span::new(line_no, 1),
                });
            }
            let level = *levels.last().expect("indent stack always has level 0");
            if level.width != width {
                return Err(Diagnostic::new(
                    Code::Indentation,
                    Span::new(line_no, 1),
                    "unindent does not match any outer indentation level",
                )
                .with_hint("align this line with an enclosing block"));
            }
            if let Some(level_style) = level.style
                && level_style != style
            {
                return Err(mixed_style_error(line_no));
            }
        } else if let Some(level_style) = top.style
            && level_style != style
        {
            return Err(mixed_style_error(line_no));
        }

        let content: Vec<char> = rest.chars().collect();
        lex_content(&content, line_no, prefix.chars().count(), &mut tokens)?;

        tokens.push(Token {
            kind: TokenKind::Newline,
            span: Span::new(
                line_no,
                u32::try_from(prefix.chars().count() + content.len() + 1).unwrap_or(u32::MAX),
            ),
        });
    }

    let eof_line = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    let eof_span = Span::new(eof_line, 1);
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

fn mixed_style_error(line: u32) -> Diagnostic {
    Diagnostic::new(
        Code::Indentation,
        Span::new(line, 1),
        "inconsistent indentation: tabs and spaces mixed in one block",
    )
    .with_hint("use spaces consistently for indentation")
}

fn col_at(col_offset: usize, index: usize) -> u32 {
    u32::try_from(col_offset + index + 1).unwrap_or(u32::MAX)
}

fn lex_content(
    content: &[char],
    line_no: u32,
    col_offset: usize,
    tokens: &mut Vec<Token>,
) -> Result<(), Diagnostic> {
    let mut i = 0usize;
    while i < content.len() {
        let ch = content[i];
        match ch {
            ' ' | '\t' => i += 1,
            '#' => break,
            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    span: Span::new(line_no, col_at(col_offset, i)),
                });
                i += 1;
            }
            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    span: Span::new(line_no, col_at(col_offset, i)),
                });
                i += 1;
            }
            ':' => {
                tokens.push(Token {
                    kind: TokenKind::Colon,
                    span: Span::new(line_no, col_at(col_offset, i)),
                });
                i += 1;
            }
            ',' => {
                tokens.push(Token {
                    kind: TokenKind::Comma,
                    span: Span::new(line_no, col_at(col_offset, i)),
                });
                i += 1;
            }
            '"' => {
                let start_col = col_at(col_offset, i);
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
                        let esc_col = col_at(col_offset, i);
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
                                    Span::new(line_no, esc_col),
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
                        Span::new(line_no, start_col),
                        "unterminated string literal",
                    )
                    .with_hint("add a closing `\"`"));
                }
                tokens.push(Token {
                    kind: TokenKind::Str(value),
                    span: Span::new(line_no, start_col),
                });
            }
            c if c.is_ascii_digit() => {
                let start_col = col_at(col_offset, i);
                let mut text = String::new();
                while i < content.len() && content[i].is_ascii_digit() {
                    text.push(content[i]);
                    i += 1;
                }
                let value = text.parse::<i64>().map_err(|_| {
                    Diagnostic::new(
                        Code::Syntax,
                        Span::new(line_no, start_col),
                        format!("integer literal `{text}` is out of range for Int"),
                    )
                    .with_hint("Int is 64-bit signed")
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(value),
                    span: Span::new(line_no, start_col),
                });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start_col = col_at(col_offset, i);
                let mut text = String::new();
                while i < content.len() && (content[i].is_ascii_alphanumeric() || content[i] == '_')
                {
                    text.push(content[i]);
                    i += 1;
                }
                let kind = match text.as_str() {
                    "def" => TokenKind::Def,
                    "return" => TokenKind::Return,
                    _ => TokenKind::Ident(text),
                };
                tokens.push(Token {
                    kind,
                    span: Span::new(line_no, start_col),
                });
            }
            other => {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    Span::new(line_no, col_at(col_offset, i)),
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
    fn blank_and_comment_lines_do_not_affect_layout() {
        let tokens = kinds("# header\n\ndef main():\n    # note\n\n    print(\"hi\")\n");
        assert!(tokens.contains(&TokenKind::Indent));
        assert_eq!(tokens.last(), Some(&TokenKind::Eof));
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
        ];
        for sample in samples {
            let _ = lex(sample);
        }
    }
}
