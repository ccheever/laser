use super::*;
use crate::token::TemplateRaw;

impl Parser<'_> {
    fn loop_spec(&mut self) -> Parsed<LoopSpec> {
        let mut spec = LoopSpec::default();
        loop {
            self.newlines();
            let start = self.span();
            if self.eat_contextual("invariant") {
                let mut clause = self.expression(false)?;
                clause.span = self.end_span(start);
                spec.invariants.push(clause);
            } else if self.eat_contextual("decreases") {
                if spec.decreases.is_some() {
                    return self.expected("only one decreases clause per loop");
                }
                let mut clause = self.expression(false)?;
                clause.span = self.end_span(start);
                spec.decreases = Some(Box::new(clause));
            } else {
                return Ok(spec);
            }
        }
    }
    pub(super) fn expression(&mut self, records: bool) -> Parsed<Expr> {
        self.expr_bp(0, records, true)
    }
    fn make_expr(&self, start: Span, kind: ExprKind) -> Expr {
        Expr {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            kind,
        }
    }
    fn expr_bp(&mut self, min: u8, records: bool, casts: bool) -> Parsed<Expr> {
        let start = self.span();
        let mut lhs = self.prefix(records, casts)?;
        // @ref LLP 0001.002#16-grammar-sketch — comparisons and ranges do not chain.
        // Track operators in this Pratt call, so explicit grouping starts fresh
        // without adding parentheses to the shared AST representation.
        let mut saw_comparison = false;
        let mut saw_range = false;
        loop {
            if min <= 24
                && self.at(Punct::Bang)
                && matches!(
                    self.tokens.get(self.pos + 1).map(|t| &t.kind),
                    Some(TokenKind::Punct(
                        Punct::LParen | Punct::LBracket | Punct::LBrace
                    ))
                )
                && matches!(&lhs.kind, ExprKind::Path(_) | ExprKind::Field { .. })
            {
                self.divergence("D008", self.span());
                self.bump();
                let close = match self.bump().kind {
                    TokenKind::Punct(Punct::LParen) => Punct::RParen,
                    TokenKind::Punct(Punct::LBracket) => Punct::RBracket,
                    _ => Punct::RBrace,
                };
                self.skip_group_tail(close)?;
                lhs.span = self.end_span(start);
                continue;
            }
            if binary(self.kind()).is_some_and(|op| op.precedence() * 2 < min) {
                break;
            }
            if let TokenKind::Punct(p) = self.kind() {
                if self.expr_stops.contains(p)
                    && (!matches!(p, Punct::Gt | Punct::Shr | Punct::Ge)
                        || self.refinement_type_close(saw_comparison))
                {
                    break;
                }
            }
            if min <= 24 && self.eat(Punct::LParen) {
                let args = self.arguments(Punct::RParen)?;
                lhs = self.make_expr(
                    start,
                    ExprKind::Call {
                        callee: Box::new(lhs),
                        args,
                    },
                );
                continue;
            }
            if min <= 24 && self.eat(Punct::LBracket) {
                let index = self.nested_expression()?;
                self.expect(Punct::RBracket)?;
                lhs = self.make_expr(
                    start,
                    ExprKind::Index {
                        base: Box::new(lhs),
                        index: Box::new(index),
                    },
                );
                continue;
            }
            if min <= 24 && (self.eat(Punct::Dot) || self.eat(Punct::ColonColon)) {
                let name = self.ident()?;
                let args = self.expression_type_args();
                let path_like = matches!(&lhs.kind, ExprKind::Path(p) if p.segments[0].name.name.starts_with(|c: char| c.is_ascii_uppercase()));
                let qualified = record_path(&lhs).filter(|_| {
                    path_like
                        || (records && self.at(Punct::LBrace))
                        || (!args.is_empty() && !self.at(Punct::LParen))
                });
                if let Some(mut path) = qualified {
                    path.segments.push(PathSegment { name, args });
                    path.span = self.end_span(start);
                    lhs = self.make_expr(start, ExprKind::Path(path));
                } else if self.eat(Punct::LParen) {
                    let arguments = self.arguments(Punct::RParen)?;
                    lhs = self.make_expr(
                        start,
                        ExprKind::MethodCall {
                            receiver: Box::new(lhs),
                            method: name,
                            turbofish: args,
                            args: arguments,
                        },
                    );
                } else {
                    if !args.is_empty() {
                        return self.expected("`(` after method type arguments");
                    }
                    lhs = self.make_expr(
                        start,
                        ExprKind::Field {
                            base: Box::new(lhs),
                            name,
                        },
                    );
                }
                continue;
            }
            if min <= 22 && self.eat(Punct::Question) {
                lhs = self.make_expr(start, ExprKind::Try(Box::new(lhs)));
                continue;
            }
            if records && min <= 24 && self.at(Punct::LBrace) {
                if let Some(path) = record_path(&lhs) {
                    self.bump();
                    let fields = self.field_initializers()?;
                    lhs = self.make_expr(start, ExprKind::Record { path, fields });
                    continue;
                }
            }
            if casts && min <= 20 && self.eat_kw("as") {
                let ty = self.ty()?;
                lhs = self.make_expr(
                    start,
                    ExprKind::Cast {
                        expr: Box::new(lhs),
                        ty,
                    },
                );
                continue;
            }
            if min <= 1 && (self.at(Punct::DotDot) || self.at(Punct::DotDotEq)) {
                if saw_range {
                    return self.expected("parentheses around chained ranges");
                }
                saw_range = true;
                let inclusive = self.eat(Punct::DotDotEq);
                if !inclusive {
                    self.bump();
                }
                let rhs = self.expr_bp(2, records, casts)?;
                lhs = self.make_expr(
                    start,
                    ExprKind::Range {
                        lo: Box::new(lhs),
                        hi: Box::new(rhs),
                        inclusive,
                    },
                );
                continue;
            }
            let Some(op) = binary(self.kind()) else {
                break;
            };
            let precedence = op.precedence() * 2;
            if precedence < min {
                break;
            }
            if op.precedence() == 3 {
                if saw_comparison {
                    return self.expected("parentheses around chained comparisons");
                }
                saw_comparison = true;
            }
            self.bump();
            self.newlines();
            let rhs = self.expr_bp(precedence + 1, records, casts)?;
            lhs = self.make_expr(
                start,
                ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            );
        }
        Ok(lhs)
    }
    fn expression_type_args(&mut self) -> Vec<Type> {
        if !self.at(Punct::Lt) {
            return vec![];
        }
        // `<` is comparison unless a complete type argument list precedes a
        // postfix, operator, or expression boundary. Failed lookahead emits no errors.
        let saved_pos = self.pos;
        let saved_span = self.last_span;
        let saved_tokens = self.tokens.clone();
        let saved_diagnostics = self.diags.items.len();
        let args = self.type_args(true);
        if let Ok(args) = args {
            let split_operator = matches!(self.kind(), TokenKind::Punct(Punct::Gt | Punct::Eq))
                && self.span().start == self.last_span.end;
            let follower = matches!(
                self.kind(),
                TokenKind::Punct(
                    Punct::LParen
                        | Punct::LBracket
                        | Punct::Dot
                        | Punct::LBrace
                        | Punct::RParen
                        | Punct::RBracket
                        | Punct::RBrace
                        | Punct::Comma
                        | Punct::Question
                        | Punct::DotDot
                        | Punct::DotDotEq
                ) | TokenKind::Newline
                    | TokenKind::Eof
                    | TokenKind::Keyword("as" | "else")
            ) || binary(self.kind()).is_some();
            if !split_operator && follower {
                return args;
            }
        }
        self.pos = saved_pos;
        self.last_span = saved_span;
        self.tokens = saved_tokens;
        self.diags.items.truncate(saved_diagnostics);
        vec![]
    }
    fn prefix(&mut self, records: bool, casts: bool) -> Parsed<Expr> {
        let start = self.span();
        let kind = if self.at(Punct::Minus) || self.at(Punct::Bang) {
            let op = if self.eat(Punct::Minus) {
                UnOp::Neg
            } else {
                self.bump();
                UnOp::Not
            };
            ExprKind::Unary {
                op,
                expr: Box::new(self.expr_bp(21, records, casts)?),
            }
        } else if self.eat_kw("await") {
            // `await work()?` propagates the awaited result; parentheses can
            // explicitly put propagation inside the await operand.
            ExprKind::Await(Box::new(self.expr_bp(23, records, casts)?))
        } else if self.eat_kw("async") {
            self.newlines();
            ExprKind::Async(self.block()?)
        } else if self.eat_kw("unsafe") {
            self.newlines();
            ExprKind::Unsafe(self.block()?)
        } else if self.at(Punct::LBrace) {
            let next = self.tokens[self.pos + 1..]
                .iter()
                .find(|t| t.kind != TokenKind::Newline);
            if next.is_some_and(|t| t.kind == TokenKind::Punct(Punct::DotDot)) {
                if !records {
                    return self.expected("parentheses around a record update in a condition");
                }
                self.bump();
                self.newlines();
                self.expect(Punct::DotDot)?;
                let base = Box::new(self.expression(true)?);
                self.newlines();
                if !self.at(Punct::RBrace) {
                    self.expect(Punct::Comma)?;
                }
                let fields = self.field_initializers()?;
                ExprKind::RecordUpdate { base, fields }
            } else {
                ExprKind::Block(self.block()?)
            }
        } else if self.eat_kw("if") {
            let pattern = if self.kw("let") {
                self.divergence("D005", self.span());
                self.bump();
                let pattern = self.pattern()?;
                self.expect(Punct::Eq)?;
                Some(pattern)
            } else {
                None
            };
            let cond = self.expression(false)?;
            self.newlines();
            let then = self.block()?;
            let else_ = if self.eat_kw("else") {
                self.newlines();
                if !self.kw("if") && !self.at(Punct::LBrace) {
                    return self.expected("`if` or block after `else`");
                }
                Some(Box::new(self.prefix(false, true)?))
            } else {
                None
            };
            if let Some(pat) = pattern {
                let then_span = then.span;
                let fallback = else_.map(|e| *e).unwrap_or(Expr {
                    id: NodeId::DUMMY,
                    span: then_span,
                    kind: ExprKind::Lit(Lit::Unit),
                });
                ExprKind::Match {
                    scrutinee: Box::new(cond),
                    arms: vec![
                        Arm {
                            id: NodeId::DUMMY,
                            span: pat.span.to(then_span),
                            pat,
                            guard: None,
                            body: Expr {
                                id: NodeId::DUMMY,
                                span: then_span,
                                kind: ExprKind::Block(then),
                            },
                        },
                        Arm {
                            id: NodeId::DUMMY,
                            span: fallback.span,
                            pat: Pattern {
                                id: NodeId::DUMMY,
                                span: fallback.span,
                                kind: PatternKind::Wild,
                            },
                            guard: None,
                            body: fallback,
                        },
                    ],
                }
            } else {
                ExprKind::If {
                    cond: Box::new(cond),
                    then,
                    else_,
                }
            }
        } else if self.eat_kw("match") {
            let scrutinee = self.expression(false)?;
            self.newlines();
            self.expect(Punct::LBrace)?;
            self.newlines();
            let mut arms = vec![];
            while !self.at(Punct::RBrace) {
                let start = self.span();
                let pat = self.pattern()?;
                let guard = if self.eat_kw("if") {
                    Some(self.expression(false)?)
                } else {
                    None
                };
                self.expect(Punct::FatArrow)?;
                let body = self.expression(true)?;
                arms.push(Arm {
                    id: NodeId::DUMMY,
                    span: self.end_span(start),
                    pat,
                    guard,
                    body,
                });
                self.separator(Punct::RBrace)?;
            }
            self.expect(Punct::RBrace)?;
            ExprKind::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            }
        } else if self.kw("for")
            || self.kw("while")
            || self.kw("loop")
            || self.at(Punct::Apostrophe)
        {
            let label = self.label()?;
            if label.is_some() {
                self.expect(Punct::Colon)?;
            }
            if self.eat_kw("for") {
                let pat = self.pattern()?;
                self.expect_kw("in")?;
                let iter = self.expression(false)?;
                self.newlines();
                ExprKind::For {
                    label,
                    pat,
                    iter: Box::new(iter),
                    spec: self.loop_spec()?,
                    body: self.block()?,
                }
            } else if self.eat_kw("while") {
                let cond = self.expression(false)?;
                self.newlines();
                ExprKind::While {
                    label,
                    cond: Box::new(cond),
                    spec: self.loop_spec()?,
                    body: self.block()?,
                }
            } else {
                self.expect_kw("loop")?;
                self.newlines();
                ExprKind::Loop {
                    label,
                    body: self.block()?,
                }
            }
        } else if self.eat_kw("return") {
            ExprKind::Return(if self.expression_end() {
                None
            } else {
                Some(Box::new(self.expr_bp(0, records, casts)?))
            })
        } else if self.eat_kw("break") {
            let label = self.label()?;
            let value = if self.expression_end() {
                None
            } else {
                Some(Box::new(self.expr_bp(0, records, casts)?))
            };
            ExprKind::Break { label, value }
        } else if self.eat_kw("continue") {
            ExprKind::Continue {
                label: self.label()?,
            }
        } else if self.at(Punct::Pipe) || self.at(Punct::PipePipe) {
            let empty = self.eat(Punct::PipePipe);
            let mut params = vec![];
            if !empty {
                self.expect(Punct::Pipe)?;
                while !self.at(Punct::Pipe) {
                    let start = self.span();
                    let name = self.ident()?;
                    let ty = if self.eat(Punct::Colon) {
                        let saved = self.expr_stops.len();
                        self.expr_stops.push(Punct::Pipe);
                        let ty = self.ty();
                        self.expr_stops.truncate(saved);
                        Some(ty?)
                    } else {
                        None
                    };
                    params.push(ClosureParam {
                        id: NodeId::DUMMY,
                        span: self.end_span(start),
                        name,
                        ty,
                    });
                    if !self.eat(Punct::Comma) {
                        break;
                    }
                }
                self.expect(Punct::Pipe)?;
            }
            ExprKind::Closure {
                params,
                body: Box::new(self.expr_bp(0, records, casts)?),
            }
        } else if self.eat(Punct::LParen) {
            if self.eat(Punct::RParen) {
                ExprKind::Lit(Lit::Unit)
            } else {
                let mut values = vec![self.nested_expression()?];
                if !self.eat(Punct::Comma) {
                    self.expect(Punct::RParen)?;
                    let mut inner = values.pop().unwrap();
                    inner.span = self.end_span(start);
                    return Ok(inner);
                }
                while !self.at(Punct::RParen) {
                    values.push(self.nested_expression()?);
                    if !self.eat(Punct::Comma) {
                        break;
                    }
                }
                self.expect(Punct::RParen)?;
                ExprKind::Tuple(values)
            }
        } else if self.eat(Punct::LBracket) {
            ExprKind::List(self.arguments(Punct::RBracket)?)
        } else if let TokenKind::Template(parts) = self.kind() {
            let parts = parts.clone();
            self.bump();
            let mut parsed = Vec::new();
            for part in parts {
                parsed.push(match part {
                    TemplateRaw::Str(s) => TemplatePart::Str(s),
                    TemplateRaw::Hole(span) => {
                        let tokens = continuations(lex_range(
                            self.file,
                            self.text,
                            span.start as usize,
                            span.end as usize,
                            self.diags,
                        ));
                        let mut hole = Parser {
                            file: self.file,
                            text: self.text,
                            tokens,
                            pos: 0,
                            last_span: Span::new(self.file, span.start, span.start),
                            expr_stops: Vec::new(),
                            type_args_in_expr: false,
                            uses_boundary: UsesBoundary::Declaration,
                            diags: self.diags,
                        };
                        hole.newlines();
                        let expr = hole.expression(true)?;
                        hole.newlines();
                        if !hole.eof() {
                            return hole.expected("end of template expression");
                        }
                        TemplatePart::Expr(expr)
                    }
                });
            }
            ExprKind::Template(parsed)
        } else if let Some(lit) = self.literal() {
            ExprKind::Lit(lit)
        } else {
            let name = self.ident()?;
            let args = self.expression_type_args();
            ExprKind::Path(Path {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                segments: vec![PathSegment { name, args }],
            })
        };
        Ok(self.make_expr(start, kind))
    }
    pub(super) fn literal(&mut self) -> Option<Lit> {
        let lit = match self.kind() {
            TokenKind::Int(n) => Lit::Int(*n),
            TokenKind::Float(s) => Lit::Float(FloatLit { text: s.clone() }),
            TokenKind::Str(s) => Lit::Str(s.clone()),
            TokenKind::Bytes(b) => Lit::Bytes(b.clone()),
            TokenKind::Keyword("true") => Lit::Bool(true),
            TokenKind::Keyword("false") => Lit::Bool(false),
            _ => return None,
        };
        self.bump();
        Some(lit)
    }
    fn field_initializers(&mut self) -> Parsed<Vec<FieldInit>> {
        self.newlines();
        let mut fields = Vec::new();
        while !self.at(Punct::RBrace) {
            if self.at(Punct::DotDot) {
                self.divergence("D030", self.span());
                self.skip_group_tail(Punct::RBrace)?;
                return Ok(fields);
            }
            let start = self.span();
            let name = self.ident()?;
            let value = if self.eat(Punct::Colon) {
                Some(self.expression(true)?)
            } else {
                None
            };
            fields.push(FieldInit {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                name,
                value,
            });
            self.separator(Punct::RBrace)?;
        }
        self.expect(Punct::RBrace)?;
        Ok(fields)
    }
    fn nested_expression(&mut self) -> Parsed<Expr> {
        let stops = std::mem::take(&mut self.expr_stops);
        let result = self.expression(true);
        self.expr_stops = stops;
        result
    }
    fn arguments(&mut self, close: Punct) -> Parsed<Vec<Expr>> {
        let stops = std::mem::take(&mut self.expr_stops);
        let result = self.argument_contents(close);
        self.expr_stops = stops;
        result
    }
    fn argument_contents(&mut self, close: Punct) -> Parsed<Vec<Expr>> {
        let mut args = vec![];
        while !self.at(close) {
            args.push(self.expression(true)?);
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        self.expect(close)?;
        Ok(args)
    }
    fn expression_end(&self) -> bool {
        matches!(
            self.kind(),
            TokenKind::Newline
                | TokenKind::Eof
                | TokenKind::Punct(
                    Punct::RBrace
                        | Punct::RParen
                        | Punct::RBracket
                        | Punct::Comma
                        | Punct::Semicolon
                )
        )
    }
    fn label(&mut self) -> Parsed<Option<Ident>> {
        if self.eat(Punct::Apostrophe) {
            Ok(Some(self.ident()?))
        } else {
            Ok(None)
        }
    }
    pub(super) fn block(&mut self) -> Parsed<Block> {
        let stops = std::mem::take(&mut self.expr_stops);
        let result = self.block_contents();
        self.expr_stops = stops;
        result
    }
    fn block_contents(&mut self) -> Parsed<Block> {
        let start = self.span();
        self.expect(Punct::LBrace)?;
        self.newlines();
        let mut stmts = vec![];
        while !self.at(Punct::RBrace) {
            let stmt = self.statement()?;
            if self.at(Punct::Semicolon) {
                self.statement_semicolon(&stmt);
            }
            let mutability = match &stmt.kind {
                StmtKind::Let { mutable, ghost, .. } => Some((*mutable, *ghost)),
                _ => None,
            };
            stmts.push(stmt);
            // The worked contract example spells two bindings on one line;
            // keep the AST and canonical spelling as two ordinary let statements.
            // @ref LLP 0001.002#12-tests-contracts-and-examples — paired bindings
            if let Some((mutable, ghost)) = mutability {
                while self.eat(Punct::Comma) {
                    let start = self.span();
                    let mut kind = self.let_binding(mutable)?;
                    if let StmtKind::Let { ghost: flag, .. } = &mut kind {
                        *flag = ghost;
                    }
                    stmts.push(Stmt {
                        id: NodeId::DUMMY,
                        span: self.end_span(start),
                        kind,
                    });
                }
            }
            if !self.at(Punct::RBrace)
                && !matches!(
                    self.kind(),
                    TokenKind::Newline | TokenKind::Punct(Punct::Semicolon)
                )
            {
                return self.expected("newline or `}` after statement");
            }
            self.newlines();
        }
        self.expect(Punct::RBrace)?;
        Ok(Block {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            stmts,
        })
    }
    fn let_binding(&mut self, mutable: bool) -> Parsed<StmtKind> {
        let pat = self.pattern()?;
        let ty = if self.eat(Punct::Colon) {
            Some(self.ty()?)
        } else {
            None
        };
        let init = if !self.at(Punct::Eq)
            && matches!(
                self.kind(),
                TokenKind::Newline | TokenKind::Punct(Punct::Semicolon | Punct::RBrace)
            ) {
            self.divergence("D017", pat.span);
            // The file remains rejected; a unit placeholder preserves later statements for recovery.
            Expr {
                id: NodeId::DUMMY,
                span: pat.span,
                kind: ExprKind::Lit(Lit::Unit),
            }
        } else {
            self.expect(Punct::Eq)?;
            self.expression(true)?
        };
        Ok(StmtKind::Let {
            ghost: false,
            mutable,
            pat,
            ty,
            init,
        })
    }
    fn statement(&mut self) -> Parsed<Stmt> {
        let start = self.span();
        let kind = if self.contextual("ghost")
            && matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(TokenKind::Keyword("let"))
            ) {
            self.bump();
            self.expect_kw("let")?;
            let mut binding = self.let_binding(false)?;
            if let StmtKind::Let { ghost, .. } = &mut binding {
                *ghost = true;
            }
            binding
        } else if self.eat_kw("let") {
            let mutable = self.eat_kw("mut");
            self.let_binding(mutable)?
        } else if self.eat_kw("using") {
            let name = self.ident()?;
            self.expect(Punct::Eq)?;
            StmtKind::Using {
                name,
                init: self.expression(true)?,
            }
        } else if self.eat_kw("region") {
            let name = self.ident()?;
            self.newlines();
            StmtKind::Region {
                name,
                body: self.block()?,
            }
        } else if self.eat_kw("provide") {
            let mut bindings = vec![];
            loop {
                let start = self.span();
                let value = self.expr_bp(0, false, false)?;
                self.expect_kw("as")?;
                let name = self.ident()?;
                bindings.push(ProvideBinding {
                    id: NodeId::DUMMY,
                    span: self.end_span(start),
                    value,
                    name,
                });
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
            self.newlines();
            StmtKind::Provide {
                bindings,
                body: self.block()?,
            }
        } else if self.eat_kw("assert") {
            let cond = self.expression(true)?;
            let message = if self.eat(Punct::Comma) {
                Some(self.expression(true)?)
            } else {
                None
            };
            StmtKind::Assert { cond, message }
        } else {
            let target = self.expression(true)?;
            let op = match self.kind() {
                TokenKind::Punct(Punct::Eq) => Some(None),
                TokenKind::Punct(Punct::PlusEq) => Some(Some(BinOp::Add)),
                TokenKind::Punct(Punct::MinusEq) => Some(Some(BinOp::Sub)),
                TokenKind::Punct(Punct::StarEq) => Some(Some(BinOp::Mul)),
                TokenKind::Punct(Punct::SlashEq) => Some(Some(BinOp::Div)),
                TokenKind::Punct(Punct::PercentEq) => Some(Some(BinOp::Rem)),
                _ => None,
            };
            if let Some(op) = op {
                self.bump();
                StmtKind::Assign {
                    target,
                    op,
                    value: self.expression(true)?,
                }
            } else {
                StmtKind::Expr(target)
            }
        };
        Ok(Stmt {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            kind,
        })
    }
}

fn record_path(expr: &Expr) -> Option<Path> {
    match &expr.kind {
        ExprKind::Path(p) => Some(p.clone()),
        ExprKind::Field { base, name } => {
            let mut path = record_path(base)?;
            path.segments.push(PathSegment {
                name: name.clone(),
                args: vec![],
            });
            path.span = expr.span;
            Some(path)
        }
        _ => None,
    }
}

pub(super) fn binary(token: &TokenKind) -> Option<BinOp> {
    use Punct::*;
    Some(match token {
        TokenKind::Punct(p) => match p {
            Plus => BinOp::Add,
            Minus => BinOp::Sub,
            Star => BinOp::Mul,
            Slash => BinOp::Div,
            Percent => BinOp::Rem,
            EqEq => BinOp::Eq,
            Ne => BinOp::Ne,
            Lt => BinOp::Lt,
            Le => BinOp::Le,
            Gt => BinOp::Gt,
            Ge => BinOp::Ge,
            AmpAmp => BinOp::And,
            PipePipe => BinOp::Or,
            Amp => BinOp::BitAnd,
            Pipe => BinOp::BitOr,
            Caret => BinOp::BitXor,
            Shl => BinOp::Shl,
            Shr => BinOp::Shr,
            _ => return None,
        },
        _ => return None,
    })
}
