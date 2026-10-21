//! Declaration-only selections. Expressions never participate in generation.
//! @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — computed shapes are handwritten

use super::*;

impl Parser<'_> {
    pub(super) fn shape_suffix(&self) -> Option<bool> {
        if !self.at(Punct::Dot) {
            return None;
        }
        match self.tokens.get(self.pos + 1).map(|t| &t.kind) {
            Some(TokenKind::Punct(Punct::LBrace)) => Some(false),
            Some(TokenKind::Ident(name)) if name == "patch" => {
                let next = self.tokens[self.pos + 2..]
                    .iter()
                    .find(|t| t.kind != TokenKind::Newline);
                next.filter(|t| t.kind == TokenKind::Punct(Punct::LBrace))
                    .map(|_| true)
            }
            _ => None,
        }
    }

    pub(super) fn shape_fields(&mut self, patch: bool) -> Parsed<Vec<ShapeField>> {
        self.newlines();
        self.expect(Punct::LBrace)?;
        self.newlines();
        let mut fields = Vec::new();
        while !self.at(Punct::RBrace) {
            let start = self.span();
            let name = self.ident()?;
            let target = if !patch && self.eat(Punct::Colon) {
                Some(self.ident()?)
            } else {
                None
            };
            fields.push(ShapeField {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                name,
                target,
            });
            if !matches!(
                self.kind(),
                TokenKind::Newline | TokenKind::Punct(Punct::Comma | Punct::RBrace)
            ) {
                self.diags.push(
                    Diagnostic::error(
                        "E_UNEXPECTED_TOKEN",
                        self.span(),
                        "a shape selects fields; a computed shape is a hand-written record",
                    )
                    .needs_intent("a computed shape is a hand-written record"),
                );
                return Err(());
            }
            self.separator(Punct::RBrace)?;
        }
        self.expect(Punct::RBrace)?;
        Ok(fields)
    }
}
