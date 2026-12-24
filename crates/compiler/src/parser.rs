//! Recursive-descent parser for the M1 subset.
//!
//! Grammar (M1):
//!
//! ```text
//! program    := NEWLINE* function*
//! function   := "def" IDENT "(" params? ")" ("->" IDENT)? ":" NEWLINE
//!               INDENT statement+ DEDENT
//! params     := param ("," param)* ","?
//! param      := IDENT ":" IDENT
//! statement  := assignment NEWLINE
//!             | call NEWLINE
//!             | "return" expr? NEWLINE
//!             | "if" expr ":" block ("elif" expr ":" block)* ("else" ":" block)?
//!             | "while" expr ":" block
//!             | "for" IDENT "in" expr ".." expr ":" block
//!             | "break" NEWLINE | "continue" NEWLINE
//! block      := ":" NEWLINE INDENT statement+ DEDENT
//! assignment := IDENT "=" expr
//! expr       := or
//! or         := and ("or" and)*
//! and        := not ("and" not)*
//! not        := "not" not | comparison
//! comparison := additive (("==" | "!=" | "<" | "<=" | ">" | ">=") additive)*
//! additive   := multiplicative (("+" | "-") multiplicative)*
//! multiply   := unary (("*" | "/" | "%") unary)*
//! unary      := "-" unary | primary
//! primary    := INT | STRING | "True" | "False" | IDENT | call | "(" expr ")"
//! call       := IDENT "(" (expr ("," expr)*)? ")"
//! ```
//!
//! Comparisons are left-associative and are not chained; use `and` instead.
//! The parser stops at the first syntax error (`E0001`).

use crate::ast::{BinOp, Call, Expr, Function, Param, Program, Stmt, TypeAnn, UnaryOp};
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

    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut functions = Vec::new();
        self.skip_newlines();
        while !self.at(&TokenKind::Eof) {
            if !self.at(&TokenKind::Def) {
                return Err(self
                    .unexpected("`def`")
                    .with_hint("top-level items must be function definitions"));
            }
            functions.push(self.parse_function()?);
            self.skip_newlines();
        }
        Ok(Program { functions })
    }

    fn parse_function(&mut self) -> Result<Function, Diagnostic> {
        let def_span = self.bump().span; // `def`
        let (name, name_span) = match &self.peek().kind {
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
        self.expect_kind(TokenKind::LParen, "`(` after function name")
            .map_err(|d| d.with_hint("functions are written `def name(...):`"))?;

        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let (param_name, param_span) = match &self.peek().kind {
                TokenKind::Ident(name) => {
                    let name = name.clone();
                    let span = self.bump().span;
                    (name, span)
                }
                _ => {
                    return Err(self
                        .unexpected("parameter name")
                        .with_hint("parameters are written `name: Type`"));
                }
            };
            self.expect_kind(TokenKind::Colon, "`:` after parameter name")
                .map_err(|d| d.with_hint("annotate parameters as `name: Int`"))?;
            let (ty_name, ty_span) = match &self.peek().kind {
                TokenKind::Ident(name) => {
                    let name = name.clone();
                    let span = self.bump().span;
                    (name, span)
                }
                _ => {
                    return Err(self
                        .unexpected("parameter type")
                        .with_hint("expected `Int`, `Bool`, `Str`, or `None`"));
                }
            };
            params.push(Param {
                name: param_name,
                name_span: param_span,
                ty: TypeAnn {
                    name: ty_name,
                    span: ty_span,
                },
            });
            if self.at(&TokenKind::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        self.expect_kind(TokenKind::RParen, "`)` after parameters")?;

        let ret = if self.at(&TokenKind::Arrow) {
            self.bump();
            let (ty_name, ty_span) = match &self.peek().kind {
                TokenKind::Ident(name) => {
                    let name = name.clone();
                    let span = self.bump().span;
                    (name, span)
                }
                _ => {
                    return Err(self
                        .unexpected("return type after `->`")
                        .with_hint("expected `Int`, `Bool`, `Str`, or `None`"));
                }
            };
            Some(TypeAnn {
                name: ty_name,
                span: ty_span,
            })
        } else {
            None
        };

        let body = self.parse_block()?;
        Ok(Function {
            name,
            name_span,
            params,
            ret,
            body,
            span: def_span,
        })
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
            body.push(self.parse_stmt()?);
        }
        Ok(body)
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
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            TokenKind::For => {
                self.bump();
                let (var, var_span) = match &self.peek().kind {
                    TokenKind::Ident(name) => {
                        let name = name.clone();
                        let span = self.bump().span;
                        (name, span)
                    }
                    _ => {
                        return Err(self
                            .unexpected("loop variable name")
                            .with_hint("write `for i in 0..n:`"));
                    }
                };
                self.expect_kind(TokenKind::In, "`in` after loop variable")
                    .map_err(|d| d.with_hint("write `for i in 0..n:`"))?;
                let start = self.parse_expr()?;
                self.expect_kind(TokenKind::DotDot, "`..` in `for` range")
                    .map_err(|d| d.with_hint("write `for i in 0..n:` (end exclusive)"))?;
                let end = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt::For {
                    var,
                    var_span,
                    start,
                    end,
                    body,
                })
            }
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
            TokenKind::Ident(_) if self.peek_n(1).kind == TokenKind::Assign => {
                let (name, name_span) = match &self.peek().kind {
                    TokenKind::Ident(name) => {
                        let name = name.clone();
                        let span = self.bump().span;
                        (name, span)
                    }
                    _ => unreachable!(),
                };
                self.bump(); // `=`
                let value = self.parse_expr()?;
                if !self.at(&TokenKind::Newline) {
                    return Err(self.unexpected("newline after assignment"));
                }
                self.bump();
                Ok(Stmt::Assign {
                    name,
                    name_span,
                    value,
                })
            }
            _ => {
                let expr = self.parse_expr()?;
                if !matches!(expr, Expr::Call(_)) {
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
            self.parse_primary()
        }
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
                    self.parse_call(name, span)
                } else {
                    Ok(Expr::Ident(name, span))
                }
            }
            TokenKind::LParen => {
                self.bump();
                let expr = self.parse_expr()?;
                if !self.at(&TokenKind::RParen) {
                    return Err(self
                        .unexpected("`)` to close parenthesized expression")
                        .with_hint("add `)`"));
                }
                self.bump();
                Ok(expr)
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
    fn parses_typed_function_and_return_value() {
        let src = "def add(a: Int, b: Int) -> Int:\n    return a + b\n";
        let program = parse_str(src).unwrap();
        let f = &program.functions[0];
        assert_eq!(f.params.len(), 2);
        assert_eq!(f.params[0].name, "a");
        assert_eq!(f.params[0].ty.name, "Int");
        assert_eq!(f.ret.as_ref().unwrap().name, "Int");
        match &f.body[0] {
            Stmt::Return {
                value: Some(Expr::Binary { op: BinOp::Add, .. }),
                ..
            } => {}
            other => panic!("unexpected statement: {other:?}"),
        }
    }

    #[test]
    fn parses_assignment_if_while_for_and_break_continue() {
        let src = "\
def main():
    x = 1
    if x < 10:
        x = x + 1
    elif x == 10:
        x = 2
    else:
        x = 3
    while x > 0:
        x = x - 1
        if x == 1:
            continue
        if x == 0:
            break
    for i in 0..3:
        print(i)
";
        let program = parse_str(src).unwrap();
        assert_eq!(program.functions[0].body.len(), 4);
    }

    #[test]
    fn parses_boolean_precedence_and_parentheses() {
        let program =
            parse_str("def main():\n    x = not False or True and 1 + 2 * 3 < 8\n").unwrap();
        assert_eq!(program.functions.len(), 1);
    }

    #[test]
    fn rejects_parameter_without_type() {
        let err = parse_str("def main(x):\n    print(\"a\")\n").unwrap_err();
        assert_eq!(err.code, Code::Syntax);
        assert_eq!(err.span, Span::new(1, 11));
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
    fn rejects_for_without_range() {
        let err = parse_str("def main():\n    for i in 0:\n        print(i)\n").unwrap_err();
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
            "def main():\n    if:\n        pass\n",
            "def main():\n    for in ..:\n        break\n",
            "def main():\n    x =\n",
            "def main():\n    def f():\n        return\n",
        ];
        for sample in samples {
            let _ = parse_str(sample);
        }
    }
}
