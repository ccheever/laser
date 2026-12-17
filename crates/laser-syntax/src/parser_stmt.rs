//! Statement, expression, pattern, and literal parsing for Laser v2 Beam (`LLP 0015.003 §1b`).
//!
//! Split out of `parser.rs` to keep every file well under the 1,500-line file cap.

use crate::ast::*;
use crate::lexer::{Span, TokenKind};
use crate::parser::Parser;

impl<'a> Parser<'a> {
    pub(crate) fn parse_block(&mut self) -> Block {
        let m = self.mark();
        let start = self.peek_span();
        let mut stmts = Vec::new();
        if self.expect(TokenKind::LBrace, "expected `{`").is_none() {
            self.finish(SyntaxKind::Block, m);
            return Block { stmts, span: start };
        }
        while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
            let before = self.pos;
            stmts.push(self.parse_stmt());
            if self.pos == before {
                let t = self.bump();
                stmts.push(Stmt::Error(t.span));
            }
        }
        let end = self
            .expect(TokenKind::RBrace, "expected `}` to close block")
            .map(|t| t.span)
            .unwrap_or(self.peek_span());
        self.finish(SyntaxKind::Block, m);
        Block {
            stmts,
            span: start.merge(end),
        }
    }

    fn parse_stmt(&mut self) -> Stmt {
        let m = self.mark();
        let stmt = match self.peek() {
            TokenKind::KwLet | TokenKind::KwVar => self.parse_binding_stmt(),
            TokenKind::KwIf => self.parse_if_stmt(),
            TokenKind::KwFor => self.parse_for_stmt(),
            TokenKind::KwWhile => self.parse_while_stmt(),
            TokenKind::KwWith => self.parse_with_stmt(),
            TokenKind::KwMatch => self.parse_match_stmt(),
            TokenKind::KwReturn => {
                let kw = self.bump();
                if self.has_newline_before_next() || self.peek() == TokenKind::RBrace {
                    Stmt::Return {
                        value: None,
                        span: kw.span,
                    }
                } else {
                    let e = self.parse_expr();
                    let sp = kw.span.merge(e.span());
                    Stmt::Return {
                        value: Some(e),
                        span: sp,
                    }
                }
            }
            TokenKind::KwGive => {
                let kw = self.bump();
                let e = self.parse_expr();
                let sp = kw.span.merge(e.span());
                Stmt::Give { value: e, span: sp }
            }
            TokenKind::KwFail => {
                let kw = self.bump();
                let e = self.parse_expr();
                let sp = kw.span.merge(e.span());
                Stmt::Fail { value: e, span: sp }
            }
            TokenKind::KwTailcall => {
                let kw = self.bump();
                let (callee, cspan) = self.expect_ident("tailcall target");
                let (args, end) = self.parse_call_args(cspan);
                Stmt::Tailcall {
                    callee,
                    args,
                    span: kw.span.merge(end),
                }
            }
            TokenKind::KwBreak => Stmt::Break(self.bump().span),
            TokenKind::KwContinue => Stmt::Continue(self.bump().span),
            _ => {
                let lhs = self.parse_expr();
                let op = match self.peek() {
                    TokenKind::Eq => Some(AssignOp::Eq),
                    TokenKind::PlusEq => Some(AssignOp::PlusEq),
                    TokenKind::MinusEq => Some(AssignOp::MinusEq),
                    TokenKind::PlusPctEq => Some(AssignOp::PlusPctEq),
                    TokenKind::MinusPctEq => Some(AssignOp::MinusPctEq),
                    _ => None,
                };
                if let Some(op) = op {
                    self.bump();
                    let rhs = self.parse_expr();
                    let sp = lhs.span().merge(rhs.span());
                    Stmt::Assign {
                        target: lhs,
                        op,
                        value: rhs,
                        span: sp,
                    }
                } else {
                    let sp = lhs.span();
                    Stmt::Expr { expr: lhs, span: sp }
                }
            }
        };
        self.finish(SyntaxKind::Stmt, m);
        stmt
    }

    fn parse_binding_stmt(&mut self) -> Stmt {
        let kw = self.bump();
        let is_mut = kw.kind == TokenKind::KwVar;
        let (name, _) = self.expect_ident("binding name");
        let ty = if self.eat(TokenKind::Colon).is_some() {
            Some(self.parse_type_expr())
        } else {
            None
        };
        self.expect(TokenKind::Eq, "expected `=` in binding");
        let value = self.parse_expr();
        let sp = kw.span.merge(value.span());
        Stmt::Binding {
            is_mut,
            name,
            ty,
            value,
            span: sp,
        }
    }

    fn parse_if_stmt(&mut self) -> Stmt {
        let kw = self.bump(); // if
        let cond = self.parse_expr();
        let then_block = self.parse_block();
        let mut end = then_block.span;
        let else_branch = if self.eat(TokenKind::KwElse).is_some() {
            if self.peek() == TokenKind::KwIf {
                let elif = self.parse_if_stmt();
                if let Stmt::If { span, .. } = &elif {
                    end = *span;
                }
                Some(ElseBranch::ElseIf(Box::new(elif)))
            } else {
                let eb = self.parse_block();
                end = eb.span;
                Some(ElseBranch::Block(eb))
            }
        } else {
            None
        };
        Stmt::If {
            cond,
            then_block,
            else_branch,
            span: kw.span.merge(end),
        }
    }

    fn parse_for_stmt(&mut self) -> Stmt {
        let kw = self.bump(); // for
        let (var, _) = self.expect_ident("loop index variable");
        self.expect(TokenKind::KwIn, "expected `in` in `for` loop");
        let start = self.parse_expr();
        self.expect(TokenKind::DotDot, "expected `..` range in `for` loop");
        let end_expr = self.parse_expr();
        let (invariants, _decreases, body) = self.parse_loop_body();
        let sp = kw.span.merge(body.span);
        Stmt::For {
            var,
            start,
            end: end_expr,
            invariants,
            body,
            span: sp,
        }
    }

    fn parse_while_stmt(&mut self) -> Stmt {
        let kw = self.bump(); // while
        let cond = self.parse_expr();
        let (invariants, decreases, body) = self.parse_loop_body();
        let sp = kw.span.merge(body.span);
        Stmt::While {
            cond,
            invariants,
            decreases,
            body,
            span: sp,
        }
    }

    fn parse_loop_body(&mut self) -> (Vec<Expr>, Option<Expr>, Block) {
        let m = self.mark();
        let start = self.peek_span();
        let mut invariants = Vec::new();
        let mut decreases = None;
        let mut stmts = Vec::new();
        if self.expect(TokenKind::LBrace, "expected `{` for loop body").is_none() {
            self.finish(SyntaxKind::Block, m);
            return (invariants, decreases, Block { stmts, span: start });
        }
        while self.peek() == TokenKind::Ident
            && matches!(self.peek_text(), "invariant" | "decreases")
        {
            let kw = self.bump().text(self.src);
            let e = self.parse_expr();
            if kw == "invariant" {
                invariants.push(e);
            } else {
                decreases = Some(e);
            }
        }
        while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
            let before = self.pos;
            stmts.push(self.parse_stmt());
            if self.pos == before {
                let t = self.bump();
                stmts.push(Stmt::Error(t.span));
            }
        }
        let end = self
            .expect(TokenKind::RBrace, "expected `}` to close loop body")
            .map(|t| t.span)
            .unwrap_or(self.peek_span());
        self.finish(SyntaxKind::Block, m);
        (
            invariants,
            decreases,
            Block {
                stmts,
                span: start.merge(end),
            },
        )
    }

    fn parse_with_stmt(&mut self) -> Stmt {
        let kw = self.bump(); // with
        let (binding, _) = self.expect_ident("view binding name");
        self.expect(TokenKind::Eq, "expected `=` in `with` block");
        let expr = self.parse_expr();
        let body = self.parse_block();
        let sp = kw.span.merge(body.span);
        Stmt::With {
            binding,
            expr,
            body,
            span: sp,
        }
    }

    fn parse_match_stmt(&mut self) -> Stmt {
        let kw = self.bump(); // match
        let scrutinee = self.parse_expr();
        let mut arms = Vec::new();
        let mut end = scrutinee.span();
        if self.expect(TokenKind::LBrace, "expected `{` for match arms").is_some() {
            while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
                let before = self.pos;
                let pat = self.parse_pattern();
                let pstart = pattern_span(&pat);
                self.expect(TokenKind::FatArrow, "expected `=>` in match arm");
                let body = self.parse_block();
                let aspan = pstart.merge(body.span);
                arms.push(MatchArm {
                    pattern: pat,
                    body,
                    span: aspan,
                });
                if self.pos == before {
                    self.bump();
                }
            }
            if let Some(rb) = self.expect(TokenKind::RBrace, "expected `}` after match arms") {
                end = rb.span;
            }
        }
        Stmt::Match {
            scrutinee,
            arms,
            span: kw.span.merge(end),
        }
    }

    fn parse_pattern(&mut self) -> Pattern {
        let first = self.parse_single_pattern();
        if self.peek() != TokenKind::Pipe {
            return first;
        }
        let mut alts = vec![first];
        let start = pattern_span(&alts[0]);
        let mut end = start;
        while self.eat(TokenKind::Pipe).is_some() {
            let next = self.parse_single_pattern();
            end = pattern_span(&next);
            alts.push(next);
        }
        Pattern::Or(alts, start.merge(end))
    }

    fn parse_single_pattern(&mut self) -> Pattern {
        match self.peek() {
            TokenKind::KwTrue => Pattern::Bool(true, self.bump().span),
            TokenKind::KwFalse => Pattern::Bool(false, self.bump().span),
            TokenKind::Minus => {
                let m = self.bump();
                if self.peek() == TokenKind::IntLit {
                    let t = self.bump();
                    let v = parse_int_literal(t.text(self.src)).unwrap_or(0);
                    Pattern::Int(-v, m.span.merge(t.span))
                } else {
                    self.error("LSR0006", m.span, "expected integer after `-` in pattern".into(), None);
                    Pattern::Wildcard(m.span)
                }
            }
            TokenKind::IntLit => {
                let t = self.bump();
                let v = parse_int_literal(t.text(self.src)).unwrap_or(0);
                Pattern::Int(v, t.span)
            }
            TokenKind::Ident if self.peek_text() == "_" => Pattern::Wildcard(self.bump().span),
            TokenKind::Ident => {
                let t1 = self.bump();
                let name = t1.text(self.src).to_string();
                if self.eat(TokenKind::Dot).is_some() {
                    let (v, mut end) = self.expect_ident("variant name");
                    let mut bindings = Vec::new();
                    if self.eat(TokenKind::LParen).is_some() {
                        while !matches!(self.peek(), TokenKind::RParen | TokenKind::Eof) {
                            let (b, _) = self.expect_ident("pattern binding");
                            bindings.push(b);
                            if self.eat(TokenKind::Comma).is_none() {
                                break;
                            }
                        }
                        if let Some(rp) = self.expect(TokenKind::RParen, "expected `)` in pattern") {
                            end = rp.span;
                        }
                    }
                    Pattern::Variant {
                        enum_name: name,
                        variant: v,
                        bindings,
                        span: t1.span.merge(end),
                    }
                } else {
                    Pattern::ConstIdent(name, t1.span)
                }
            }
            _ => {
                let sp = self.peek_span();
                self.error("LSR0006", sp, "expected pattern".into(), None);
                Pattern::Wildcard(sp)
            }
        }
    }

    pub(crate) fn parse_expr(&mut self) -> Expr {
        // Brace-free contract forms: `when <e> is <Pat> => <cond>` and `forall i[, j] where <g> => <b>`
        if self.peek() == TokenKind::Ident && self.peek_text() == "when" {
            let kw = self.bump();
            let scrut = self.parse_binary_expr(0);
            if self.peek() == TokenKind::Ident && self.peek_text() == "is" {
                self.bump();
            } else {
                let sp = self.peek_span();
                self.error("LSR0007", sp, "expected `is` in `when ... is ... => ...`".into(), None);
            }
            let pattern = self.parse_pattern();
            self.expect(TokenKind::FatArrow, "expected `=>` in `when` implication");
            let body = self.parse_expr();
            let sp = kw.span.merge(body.span());
            return Expr::WhenIs {
                scrutinee: Box::new(scrut),
                pattern,
                body: Box::new(body),
                span: sp,
            };
        }
        if self.peek() == TokenKind::Ident && self.peek_text() == "forall" {
            let kw = self.bump();
            let mut vars = Vec::new();
            loop {
                let (v, _) = self.expect_ident("quantified index variable");
                vars.push(v);
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
            }
            if self.peek() == TokenKind::Ident && self.peek_text() == "where" {
                self.bump();
            } else {
                let sp = self.peek_span();
                self.error("LSR0008", sp, "expected `where` in `forall` contract".into(), None);
            }
            let guard = self.parse_binary_expr(0);
            self.expect(TokenKind::FatArrow, "expected `=>` in `forall` contract");
            let body = self.parse_expr();
            let sp = kw.span.merge(body.span());
            return Expr::Forall {
                vars,
                guard: Box::new(guard),
                body: Box::new(body),
                span: sp,
            };
        }
        if self.peek() == TokenKind::KwWith {
            let kw = self.bump();
            let (binding, _) = self.expect_ident("view binding name");
            self.expect(TokenKind::Eq, "expected `=` in `with` expression");
            let expr = self.parse_expr();
            let body = self.parse_block();
            let sp = kw.span.merge(body.span);
            return Expr::With {
                binding,
                expr: Box::new(expr),
                body,
                span: sp,
            };
        }
        if self.peek() == TokenKind::KwTry {
            let kw = self.bump();
            let expr = self.parse_binary_expr(0);
            let sp = kw.span.merge(expr.span());
            return Expr::Try {
                expr: Box::new(expr),
                span: sp,
            };
        }
        self.parse_binary_expr(0)
    }

    fn parse_binary_expr(&mut self, min_bp: u8) -> Expr {
        let mut lhs = self.parse_unary_expr();
        loop {
            // In newline-terminated Beam, do not treat a `-` on the next line as subtraction.
            if self.has_newline_before_next() && self.peek() == TokenKind::Minus {
                break;
            }
            let Some((op, l_bp, r_bp)) = self.peek_binop() else {
                break;
            };
            if l_bp < min_bp {
                break;
            }
            self.bump();
            let rhs = self.parse_binary_expr(r_bp);
            let span = lhs.span().merge(rhs.span());
            self.check_mixed_precedence(&lhs, op, &rhs, span);
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        lhs
    }

    /// Enforce Beam's error-detecting precedence rule:
    /// - Arithmetic (`Mul`/`Add`) binds tighter than comparisons (`Cmp`) naturally.
    /// - Mixing `LogAnd`/`LogOr` with `Cmp`, mixing `LogAnd` with `LogOr`, or mixing `Bit` with
    ///   `Add`/`Mul`/`Cmp` requires explicit parentheses `(...)`.
    fn check_mixed_precedence(&mut self, lhs: &Expr, op: BinOp, rhs: &Expr, span: Span) {
        let parent = op.class();
        for child_expr in [lhs, rhs] {
            if let Expr::Binary { op: child_op, .. } = child_expr {
                let child = child_op.class();
                let forbidden = matches!(
                    (parent, child),
                    (OpClass::LogAnd, OpClass::LogOr)
                        | (OpClass::LogOr, OpClass::LogAnd)
                        | (OpClass::LogAnd | OpClass::LogOr, OpClass::Cmp)
                        | (OpClass::Bit, OpClass::Add | OpClass::Mul | OpClass::Cmp)
                        | (OpClass::Add | OpClass::Mul | OpClass::Cmp, OpClass::Bit)
                );
                if forbidden {
                    self.error(
                        "LSR0010",
                        span,
                        "mixing operator precedence classes requires explicit parentheses `(...)`".into(),
                        Some("Wrap sub-expressions in `(...)`, e.g. `(a == b) && (c <= d)`".into()),
                    );
                }
            }
        }
    }

    fn peek_binop(&mut self) -> Option<(BinOp, u8, u8)> {
        let op = match self.peek() {
            TokenKind::PipePipe => (BinOp::Or, 2, 3),
            TokenKind::AmpAmp => (BinOp::And, 4, 5),
            TokenKind::EqEq => (BinOp::Eq, 6, 7),
            TokenKind::BangEq => (BinOp::Ne, 6, 7),
            TokenKind::Lt => (BinOp::Lt, 6, 7),
            TokenKind::LtEq => (BinOp::Le, 6, 7),
            TokenKind::Gt => (BinOp::Gt, 6, 7),
            TokenKind::GtEq => (BinOp::Ge, 6, 7),
            TokenKind::Pipe => (BinOp::BitOr, 8, 9),
            TokenKind::Caret => (BinOp::BitXor, 10, 11),
            TokenKind::Amp => (BinOp::BitAnd, 12, 13),
            TokenKind::Shl => (BinOp::Shl, 14, 15),
            TokenKind::Shr => (BinOp::Shr, 14, 15),
            TokenKind::Plus => (BinOp::Add, 16, 17),
            TokenKind::Minus => (BinOp::Sub, 16, 17),
            TokenKind::PlusPct => (BinOp::WrapAdd, 16, 17),
            TokenKind::MinusPct => (BinOp::WrapSub, 16, 17),
            TokenKind::Star => (BinOp::Mul, 18, 19),
            TokenKind::Slash => (BinOp::Div, 18, 19),
            TokenKind::Percent => (BinOp::Rem, 18, 19),
            TokenKind::StarPct => (BinOp::WrapMul, 18, 19),
            _ => return None,
        };
        Some(op)
    }

    fn parse_unary_expr(&mut self) -> Expr {
        match self.peek() {
            TokenKind::Minus => {
                let t = self.bump();
                let e = self.parse_unary_expr();
                let sp = t.span.merge(e.span());
                Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(e),
                    span: sp,
                }
            }
            TokenKind::Bang => {
                let t = self.bump();
                let e = self.parse_unary_expr();
                let sp = t.span.merge(e.span());
                Expr::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(e),
                    span: sp,
                }
            }
            TokenKind::Tilde => {
                let t = self.bump();
                let e = self.parse_unary_expr();
                let sp = t.span.merge(e.span());
                Expr::Unary {
                    op: UnaryOp::BitNot,
                    expr: Box::new(e),
                    span: sp,
                }
            }
            _ => self.parse_postfix_expr(),
        }
    }

    fn parse_postfix_expr(&mut self) -> Expr {
        let mut expr = self.parse_primary_expr();
        loop {
            if self.eat(TokenKind::Dot).is_some() {
                let (field, fspan) = self.expect_ident("field or method name");
                let sp = expr.span().merge(fspan);
                expr = Expr::Field {
                    base: Box::new(expr),
                    field,
                    span: sp,
                };
            } else if !self.has_newline_before_next() && self.peek() == TokenKind::LParen {
                let (args, end) = self.parse_call_args(expr.span());
                let sp = expr.span().merge(end);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args,
                    span: sp,
                };
            } else {
                break;
            }
        }
        expr
    }

    fn parse_call_args(&mut self, fallback: Span) -> (Vec<CallArg>, Span) {
        let mut args = Vec::new();
        if self.expect(TokenKind::LParen, "expected `(` for call arguments").is_none() {
            return (args, fallback);
        }
        while !matches!(self.peek(), TokenKind::RParen | TokenKind::Eof) {
            let astart = self.peek_span();
            let mode = match self.peek() {
                TokenKind::KwIn => {
                    self.bump();
                    Some(ParamMode::In)
                }
                TokenKind::KwOut => {
                    self.bump();
                    Some(ParamMode::Out)
                }
                TokenKind::KwInOut => {
                    self.bump();
                    Some(ParamMode::InOut)
                }
                TokenKind::KwMove => {
                    self.bump();
                    Some(ParamMode::Move)
                }
                _ => None,
            };
            // Check for named or punned argument: `ident:` followed by `,` / `)` (punned) or expr!
            if Self::is_ident_like(self.peek()) && self.peek_nth(1) == TokenKind::Colon {
                let lbl_tok = self.bump();
                let label = lbl_tok.text(self.src).to_string();
                let colon = self.bump();
                let is_punned = matches!(self.peek(), TokenKind::Comma | TokenKind::RParen);
                let (value, end) = if is_punned {
                    (Expr::Ident(label.clone(), lbl_tok.span), colon.span)
                } else {
                    let e = self.parse_expr();
                    let sp = e.span();
                    (e, sp)
                };
                args.push(CallArg {
                    mode,
                    label: Some(label),
                    punned: is_punned,
                    value,
                    span: astart.merge(end),
                });
            } else {
                let value = self.parse_expr();
                let end = value.span();
                args.push(CallArg {
                    mode,
                    label: None,
                    punned: false,
                    value,
                    span: astart.merge(end),
                });
            }
            if self.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        let end = self
            .expect(TokenKind::RParen, "expected `)` after call arguments")
            .map(|t| t.span)
            .unwrap_or(fallback);
        (args, end)
    }

    fn parse_primary_expr(&mut self) -> Expr {
        match self.peek() {
            TokenKind::IntLit => {
                let t = self.bump();
                let v = parse_int_literal(t.text(self.src)).unwrap_or_else(|| {
                    self.error("LSR0011", t.span, "invalid integer literal".into(), None);
                    0
                });
                Expr::Int(v, t.span)
            }
            TokenKind::InvalidNumber => {
                let t = self.bump();
                self.error("LSR0011", t.span, crate::lexer::NUMBER_SUFFIX.into(), None);
                Expr::Hole(t.span)
            }
            TokenKind::FloatLit => {
                let t = self.bump();
                let raw = t.text(self.src);
                let normalized;
                let text = if raw.contains('_') {
                    normalized = raw.replace('_', "");
                    &normalized
                } else {
                    raw
                };
                match text.parse::<f64>() {
                    Ok(v) => Expr::Float(v, t.span),
                    Err(_) => {
                        self.error("LSR0011", t.span, "invalid floating literal".into(), None);
                        Expr::Hole(t.span)
                    }
                }
            }
            TokenKind::KwTrue => Expr::Bool(true, self.bump().span),
            TokenKind::KwFalse => Expr::Bool(false, self.bump().span),
            TokenKind::ByteLit => {
                let t = self.bump();
                let b = parse_byte_literal(t.text(self.src)).unwrap_or_else(|| {
                    self.error("LSR0012", t.span, "invalid byte literal".into(), None);
                    0
                });
                Expr::Byte(b, t.span)
            }
            TokenKind::ByteStrLit => {
                let t = self.bump();
                let bs = parse_byte_string(t.text(self.src));
                Expr::ByteStr(bs, t.span)
            }
            TokenKind::StrLit => {
                let t = self.bump();
                let s = parse_string_lit(t.text(self.src));
                Expr::Str(s, t.span)
            }
            TokenKind::Ident
            | TokenKind::KwSlab
            | TokenKind::KwReprC
            | TokenKind::KwRecord
            | TokenKind::KwSum => {
                let t = self.bump();
                Expr::Ident(t.text(self.src).to_string(), t.span)
            }
            TokenKind::LParen => {
                let lp = self.bump();
                let inner = self.parse_expr();
                let rp = self.expect(TokenKind::RParen, "expected `)`");
                let end = rp.map(|t| t.span).unwrap_or(inner.span());
                Expr::Paren(Box::new(inner), lp.span.merge(end))
            }
            TokenKind::KwIf | TokenKind::KwWhile | TokenKind::KwFor | TokenKind::KwMatch => {
                let kw = self.bump();
                let kw_text = kw.text(self.src).to_string();
                self.error(
                    "LSR0013",
                    kw.span,
                    format!("`{kw_text}` is a statement, not an expression"),
                    Some(format!("Initialize a `var` before `{kw_text}` and assign inside its branches.")),
                );
                let mut depth = 0i32;
                while self.peek() != TokenKind::Eof {
                    if depth == 0 && self.has_newline_before_next() {
                        break;
                    }
                    match self.peek() {
                        TokenKind::LBrace => {
                            depth += 1;
                            self.bump();
                        }
                        TokenKind::RBrace => {
                            if depth > 0 {
                                depth -= 1;
                                self.bump();
                                if depth == 0 && self.peek() != TokenKind::KwElse {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                        _ => {
                            self.bump();
                        }
                    }
                }
                Expr::Hole(kw.span)
            }
            _ => {
                let t = self.bump();
                self.error(
                    "LSR0013",
                    t.span,
                    format!("expected expression; found `{}`", t.text(self.src)),
                    None,
                );
                Expr::Hole(t.span)
            }
        }
    }
}

fn pattern_span(p: &Pattern) -> Span {
    match p {
        Pattern::Wildcard(s)
        | Pattern::Variant { span: s, .. }
        | Pattern::Int(_, s)
        | Pattern::ConstIdent(_, s)
        | Pattern::Or(_, s)
        | Pattern::Bool(_, s) => *s,
    }
}

pub(crate) fn parse_int_literal(text: &str) -> Option<i128> {
    let clean: String = text.chars().filter(|&c| c != '_').collect();
    if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i128::from_str_radix(hex, 16).ok()
    } else if let Some(bin) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        i128::from_str_radix(bin, 2).ok()
    } else {
        clean.parse::<i128>().ok()
    }
}

fn parse_byte_literal(text: &str) -> Option<u8> {
    let inner = text.strip_prefix("b'")?.strip_suffix('\'')?;
    let bytes = inner.as_bytes();
    if bytes.len() == 1 {
        return Some(bytes[0]);
    }
    if bytes.len() == 2 && bytes[0] == b'\\' {
        return match bytes[1] {
            b'n' => Some(b'\n'),
            b'r' => Some(b'\r'),
            b't' => Some(b'\t'),
            b'0' => Some(0),
            b'\\' => Some(b'\\'),
            b'\'' => Some(b'\''),
            _ => None,
        };
    }
    if bytes.len() == 4 && bytes[0] == b'\\' && bytes[1] == b'x' {
        let hi = hex_nibble(bytes[2])?;
        let lo = hex_nibble(bytes[3])?;
        return Some((hi << 4) | lo);
    }
    None
}

fn parse_byte_string(text: &str) -> Vec<u8> {
    let inner = text
        .strip_prefix("b\"")
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or("");
    unescape_bytes(inner.as_bytes())
}

fn parse_string_lit(text: &str) -> String {
    let inner = text
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or("");
    String::from_utf8_lossy(&unescape_bytes(inner.as_bytes())).into_owned()
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn unescape_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' => {
                    out.push(b'\n');
                    i += 2;
                }
                b'r' => {
                    out.push(b'\r');
                    i += 2;
                }
                b't' => {
                    out.push(b'\t');
                    i += 2;
                }
                b'0' => {
                    out.push(0);
                    i += 2;
                }
                b'\\' => {
                    out.push(b'\\');
                    i += 2;
                }
                b'"' => {
                    out.push(b'"');
                    i += 2;
                }
                b'x' if i + 3 < bytes.len() => {
                    if let (Some(hi), Some(lo)) = (hex_nibble(bytes[i + 2]), hex_nibble(bytes[i + 3])) {
                        out.push((hi << 4) | lo);
                        i += 4;
                    } else {
                        out.push(b'x');
                        i += 2;
                    }
                }
                other => {
                    out.push(other);
                    i += 2;
                }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}
