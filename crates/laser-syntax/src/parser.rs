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

pub(crate) struct Parser<'a> {
    pub(crate) src: &'a str,
    pub(crate) tokens: Vec<Token>,
    pub(crate) pos: usize,
    pub(crate) events: Vec<CstEvent>,
    pub(crate) errors: Vec<SyntaxError>,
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

    pub(crate) fn peek(&mut self) -> TokenKind {
        self.skip_trivia();
        self.tokens[self.pos].kind
    }

    pub(crate) fn peek_span(&mut self) -> Span {
        self.skip_trivia();
        self.tokens[self.pos].span
    }

    pub(crate) fn peek_text(&mut self) -> &'a str {
        self.skip_trivia();
        self.tokens[self.pos].text(self.src)
    }

    pub(crate) fn peek_nth(&self, n: usize) -> TokenKind {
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

    pub(crate) fn has_newline_before_next(&self) -> bool {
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

    pub(crate) fn bump(&mut self) -> Token {
        self.skip_trivia();
        let tok = self.tokens[self.pos];
        if tok.kind != TokenKind::Eof {
            self.pos += 1;
        }
        tok
    }

    pub(crate) fn eat(&mut self, kind: TokenKind) -> Option<Token> {
        if self.peek() == kind {
            Some(self.bump())
        } else {
            None
        }
    }

    pub(crate) fn expect(&mut self, kind: TokenKind, msg: &str) -> Option<Token> {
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
    pub(crate) fn is_ident_like(k: TokenKind) -> bool {
        matches!(
            k,
            TokenKind::Ident
                | TokenKind::KwSlab
                | TokenKind::KwReprC
                | TokenKind::KwRecord
                | TokenKind::KwSum
        )
    }

    pub(crate) fn expect_ident(&mut self, what: &str) -> (String, Span) {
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

    pub(crate) fn error(&mut self, code: &'static str, span: Span, message: String, hint: Option<String>) {
        self.errors.push(SyntaxError {
            code,
            span,
            message,
            hint,
        });
    }

    pub(crate) fn mark(&mut self) -> u32 {
        self.skip_trivia();
        self.pos as u32
    }

    pub(crate) fn finish(&mut self, kind: SyntaxKind, start_tok: u32) {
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
            TokenKind::KwConst => {
                let c = self.parse_const_decl(attrs, is_pub, start);
                self.finish(SyntaxKind::ConstDecl, m);
                Item::Const(c)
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

    // @ref LLP 0041#exact3-correctness-reports — commas are optional in
    // these two lists. A keyword must advance even if recovery finds no
    // punctuation or type. The caller already excluded the closing brace.
    fn member_name(&mut self, what: &str) -> (String, Span) {
        let pos = self.pos;
        let name = self.expect_ident(what);
        if self.pos == pos {
            self.bump();
        }
        name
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
                let (fname, fspan) = self.member_name("field name");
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
                let (vname, vspan) = self.member_name("variant name");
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

    fn parse_const_decl(&mut self, attrs: Vec<Attr>, is_pub: bool, start: Span) -> ConstDecl {
        self.bump(); // const
        let (name, _) = self.expect_ident("constant name");
        self.expect(TokenKind::Colon, "expected `:` after constant name");
        let ty = self.parse_type_expr();
        self.expect(TokenKind::Eq, "expected `=` in constant declaration");
        let value = self.parse_expr();
        let end = value.span();
        ConstDecl {
            attrs,
            is_pub,
            name,
            ty,
            value,
            span: start.merge(end),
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
        let mut validated = Vec::new();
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
                    "validated" => {
                        self.bump();
                        self.bump();
                        validated.push(self.parse_expr());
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
            validated,
            requires,
            ensures,
            header_span,
            body,
            span: start.merge(end),
        }
    }

    pub(crate) fn parse_type_expr(&mut self) -> TypeExpr {
        if self.peek() == TokenKind::IntLit {
            let t = self.bump();
            let raw = t.text(self.src).replace('_', "");
            let val = if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
                u32::from_str_radix(hex, 16).unwrap_or(0)
            } else {
                raw.parse::<u32>().unwrap_or(0)
            };
            return TypeExpr::IntLit { val, span: t.span };
        }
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

}
