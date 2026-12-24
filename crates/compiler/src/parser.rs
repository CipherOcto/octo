//! Recursive-descent parser for the M0 subset.
//!
//! Grammar (M0):
//!
//! ```text
//! program    := NEWLINE* function*
//! function   := "def" IDENT "(" ")" ":" NEWLINE INDENT statement+ DEDENT
//! statement  := call NEWLINE | "return" NEWLINE
//! call       := IDENT "(" (expr ("," expr)*)? ")"
//! expr       := INT | STRING | IDENT | call
//! ```
//!
//! The parser stops at the first syntax error (`E0001`).

use crate::ast::{Call, Expr, Function, Program, Stmt};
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

    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut functions = Vec::new();
        self.skip_newlines();
        while !self.at(&TokenKind::Eof) {
            if !self.at(&TokenKind::Def) {
                return Err(self
                    .unexpected("`def`")
                    .with_hint("top-level items must be function definitions in M0"));
            }
            functions.push(self.parse_function()?);
            self.skip_newlines();
        }
        Ok(Program { functions })
    }

    fn parse_function(&mut self) -> Result<Function, Diagnostic> {
        let def_span = self.bump().span; // `def`
        let name = match &self.peek().kind {
            TokenKind::Ident(name) => {
                let name = name.clone();
                let span = self.bump().span;
                (name, span)
            }
            _ => {
                return Err(self
                    .unexpected("function name")
                    .with_hint("function names are identifiers, e.g. `def main():`"));
            }
        };
        let (name, name_span) = name;

        if !self.at(&TokenKind::LParen) {
            return Err(self
                .unexpected("`(` after function name")
                .with_hint("M0 functions are written `def name():`"));
        }
        self.bump();
        if !self.at(&TokenKind::RParen) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "functions in M0 take no parameters",
            )
            .with_hint("write `def name():` with empty parentheses"));
        }
        self.bump();
        if !self.at(&TokenKind::Colon) {
            return Err(self
                .unexpected("`:` after function header")
                .with_hint("add `:` at the end of the `def` line"));
        }
        self.bump();
        if !self.at(&TokenKind::Newline) {
            return Err(self
                .unexpected("newline after function header")
                .with_hint("put the function body on indented lines below"));
        }
        self.bump();
        if !self.at(&TokenKind::Indent) {
            return Err(self
                .unexpected("an indented block")
                .with_hint("indent the function body by a consistent number of spaces"));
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
                return Err(self.unexpected("dedent to end the function body"));
            }
            body.push(self.parse_stmt()?);
        }

        Ok(Function {
            name,
            name_span,
            body,
            span: def_span,
        })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        if self.at(&TokenKind::Return) {
            let span = self.bump().span;
            if !self.at(&TokenKind::Newline) {
                return Err(self
                    .unexpected("newline after `return`")
                    .with_hint("M0 supports only bare `return`"));
            }
            self.bump();
            return Ok(Stmt::Return(span));
        }

        let expr = self.parse_expr()?;
        if !matches!(expr, Expr::Call(_)) {
            return Err(Diagnostic::new(
                Code::Syntax,
                expr.span(),
                "only function calls are supported as statements in M0",
            )
            .with_hint("write a call such as `print(\"hello\")`"));
        }
        if !self.at(&TokenKind::Newline) {
            return Err(self.unexpected("newline after statement"));
        }
        self.bump();
        Ok(Stmt::Expr(expr))
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        let tok = self.peek();
        match &tok.kind {
            TokenKind::Int(value) => {
                let value = *value;
                let span = self.bump().span;
                Ok(Expr::Int(value, span))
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
                    self.parse_call(name, span)
                } else {
                    Ok(Expr::Ident(name, span))
                }
            }
            _ => Err(self.unexpected("expression")),
        }
    }

    fn parse_call(&mut self, callee: String, callee_span: Span) -> Result<Expr, Diagnostic> {
        self.bump(); // `(`
        let mut args = Vec::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if self.at(&TokenKind::Comma) {
                    self.bump();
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
        Ok(Expr::Call(Call {
            callee,
            callee_span,
            args,
            span: callee_span,
        }))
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
                assert_eq!(call.args[0], Expr::Str("hello".into(), Span::new(2, 11)));
            }
            other => panic!("unexpected statement: {other:?}"),
        }
    }

    #[test]
    fn parses_multiple_functions_and_bare_return() {
        let src = "def helper():\n    return\n\ndef main():\n    helper()\n";
        let program = parse_str(src).unwrap();
        assert_eq!(program.functions.len(), 2);
        assert!(matches!(program.functions[0].body[0], Stmt::Return(_)));
    }

    #[test]
    fn rejects_parameters_in_m0() {
        let err = parse_str("def main(x):\n    print(\"a\")\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert_eq!(err.span, Span::new(1, 10));
    }

    #[test]
    fn rejects_return_with_value() {
        let err = parse_str("def main():\n    return 1\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert_eq!(err.span, Span::new(2, 12));
    }

    #[test]
    fn rejects_missing_indented_block() {
        let err = parse_str("def main():\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn rejects_expression_statement_that_is_not_a_call() {
        let err = parse_str("def main():\n    42\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
    }

    #[test]
    fn arbitrary_tokens_do_not_panic() {
        let samples = [
            "",
            "def",
            "def main",
            "def main(",
            "def main():",
            "def main():\n",
            "def main():\n    ",
            "def main():\n    (",
            "def main():\n    print(,)",
            "def main():\n    return return",
            "def main():\n    def f():\n        pass\n",
        ];
        for sample in samples {
            let _ = parse_str(sample);
        }
    }
}
