//! Recursive-descent LL(1) parser + lossless CST event recorder for Laser v2 Beam.
//!
//! Recovers on syntax errors into `Item::Error`, `Stmt::Error`, and `Expr::Hole` nodes
//! so every parse reports ALL syntax errors in one pass and keeps partial edits queryable.
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — Beam grammar
//! @ref LLP 0013.007#1-hazelnut-omar-et-al-popl-2017--queryable-incomplete-programs — total parse holes

use crate::ast::*;
use crate::lexer::{lex, Span, Token, TokenKind};

pub struct ParseOutput {
    pub ast: FileAst,
    pub cst: Cst,
    pub errors: Vec<SyntaxError>,
}

pub fn parse(src: &str) -> ParseOutput {
    let tokens = lex(src);
    let mut p = Parser::new(src, tokens);
    let ast = p.parse_file();
    ParseOutput {
        ast,
        cst: Cst {
            tokens: p.tokens,
            events: p.events,
        },
        errors: p.errors,
    }
}

struct Parser<'a> {
    src: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    events: Vec<CstEvent>,
    errors: Vec<SyntaxError>,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, tokens: Vec<Token>) -> Self {
        Self {
            src,
            tokens,
            pos: 0,
            events: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn skip_trivia(&mut self) {
        while self.pos < self.tokens.len() && self.tokens[self.pos].kind.is_trivia() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> TokenKind {
        self.skip_trivia();
        self.tokens[self.pos].kind
    }

    fn peek_span(&mut self) -> Span {
        self.skip_trivia();
        self.tokens[self.pos].span
    }

    fn peek_text(&mut self) -> &'a str {
        self.skip_trivia();
        self.tokens[self.pos].text(self.src)
    }

    fn peek_nth(&self, n: usize) -> TokenKind {
        let mut idx = self.pos;
        let mut seen = 0usize;
        while idx < self.tokens.len() {
            let k = self.tokens[idx].kind;
            if !k.is_trivia() {
                if seen == n {
                    return k;
                }
                seen += 1;
            }
            idx += 1;
        }
        TokenKind::Eof
    }

    fn has_newline_before_next(&self) -> bool {
        let mut idx = self.pos;
        while idx < self.tokens.len() {
            match self.tokens[idx].kind {
                TokenKind::Newline => return true,
                TokenKind::Whitespace | TokenKind::Comment => idx += 1,
                _ => return false,
            }
        }
        true
    }

    fn bump(&mut self) -> Token {
        self.skip_trivia();
        let tok = self.tokens[self.pos];
        if tok.kind != TokenKind::Eof {
            self.pos += 1;
        }
        tok
    }

    fn eat(&mut self, kind: TokenKind) -> Option<Token> {
        if self.peek() == kind {
            Some(self.bump())
        } else {
            None
        }
    }

    fn expect(&mut self, kind: TokenKind, msg: &str) -> Option<Token> {
        if self.peek() == kind {
            Some(self.bump())
        } else {
            let span = self.peek_span();
            let got = self.peek_text().to_string();
            self.error("LSR0001", span, format!("{msg}; found `{got}`"), None);
            None
        }
    }

    /// Contextual keywords (`slab`, `repr_c`, `record`, `sum`) are also legal identifier names
    /// when appearing as parameter/local/field names or variable expressions (`in slab: SlabView[...]`).
    fn is_ident_like(k: TokenKind) -> bool {
        matches!(
            k,
            TokenKind::Ident
                | TokenKind::KwSlab
                | TokenKind::KwReprC
                | TokenKind::KwRecord
                | TokenKind::KwSum
        )
    }

    fn expect_ident(&mut self, what: &str) -> (String, Span) {
        if Self::is_ident_like(self.peek()) {
            let t = self.bump();
            (t.text(self.src).to_string(), t.span)
        } else {
            let span = self.peek_span();
            let got = self.peek_text().to_string();
            self.error("LSR0002", span, format!("expected {what}; found `{got}`"), None);
            ("_".to_string(), span)
        }
    }

    fn error(&mut self, code: &'static str, span: Span, message: String, hint: Option<String>) {
        self.errors.push(SyntaxError {
            code,
            span,
            message,
            hint,
        });
    }

    fn mark(&mut self) -> u32 {
        self.skip_trivia();
        self.pos as u32
    }

    fn finish(&mut self, kind: SyntaxKind, start_tok: u32) {
        let end_tok = self.pos as u32;
        self.events.push(CstEvent {
            kind,
            start_tok,
            end_tok,
        });
    }

    fn parse_file(&mut self) -> FileAst {
        let m = self.mark();
        let mut items = Vec::new();
        while self.peek() != TokenKind::Eof {
            let before = self.pos;
            items.push(self.parse_item());
            if self.pos == before {
                // Guarantee forward progress on any unconsumed unexpected token.
                let t = self.bump();
                items.push(Item::Error(t.span));
            }
        }
        self.finish(SyntaxKind::File, m);
        FileAst { items }
    }

    fn parse_attrs(&mut self) -> Vec<Attr> {
        let mut attrs = Vec::new();
        while self.peek() == TokenKind::At {
            let am = self.mark();
            let at = self.bump();
            let (name, nspan) = self.expect_ident("attribute name");
            let mut end = nspan;
            let arg = if self.eat(TokenKind::LParen).is_some() {
                let mut parts = String::new();
                while !matches!(self.peek(), TokenKind::RParen | TokenKind::Eof) {
                    let t = self.bump();
                    parts.push_str(t.text(self.src));
                }
                if let Some(rp) = self.eat(TokenKind::RParen) {
                    end = rp.span;
                }
                Some(parts)
            } else {
                None
            };
            self.finish(SyntaxKind::Attr, am);
            attrs.push(Attr {
                name,
                arg,
                span: at.span.merge(end),
            });
        }
        attrs
    }

    fn parse_item(&mut self) -> Item {
        let m = self.mark();
        let start = self.peek_span();
        if self.peek() == TokenKind::KwUse {
            let u = self.parse_use_decl();
            self.finish(SyntaxKind::UseDecl, m);
            return Item::Use(u);
        }
        let attrs = self.parse_attrs();
        let is_pub = self.eat(TokenKind::KwPub).is_some();
        match self.peek() {
            TokenKind::KwRecord => {
                let r = self.parse_record_decl(attrs, is_pub, RecordKind::Record, start);
                self.finish(SyntaxKind::RecordDecl, m);
                Item::Record(r)
            }
            TokenKind::KwSlab => {
                let r = self.parse_record_decl(attrs, is_pub, RecordKind::Slab, start);
                self.finish(SyntaxKind::RecordDecl, m);
                Item::Record(r)
            }
            TokenKind::KwReprC => {
                let r = self.parse_record_decl(attrs, is_pub, RecordKind::ReprC, start);
                self.finish(SyntaxKind::RecordDecl, m);
                Item::Record(r)
            }
            TokenKind::KwSum => {
                let s = self.parse_sum_decl(attrs, is_pub, start);
                self.finish(SyntaxKind::SumDecl, m);
                Item::Sum(s)
            }
            TokenKind::KwType => {
                let t = self.parse_type_alias(attrs, is_pub, start);
                self.finish(SyntaxKind::TypeAliasDecl, m);
                Item::TypeAlias(t)
            }
            TokenKind::KwExtern => {
                let e = self.parse_extern_decl(attrs, is_pub, start);
                self.finish(SyntaxKind::ExternDecl, m);
                Item::Extern(e)
            }
            TokenKind::KwFn => {
                let f = self.parse_fn_decl(attrs, is_pub, start);
                self.finish(SyntaxKind::FnDecl, m);
                Item::Fn(f)
            }
            _ => {
                let tok = self.bump();
                self.error(
                    "LSR0003",
                    tok.span,
                    format!("expected top-level item; found `{}`", tok.text(self.src)),
                    Some("Valid top-level items: use, record, slab, repr_c, sum, type, extern, fn".into()),
                );
                self.finish(SyntaxKind::ErrorNode, m);
                Item::Error(start.merge(tok.span))
            }
        }
    }

    fn parse_use_decl(&mut self) -> UseDecl {
        let kw = self.bump();
        let mut path = Vec::new();
        let mut symbols = Vec::new();
        let (first, mut end) = self.expect_ident("module path");
        path.push(first);
        while self.eat(TokenKind::Dot).is_some() {
            if self.eat(TokenKind::LBrace).is_some() {
                while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
                    if self.peek() == TokenKind::Star {
                        let st = self.bump();
                        self.error(
                            "LSR0004",
                            st.span,
                            "wildcard imports (`*`) are forbidden in Laser v2".into(),
                            Some("List imported symbols explicitly: `use mod.{A, B}`".into()),
                        );
                    } else {
                        let (sym, _) = self.expect_ident("imported symbol");
                        symbols.push(sym);
                    }
                    if self.eat(TokenKind::Comma).is_none() {
                        break;
                    }
                }
                if let Some(rb) = self.expect(TokenKind::RBrace, "expected `}` to close import list") {
                    end = rb.span;
                }
                break;
            } else if self.peek() == TokenKind::Star {
                let st = self.bump();
                self.error(
                    "LSR0004",
                    st.span,
                    "wildcard imports (`*`) are forbidden in Laser v2".into(),
                    Some("List imported symbols explicitly: `use mod.{A, B}`".into()),
                );
                end = st.span;
                break;
            } else {
                let (seg, sspan) = self.expect_ident("module segment");
                path.push(seg);
                end = sspan;
            }
        }
        UseDecl {
            path,
            symbols,
            span: kw.span.merge(end),
        }
    }

    fn parse_generic_params(&mut self) -> Vec<GenericParam> {
        let mut params = Vec::new();
        if self.eat(TokenKind::LBracket).is_none() {
            return params;
        }
        while !matches!(self.peek(), TokenKind::RBracket | TokenKind::Eof) {
            let (name, nspan) = self.expect_ident("generic parameter");
            let (value_ty, end) = if self.eat(TokenKind::Colon).is_some() {
                let ty = self.parse_type_expr();
                let sp = ty.span();
                (Some(ty), sp)
            } else {
                (None, nspan)
            };
            params.push(GenericParam {
                name,
                value_ty,
                span: nspan.merge(end),
            });
            if self.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenKind::RBracket, "expected `]` after generic parameters");
        params
    }

    fn parse_record_decl(
        &mut self,
        attrs: Vec<Attr>,
        is_pub: bool,
        kind: RecordKind,
        start: Span,
    ) -> RecordDecl {
        self.bump(); // record | slab | repr_c
        let (name, _) = self.expect_ident("record name");
        let type_params = self.parse_generic_params();
        let mut fields = Vec::new();
        let mut end = self.peek_span();
        if self.expect(TokenKind::LBrace, "expected `{` for record fields").is_some() {
            while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
                let (fname, fspan) = self.expect_ident("field name");
                self.expect(TokenKind::Colon, "expected `:` after field name");
                let ty = self.parse_type_expr();
                let sp = fspan.merge(ty.span());
                fields.push(FieldDecl {
                    name: fname,
                    ty,
                    span: sp,
                });
                let _ = self.eat(TokenKind::Comma);
            }
            if let Some(rb) = self.expect(TokenKind::RBrace, "expected `}` after record fields") {
                end = rb.span;
            }
        }
        RecordDecl {
            attrs,
            is_pub,
            kind,
            name,
            type_params,
            fields,
            span: start.merge(end),
        }
    }

    fn parse_sum_decl(&mut self, attrs: Vec<Attr>, is_pub: bool, start: Span) -> SumDecl {
        self.bump(); // sum
        let (name, _) = self.expect_ident("sum type name");
        let type_params = self.parse_generic_params();
        let mut variants = Vec::new();
        let mut end = self.peek_span();
        if self.expect(TokenKind::LBrace, "expected `{` for sum variants").is_some() {
            while !matches!(self.peek(), TokenKind::RBrace | TokenKind::Eof) {
                let (vname, vspan) = self.expect_ident("variant name");
                let mut fields = Vec::new();
                let mut vend = vspan;
                if self.eat(TokenKind::LParen).is_some() {
                    while !matches!(self.peek(), TokenKind::RParen | TokenKind::Eof) {
                        let (fname, fspan) = self.expect_ident("variant field name");
                        self.expect(TokenKind::Colon, "expected `:` after variant field name");
                        let ty = self.parse_type_expr();
                        let sp = fspan.merge(ty.span());
                        fields.push(FieldDecl {
                            name: fname,
                            ty,
                            span: sp,
                        });
                        if self.eat(TokenKind::Comma).is_none() {
                            break;
                        }
                    }
                    if let Some(rp) = self.expect(TokenKind::RParen, "expected `)` after variant fields") {
                        vend = rp.span;
                    }
                }
                variants.push(VariantDecl {
                    name: vname,
                    fields,
                    span: vspan.merge(vend),
                });
                let _ = self.eat(TokenKind::Comma);
            }
            if let Some(rb) = self.expect(TokenKind::RBrace, "expected `}` after sum variants") {
                end = rb.span;
            }
        }
        SumDecl {
            attrs,
            is_pub,
            name,
            type_params,
            variants,
            span: start.merge(end),
        }
    }

    fn parse_type_alias(&mut self, attrs: Vec<Attr>, is_pub: bool, start: Span) -> TypeAliasDecl {
        self.bump(); // type
        let (name, _) = self.expect_ident("type alias name");
        self.expect(TokenKind::Eq, "expected `=` in type alias");
        if self.eat(TokenKind::KwFn).is_some() {
            let params = self.parse_param_list();
            let ret_ty = if self.eat(TokenKind::Arrow).is_some() {
                Some(self.parse_type_expr())
            } else {
                None
            };
            let mut facets = Vec::new();
            if self.peek() == TokenKind::Ident && self.peek_text() == "facets" && self.peek_nth(1) == TokenKind::Colon {
                self.bump();
                self.bump();
                facets = self.parse_facet_list();
            }
            let end = self.tokens[self.pos.saturating_sub(1)].span;
            TypeAliasDecl {
                attrs,
                is_pub,
                name,
                params,
                ret_ty,
                facets,
                target_ty: None,
                span: start.merge(end),
            }
        } else {
            let ty = self.parse_type_expr();
            let end = ty.span();
            TypeAliasDecl {
                attrs,
                is_pub,
                name,
                params: Vec::new(),
                ret_ty: None,
                facets: Vec::new(),
                target_ty: Some(ty),
                span: start.merge(end),
            }
        }
    }

    fn parse_extern_decl(&mut self, attrs: Vec<Attr>, is_pub: bool, start: Span) -> ExternDecl {
        self.bump(); // extern
        let (name, _) = self.expect_ident("extern symbol name");
        self.expect(TokenKind::Colon, "expected `:` in extern declaration");
        let ty = self.parse_type_expr();
        let end = ty.span();
        ExternDecl {
            attrs,
            is_pub,
            name,
            ty,
            span: start.merge(end),
        }
    }

    fn parse_param_list(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        if self.expect(TokenKind::LParen, "expected `(` for parameter list").is_none() {
            return params;
        }
        while !matches!(self.peek(), TokenKind::RParen | TokenKind::Eof) {
            let pstart = self.peek_span();
            let is_project = self.eat(TokenKind::KwProject).is_some();
            let mode = match self.peek() {
                TokenKind::KwIn => {
                    self.bump();
                    ParamMode::In
                }
                TokenKind::KwOut => {
                    self.bump();
                    ParamMode::Out
                }
                TokenKind::KwInOut => {
                    self.bump();
                    ParamMode::InOut
                }
                TokenKind::KwMove => {
                    self.bump();
                    ParamMode::Move
                }
                _ => ParamMode::In,
            };
            let (name, _) = self.expect_ident("parameter name");
            self.expect(TokenKind::Colon, "expected `:` after parameter name");
            let ty = self.parse_type_expr();
            let sp = pstart.merge(ty.span());
            params.push(Param {
                is_project,
                mode,
                name,
                ty,
                span: sp,
            });
            if self.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenKind::RParen, "expected `)` after parameter list");
        params
    }

    fn parse_facet_list(&mut self) -> Vec<FacetItem> {
        let mut items = Vec::new();
        loop {
            let (name, nspan) = if self.peek() == TokenKind::KwFail {
                let t = self.bump();
                ("fail".to_string(), t.span)
            } else if self.peek() == TokenKind::Ident {
                let t = self.bump();
                (t.text(self.src).to_string(), t.span)
            } else {
                break;
            };
            let (arg, end) = if self.eat(TokenKind::LBracket).is_some() {
                let ty = self.parse_type_expr();
                let rp = self.expect(TokenKind::RBracket, "expected `]` after facet argument");
                (Some(ty), rp.map(|t| t.span).unwrap_or(nspan))
            } else {
                (None, nspan)
            };
            items.push(FacetItem {
                name,
                arg,
                span: nspan.merge(end),
            });
            if self.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        items
    }

    fn parse_fn_decl(&mut self, attrs: Vec<Attr>, is_pub: bool, start: Span) -> FnDecl {
        let fn_kw = self.bump(); // fn
        let (name, _) = self.expect_ident("function name");
        let generic_params = self.parse_generic_params();
        let params = self.parse_param_list();
        let ret_ty = if self.eat(TokenKind::Arrow).is_some() {
            Some(self.parse_type_expr())
        } else {
            None
        };

        let mut facets = Vec::new();
        let mut certify = Vec::new();
        let mut requires = Vec::new();
        let mut ensures = Vec::new();

        // Parse spec-first header clauses strictly above `{` body!
        loop {
            if self.peek() == TokenKind::Ident && self.peek_nth(1) == TokenKind::Colon {
                match self.peek_text() {
                    "facets" => {
                        self.bump();
                        self.bump();
                        facets.extend(self.parse_facet_list());
                    }
                    "certify" => {
                        self.bump();
                        self.bump();
                        loop {
                            let (c, _) = self.expect_ident("certify facet");
                            certify.push(c);
                            if self.eat(TokenKind::Comma).is_none() {
                                break;
                            }
                        }
                    }
                    "requires" => {
                        self.bump();
                        self.bump();
                        requires.push(self.parse_expr());
                    }
                    "ensures" => {
                        self.bump();
                        self.bump();
                        ensures.push(self.parse_expr());
                    }
                    _ => break,
                }
            } else {
                break;
            }
        }

        let header_end = self.peek_span().start;
        let header_span = fn_kw.span.merge(Span::new(header_end, header_end));
        let body = self.parse_block();
        let end = body.span;
        FnDecl {
            attrs,
            is_pub,
            name,
            generic_params,
            params,
            ret_ty,
            facets,
            certify,
            requires,
            ensures,
            header_span,
            body,
            span: start.merge(end),
        }
    }

    fn parse_type_expr(&mut self) -> TypeExpr {
        if self.peek() != TokenKind::Ident {
            let sp = self.peek_span();
            let got = self.peek_text().to_string();
            self.error("LSR0005", sp, format!("expected type; found `{got}`"), None);
            return TypeExpr::Error(sp);
        }
        let t = self.bump();
        let name = t.text(self.src).to_string();
        let mut end = t.span;
        let mut args = Vec::new();
        if self.eat(TokenKind::LBracket).is_some() {
            while !matches!(self.peek(), TokenKind::RBracket | TokenKind::Eof) {
                args.push(self.parse_type_expr());
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
            }
            if let Some(rb) = self.expect(TokenKind::RBracket, "expected `]` after type arguments") {
                end = rb.span;
            }
        }
        let base = TypeExpr::Named {
            name,
            args,
            span: t.span.merge(end),
        };
        // Optional Flux-style inline refinement: `u32{v: v < n}`
        if self.peek() == TokenKind::LBrace && !self.has_newline_before_next() && self.peek_nth(2) == TokenKind::Colon {
            self.bump(); // `{`
            let (binder, _) = self.expect_ident("refinement binder");
            self.expect(TokenKind::Colon, "expected `:` in refinement type");
            let pred = self.parse_expr();
            let rb = self.expect(TokenKind::RBrace, "expected `}` after refinement predicate");
            let rspan = base.span().merge(rb.map(|x| x.span).unwrap_or(pred.span()));
            return TypeExpr::Refined {
                base: Box::new(base),
                binder,
                pred: Box::new(pred),
                span: rspan,
            };
        }
        base
    }

    fn parse_block(&mut self) -> Block {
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
        match self.peek() {
            TokenKind::KwTrue => Pattern::Bool(true, self.bump().span),
            TokenKind::KwFalse => Pattern::Bool(false, self.bump().span),
            TokenKind::IntLit => {
                let t = self.bump();
                let v = parse_int_literal(t.text(self.src)).unwrap_or(0);
                Pattern::Int(v, t.span)
            }
            TokenKind::Ident if self.peek_text() == "_" => Pattern::Wildcard(self.bump().span),
            TokenKind::Ident => {
                let t1 = self.bump();
                let enum_name = t1.text(self.src).to_string();
                let mut end = t1.span;
                let variant = if self.eat(TokenKind::Dot).is_some() {
                    let (v, vsp) = self.expect_ident("variant name");
                    end = vsp;
                    v
                } else {
                    String::new()
                };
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
                    enum_name,
                    variant,
                    bindings,
                    span: t1.span.merge(end),
                }
            }
            _ => {
                let sp = self.peek_span();
                self.error("LSR0006", sp, "expected pattern".into(), None);
                Pattern::Wildcard(sp)
            }
        }
    }

    fn parse_expr(&mut self) -> Expr {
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
            TokenKind::FloatLit => {
                let t = self.bump();
                let clean: String = t.text(self.src).chars().filter(|&c| c != '_').collect();
                let v = clean.parse::<f64>().unwrap_or(0.0);
                Expr::Float(v, t.span)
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
        Pattern::Wildcard(s) | Pattern::Variant { span: s, .. } | Pattern::Int(_, s) | Pattern::Bool(_, s) => *s,
    }
}

fn parse_int_literal(text: &str) -> Option<i128> {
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
