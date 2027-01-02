//! Canonical formatter for `.octo` sources (D034).
//!
//! The formatter is deliberately line-oriented: the parser accepts one
//! statement/declaration-header per physical line (no multi-line expressions),
//! so formatting can normalize indentation to 4 spaces per block level and
//! canonical token spacing while preserving every code line's token sequence.
//! Comments are preserved verbatim (trailing comments keep their text, moved to
//! a canonical two-space gap; standalone comments keep their original relative
//! block depth). Blank lines collapse to at most one, and leading/trailing
//! blank lines are removed. String literals are re-emitted with canonical
//! escapes (`\n`, `\t`, `\r`, `\0`, `\\`, `\"`).
//!
//! Input is validated with the real lexer and parser first; invalid sources
//! return the original `Diagnostic` and are never rewritten.

use std::collections::BTreeMap;

use crate::diag::Diagnostic;
use crate::lexer::{self, Token, TokenKind};
use crate::parser;

/// Format `source`, validating it with the lexer and parser first.
pub fn format_source(source: &str) -> Result<String, Diagnostic> {
    let tokens = lexer::lex(source)?;
    let _ = parser::parse(&tokens)?;
    Ok(format_with_tokens(source, &tokens))
}

/// Format using already-validated tokens (kept separate for tests).
fn format_with_tokens(source: &str, tokens: &[Token]) -> String {
    let source_lines: Vec<&str> = source.split('\n').collect();
    let mut code_lines: BTreeMap<u32, (usize, Vec<&Token>)> = BTreeMap::new();
    let mut depth = 0usize;
    let mut current_line: Option<u32> = None;
    for token in tokens {
        match &token.kind {
            TokenKind::Indent => depth += 1,
            TokenKind::Dedent => depth = depth.saturating_sub(1),
            TokenKind::Newline => current_line = None,
            TokenKind::Eof => {}
            _ => {
                let line = token.span.line;
                if current_line != Some(line) {
                    code_lines.insert(line, (depth, Vec::new()));
                    current_line = Some(line);
                }
                if let Some((_, line_tokens)) = code_lines.get_mut(&line) {
                    line_tokens.push(token);
                }
            }
        }
    }

    // Original indentation width -> canonical block depth, for comment-only
    // lines whose block level is inferred from the surrounding code lines.
    let mut width_to_depth: BTreeMap<usize, usize> = BTreeMap::new();
    for (line_no, (line_depth, _)) in &code_lines {
        if let Some(raw) = source_lines.get((*line_no - 1) as usize) {
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            width_to_depth
                .entry(indent_width(line))
                .or_insert(*line_depth);
        }
    }
    let comment_depth = |width: usize| -> usize {
        width_to_depth
            .range(..=width)
            .next_back()
            .map(|(_, depth)| *depth)
            .unwrap_or(0)
    };

    let mut out_lines: Vec<String> = Vec::new();
    let mut pending_blank = false;
    for (index, raw) in source_lines.iter().enumerate() {
        let line_no = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let (code_part, comment) = split_comment(line);
        if code_part.trim().is_empty() {
            if let Some(comment) = comment {
                if pending_blank && !out_lines.is_empty() {
                    out_lines.push(String::new());
                }
                pending_blank = false;
                let depth = comment_depth(indent_width(line));
                out_lines.push(format!("{}{}", "    ".repeat(depth), comment.trim_end()));
            } else if !out_lines.is_empty() {
                pending_blank = true;
            }
            continue;
        }
        let Some((line_depth, line_tokens)) = code_lines.get(&line_no) else {
            continue;
        };
        if pending_blank && !out_lines.is_empty() {
            out_lines.push(String::new());
        }
        pending_blank = false;
        let mut formatted = format!(
            "{}{}",
            "    ".repeat(*line_depth),
            format_tokens(line_tokens)
        );
        if let Some(comment) = comment {
            formatted.push_str("  ");
            formatted.push_str(comment.trim_end());
        }
        out_lines.push(formatted);
    }

    if out_lines.is_empty() {
        String::new()
    } else {
        let mut out = out_lines.join("\n");
        out.push('\n');
        out
    }
}

fn indent_width(line: &str) -> usize {
    let mut width = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => width += 1,
            '\t' => width += 8 - (width % 8),
            _ => break,
        }
    }
    width
}

/// Split a line into code and an optional `#` comment, ignoring `#` inside
/// string literals (with `\` escapes).
fn split_comment(line: &str) -> (&str, Option<&str>) {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '#' {
            return (&line[..index], Some(&line[index..]));
        }
    }
    (line, None)
}

fn quote_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn token_text(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Def => "def".to_string(),
        TokenKind::Module => "module".to_string(),
        TokenKind::Pub => "pub".to_string(),
        TokenKind::Struct => "struct".to_string(),
        TokenKind::Enum => "enum".to_string(),
        TokenKind::Trait => "trait".to_string(),
        TokenKind::Impl => "impl".to_string(),
        TokenKind::Const => "const".to_string(),
        TokenKind::Let => "let".to_string(),
        TokenKind::Return => "return".to_string(),
        TokenKind::If => "if".to_string(),
        TokenKind::Elif => "elif".to_string(),
        TokenKind::Else => "else".to_string(),
        TokenKind::While => "while".to_string(),
        TokenKind::For => "for".to_string(),
        TokenKind::In => "in".to_string(),
        TokenKind::Match => "match".to_string(),
        TokenKind::Case => "case".to_string(),
        TokenKind::Requires => "requires".to_string(),
        TokenKind::Ensures => "ensures".to_string(),
        TokenKind::Invariant => "invariant".to_string(),
        TokenKind::Test => "test".to_string(),
        TokenKind::Assert => "assert".to_string(),
        TokenKind::Import => "import".to_string(),
        TokenKind::Extern => "extern".to_string(),
        TokenKind::Export => "export".to_string(),
        TokenKind::Break => "break".to_string(),
        TokenKind::Continue => "continue".to_string(),
        TokenKind::And => "and".to_string(),
        TokenKind::Or => "or".to_string(),
        TokenKind::Not => "not".to_string(),
        TokenKind::True => "True".to_string(),
        TokenKind::False => "False".to_string(),
        TokenKind::Ident(name) => name.clone(),
        TokenKind::Int(value) => value.to_string(),
        TokenKind::Str(value) => quote_string(value),
        TokenKind::LParen => "(".to_string(),
        TokenKind::RParen => ")".to_string(),
        TokenKind::LBracket => "[".to_string(),
        TokenKind::RBracket => "]".to_string(),
        TokenKind::Colon => ":".to_string(),
        TokenKind::Comma => ",".to_string(),
        TokenKind::Dot => ".".to_string(),
        TokenKind::Assign => "=".to_string(),
        TokenKind::PlusEq => "+=".to_string(),
        TokenKind::MinusEq => "-=".to_string(),
        TokenKind::StarEq => "*=".to_string(),
        TokenKind::SlashEq => "/=".to_string(),
        TokenKind::PercentEq => "%=".to_string(),
        TokenKind::Eq => "==".to_string(),
        TokenKind::Ne => "!=".to_string(),
        TokenKind::Lt => "<".to_string(),
        TokenKind::Le => "<=".to_string(),
        TokenKind::Gt => ">".to_string(),
        TokenKind::Ge => ">=".to_string(),
        TokenKind::Plus => "+".to_string(),
        TokenKind::Minus => "-".to_string(),
        TokenKind::Star => "*".to_string(),
        TokenKind::Slash => "/".to_string(),
        TokenKind::Percent => "%".to_string(),
        TokenKind::Arrow => "->".to_string(),
        TokenKind::DotDot => "..".to_string(),
        TokenKind::Pipe => "|".to_string(),
        TokenKind::At => "@".to_string(),
        TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent | TokenKind::Eof => {
            String::new()
        }
    }
}

fn is_word_like(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Def
            | TokenKind::Module
            | TokenKind::Pub
            | TokenKind::Struct
            | TokenKind::Enum
            | TokenKind::Trait
            | TokenKind::Impl
            | TokenKind::Const
            | TokenKind::Let
            | TokenKind::Return
            | TokenKind::If
            | TokenKind::Elif
            | TokenKind::Else
            | TokenKind::While
            | TokenKind::For
            | TokenKind::In
            | TokenKind::Match
            | TokenKind::Case
            | TokenKind::Requires
            | TokenKind::Ensures
            | TokenKind::Invariant
            | TokenKind::Test
            | TokenKind::Assert
            | TokenKind::Import
            | TokenKind::Extern
            | TokenKind::Export
            | TokenKind::Break
            | TokenKind::Continue
            | TokenKind::And
            | TokenKind::Or
            | TokenKind::Not
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Ident(_)
            | TokenKind::Int(_)
            | TokenKind::Str(_)
    )
}

fn is_value_end(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Ident(_)
            | TokenKind::Int(_)
            | TokenKind::Str(_)
            | TokenKind::True
            | TokenKind::False
            | TokenKind::RParen
            | TokenKind::RBracket
    )
}

fn is_binary_operator(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Assign
            | TokenKind::PlusEq
            | TokenKind::MinusEq
            | TokenKind::StarEq
            | TokenKind::SlashEq
            | TokenKind::PercentEq
            | TokenKind::Eq
            | TokenKind::Ne
            | TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Arrow
            | TokenKind::Pipe
            | TokenKind::And
            | TokenKind::Or
    )
}

fn format_tokens(tokens: &[&Token]) -> String {
    let mut out = String::new();
    let mut prev: Option<&TokenKind> = None;
    let mut prev_unary_minus = false;
    for token in tokens {
        let kind = &token.kind;
        let unary_minus = matches!(kind, TokenKind::Minus) && !prev.is_some_and(is_value_end);
        let space = match prev {
            None => false,
            Some(prev_kind) => {
                if prev_unary_minus
                    || matches!(prev_kind, TokenKind::LParen | TokenKind::LBracket)
                    || matches!(prev_kind, TokenKind::Dot | TokenKind::DotDot)
                    || matches!(kind, TokenKind::Dot | TokenKind::DotDot)
                    || matches!(
                        kind,
                        TokenKind::RParen
                            | TokenKind::RBracket
                            | TokenKind::Comma
                            | TokenKind::Colon
                    )
                {
                    false
                } else if matches!(prev_kind, TokenKind::Colon | TokenKind::Comma) {
                    true
                } else if matches!(kind, TokenKind::LParen | TokenKind::LBracket) {
                    !matches!(
                        prev_kind,
                        TokenKind::Ident(_)
                            | TokenKind::RParen
                            | TokenKind::RBracket
                            | TokenKind::Impl
                    )
                } else if matches!(prev_kind, TokenKind::RBracket) && is_word_like(kind) {
                    true
                } else if is_binary_operator(kind) {
                    true
                } else if is_binary_operator(prev_kind) && !prev_unary_minus {
                    true
                } else if is_word_like(prev_kind) && is_word_like(kind) {
                    true
                } else {
                    false
                }
            }
        };
        if space {
            out.push(' ');
        }
        out.push_str(&token_text(kind));
        prev = Some(kind);
        prev_unary_minus = unary_minus;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        lexer::lex(source)
            .expect("source should lex")
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn formats_spacing_and_indentation() {
        let input = "def   main( ):\n  x=1+2*3\n  if x>0:\n      print( x )\n";
        let expected = "def main():\n    x = 1 + 2 * 3\n    if x > 0:\n        print(x)\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_unary_and_binary_minus_and_ranges() {
        let input =
            "def main():\n  x=-1\n  y=x- -2\n  z=not (x==y)\n  for i in 0..10:\n    print( -i )\n";
        let expected = "def main():\n    x = -1\n    y = x - -2\n    z = not (x == y)\n    for i in 0..10:\n        print(-i)\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
    }

    #[test]
    fn preserves_comments_strings_and_collapses_blank_lines() {
        let input = "# header\n\n\n\ndef main(): # trailing\n  s = \"a # b \\\" c\"\n  # inside\n  print( s )\n\n\n";
        let expected = "# header\n\ndef main():  # trailing\n    s = \"a # b \\\" c\"\n    # inside\n    print(s)\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_declarations_contracts_and_match() {
        let input = "extern   \"C\" :\n  def f( x:Int ) -> Int\n\nstruct  P :\n  x : Int\n\nenum E:\n  A\n  B( Int )\n\nexport \"C\" def g(x:mut ref Int)->Bool:\n  requires x>0\n  ensures result\n  match E.B(x):\n    case E.A:\n      return False\n    case E.B(v):\n      return v>0\n\ntest \"t\" :\n  assert g(1)\n";
        let formatted = format_source(input).expect("valid source formats");
        let expected = "extern \"C\":\n    def f(x: Int) -> Int\n\nstruct P:\n    x: Int\n\nenum E:\n    A\n    B(Int)\n\nexport \"C\" def g(x: mut ref Int) -> Bool:\n    requires x > 0\n    ensures result\n    match E.B(x):\n        case E.A:\n            return False\n        case E.B(v):\n            return v > 0\n\ntest \"t\":\n    assert g(1)\n";
        assert_eq!(formatted, expected);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_module_and_pub_declarations() {
        let input = "module   app\n\npub  struct P :\n  x:Int\n\npub enum E:\n  A\n\npub  def f(x:Int)->Int:\n  return x\n";
        let expected = "module app\n\npub struct P:\n    x: Int\n\npub enum E:\n    A\n\npub def f(x: Int) -> Int:\n    return x\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_const_declarations() {
        let input = "pub  const  MAX:Int=2*3+1\nconst FLAG:Bool=MAX>0 and not False\ndef main():\n  print(MAX)\n";
        let expected = "pub const MAX: Int = 2 * 3 + 1\nconst FLAG: Bool = MAX > 0 and not False\ndef main():\n    print(MAX)\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_compound_assignment_operators() {
        let input = "def main():\n  x=1\n  x+=2\n  x-=1\n  x*=3\n  x/=2\n  x%=4\n";
        let expected =
            "def main():\n    x = 1\n    x += 2\n    x -= 1\n    x *= 3\n    x /= 2\n    x %= 4\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_let_bindings_and_tuple_patterns() {
        let input = "def main():\n  let   x:Int=1\n  let(a,b)=(x,2)\n  print( a+b )\n";
        let expected =
            "def main():\n    let x: Int = 1\n    let (a, b) = (x, 2)\n    print(a + b)\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_traits_impls_and_bounds() {
        let input = "trait Show:\n  def show(self:ref Self)->Int:\n\nstruct P:\n  x:Int\n\nimpl Show for P:\n  def show(self:ref P)->Int:\n    return self.x\n\ndef describe[T:Show + Eq](v:ref T)->Int:\n  return v.show()\n";
        let expected = "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\nimpl Show for P:\n    def show(self: ref P) -> Int:\n        return self.x\n\ndef describe[T: Show + Eq](v: ref T) -> Int:\n    return v.show()\n";
        let formatted = format_source(input).expect("valid source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
    }

    #[test]
    fn formats_generic_traits_and_impls() {
        let input = "trait Pick:\n  def pick[U:Show](self:ref Self,value:U)->U:\n\nstruct Box[T:Show]:\n  value:T\n\nimpl[T:Show] Show for Box[T]:\n  def Box.show(self:ref Box[T])->Int:\n    return 1\n";
        let expected = "trait Pick:\n    def pick[U: Show](self: ref Self, value: U) -> U:\n\nstruct Box[T: Show]:\n    value: T\n\nimpl[T: Show] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        return 1\n";
        let formatted = format_source(input).expect("valid generic trait source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
    }

    #[test]
    fn formats_attributes_on_declarations_fields_and_variants() {
        let input = "@derive( Eq , Show )\n@doc( \"point\" )\npub struct Point:\n  @range(0,10)\n  pub x:Int\n  y:Int\n\n@flags\nenum E:\n  @deprecated(\"old\")\n  A\n\n@pure\nconst N:Int=1\n\n@entry\ndef main():\n  return\n";
        let expected = "@derive(Eq, Show)\n@doc(\"point\")\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Int\n\n@flags\nenum E:\n    @deprecated(\"old\")\n    A\n\n@pure\nconst N: Int = 1\n\n@entry\ndef main():\n    return\n";
        let formatted = format_source(input).expect("valid attribute source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn formats_attributes_on_trait_and_impl_methods() {
        let input = "trait Named:\n  @doc(\"sig\")\n  @pure\n  def name(self:ref Self)->Int:\n\nstruct Point:\n  x:Int\n\nimpl Named for Point:\n  @entry\n  def Point.name(self:ref Point)->Int:\n    return self.x\n";
        let expected = "trait Named:\n    @doc(\"sig\")\n    @pure\n    def name(self: ref Self) -> Int:\n\nstruct Point:\n    x: Int\n\nimpl Named for Point:\n    @entry\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n";
        let formatted = format_source(input).expect("valid method attribute source formats");
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted).unwrap(), formatted);
        assert_eq!(kinds(input), kinds(&formatted));
    }

    #[test]
    fn rejects_invalid_source() {
        assert!(format_source("def main(:\n").is_err());
        assert!(format_source("def main():\n\tx = 1\n  y = 2\n").is_err());
    }
}
