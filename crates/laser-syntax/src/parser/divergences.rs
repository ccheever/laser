//! Targeted recovery for Rust spellings; every recovered spelling remains an error.
//! @ref LLP 0001.002#2-lexical-structure — the divergence ledger is not alternate syntax

use super::*;
use laser_core::divergence::LEDGER;

impl Parser<'_> {
    pub(super) fn rust_word(&self, word: &str) -> bool {
        matches!(self.kind(), TokenKind::Ident(s) if s == word)
    }

    pub(super) fn divergence(&mut self, id: &'static str, span: Span) {
        let entry = LEDGER
            .iter()
            .find(|d| d.id == id)
            .expect("known divergence");
        self.diags.push(
            Diagnostic::error(
                "E_UNEXPECTED_TOKEN",
                span,
                format!(
                    "Rust `{}` is not Laser syntax; use {} ({})",
                    entry.rust, entry.laser, entry.reason
                ),
            )
            .with_divergence(id)
            .needs_intent("choose the Laser form named by this divergence"),
        );
    }

    pub(super) fn statement_semicolon(&mut self, stmt: &Stmt) {
        let StmtKind::Expr(e) = &stmt.kind else {
            return;
        };
        let id = if matches!(e.kind, ExprKind::Return(None)) {
            "D018"
        } else if !matches!(
            e.kind,
            ExprKind::Return(_) | ExprKind::Break { .. } | ExprKind::Continue { .. }
        ) && self.tokens[self.pos + 1..]
            .iter()
            .find(|t| t.kind != TokenKind::Newline)
            .is_some_and(|t| t.kind == TokenKind::Punct(Punct::RBrace))
        {
            "D007"
        } else {
            return;
        };
        let span = self.span();
        if let Some(d) = self
            .diags
            .items
            .iter_mut()
            .find(|d| d.span == span && d.divergence == Some("D001"))
        {
            let entry = LEDGER.iter().find(|d| d.id == id).unwrap();
            d.divergence = Some(id);
            d.message = format!("Laser has no `;`; use {} ({})", entry.laser, entry.reason);
        }
    }

    pub(super) fn skip_group_tail(&mut self, close: Punct) -> Parsed<()> {
        let mut closes = vec![close];
        while let Some(expected) = closes.last().copied() {
            if self.eof() {
                return self.expected(expected.as_str());
            }
            if self.at(expected) {
                self.bump();
                closes.pop();
                continue;
            }
            match self.kind() {
                TokenKind::Punct(Punct::LParen) => closes.push(Punct::RParen),
                TokenKind::Punct(Punct::LBracket) => closes.push(Punct::RBracket),
                TokenKind::Punct(Punct::LBrace) => closes.push(Punct::RBrace),
                _ => (),
            }
            self.bump();
        }
        Ok(())
    }

    pub(super) fn rust_lifetime(&mut self) -> Parsed<()> {
        let start = self.bump().span;
        let name = self.ident()?;
        self.divergence("D012", start.to(name.span));
        Ok(())
    }

    pub(super) fn rust_visibility(&mut self) -> Parsed<()> {
        if self.at(Punct::LParen) {
            self.divergence("D009", self.span());
            self.bump();
            while !self.at(Punct::RParen) {
                if self.eof()
                    || matches!(
                        self.kind(),
                        TokenKind::Newline | TokenKind::Punct(Punct::LBrace | Punct::RBrace)
                    )
                {
                    return self.expected("`)` after visibility");
                }
                self.bump();
            }
            self.bump();
        }
        Ok(())
    }

    pub(super) fn rust_import(&mut self) -> Parsed<ImportDecl> {
        self.divergence("D006", self.span());
        self.bump();
        let mut module = vec![self.ident()?];
        loop {
            if self.eat_kw("as") {
                return Ok(ImportDecl {
                    module,
                    kind: ImportKind::Alias(self.ident()?),
                });
            }
            if !self.eat(Punct::ColonColon) && !self.eat(Punct::Dot) {
                if module.len() == 1 {
                    // There is no containing module to preserve in a named import.
                    return Err(());
                }
                let name = module.pop().unwrap();
                return Ok(ImportDecl {
                    module,
                    kind: ImportKind::Names(vec![name]),
                });
            }
            if self.eat(Punct::LBrace) {
                self.newlines();
                let mut names = Vec::new();
                while !self.at(Punct::RBrace) {
                    names.push(self.ident()?);
                    self.separator(Punct::RBrace)?;
                }
                self.bump();
                return Ok(ImportDecl {
                    module,
                    kind: ImportKind::Names(names),
                });
            }
            module.push(self.ident()?);
        }
    }

    pub(super) fn rust_where_bounds(&self) -> bool {
        let mut following = self.tokens[self.pos + 1..]
            .iter()
            .filter(|t| t.kind != TokenKind::Newline);
        self.kw("where")
            && matches!(
                following.next().map(|t| &t.kind),
                Some(TokenKind::Ident(_) | TokenKind::Keyword("Self"))
            )
            && matches!(
                following.next().map(|t| &t.kind),
                Some(TokenKind::Punct(Punct::Colon))
            )
    }

    pub(super) fn rust_where_clause(&mut self, generics: &mut [GenericParam]) -> Parsed<()> {
        if !self.kw("where") {
            return Ok(());
        }
        self.divergence("D019", self.span());
        self.bump();
        self.newlines();
        loop {
            let name = self.ident()?;
            self.expect(Punct::Colon)?;
            let mut bounds = vec![self.path()?];
            while self.eat(Punct::Plus) {
                bounds.push(self.path()?);
            }
            if let Some(param) = generics.iter_mut().find(|p| p.name.name == name.name) {
                param.bounds.extend(bounds);
            }
            if !self.eat(Punct::Comma) {
                break;
            }
            self.newlines();
            if self.at(Punct::LBrace) || self.at(Punct::LParen) || self.kw("todo") || self.eof() {
                break;
            }
        }
        self.signature_lines();
        Ok(())
    }
}
