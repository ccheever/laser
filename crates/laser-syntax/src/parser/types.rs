use super::*;

impl Parser<'_> {
    pub(super) fn generics(&mut self) -> Parsed<Vec<GenericParam>> {
        let mut params = Vec::new();
        if !self.eat(Punct::Lt) {
            return Ok(params);
        }
        self.newlines();
        while !self.type_close() {
            let start = self.span();
            let name = self.ident()?;
            let mut bounds = Vec::new();
            if self.eat(Punct::Colon) {
                loop {
                    bounds.push(self.path()?);
                    if !self.eat(Punct::Plus) {
                        break;
                    }
                }
            }
            params.push(GenericParam {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                name,
                bounds,
            });
            self.newlines();
            if !self.eat(Punct::Comma) {
                break;
            }
            self.newlines();
        }
        self.close_type()?;
        Ok(params)
    }
    fn type_close(&self) -> bool {
        self.at(Punct::Gt) || self.at(Punct::Shr) || self.at(Punct::Ge)
    }
    fn close_type(&mut self) -> Parsed<()> {
        // Nested generic closers share a lexer token with shifts; split only in a type context.
        let replacement = if self.at(Punct::Shr) {
            Some(Punct::Gt)
        } else if self.at(Punct::Ge) {
            Some(Punct::Eq)
        } else {
            None
        };
        if let Some(p) = replacement {
            self.last_span = Span::new(self.file, self.span().start, self.span().start + 1);
            self.tokens[self.pos].kind = TokenKind::Punct(p);
            self.tokens[self.pos].span.start += 1;
            Ok(())
        } else {
            self.expect(Punct::Gt)
        }
    }
    pub(super) fn type_args(&mut self) -> Parsed<Vec<Type>> {
        if !self.eat(Punct::Lt) {
            return Ok(vec![]);
        }
        self.newlines();
        let mut args = vec![];
        while !self.type_close() {
            let saved = self.expr_stops.len();
            self.expr_stops.extend([Punct::Gt, Punct::Shr, Punct::Ge]);
            let arg = self.ty();
            self.expr_stops.truncate(saved);
            args.push(arg?);
            self.newlines();
            if !self.eat(Punct::Comma) {
                break;
            }
            self.newlines();
        }
        self.close_type()?;
        Ok(args)
    }
    pub(super) fn path(&mut self) -> Parsed<Path> {
        let start = self.span();
        let mut segments = vec![];
        loop {
            let name = self.ident()?;
            let args = self.type_args()?;
            segments.push(PathSegment { name, args });
            if !self.eat(Punct::Dot) && !self.eat(Punct::ColonColon) {
                break;
            }
        }
        Ok(Path {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            segments,
        })
    }
    pub(super) fn ty(&mut self) -> Parsed<Type> {
        self.type_with_effects(true)
    }
    pub(super) fn type_with_effects(&mut self, allow_effects: bool) -> Parsed<Type> {
        let start = self.span();
        let kind = if self.eat(Punct::LBracket) {
            if self.eat(Punct::RBracket) {
                let mutable = self.eat_kw("mut");
                TypeKind::View {
                    mutable,
                    elem: Box::new(self.type_with_effects(allow_effects)?),
                }
            } else {
                let len = match self.kind() {
                    TokenKind::Int(n) if *n <= u64::MAX as u128 => {
                        let n = *n as u64;
                        self.bump();
                        n
                    }
                    _ => return self.expected("array length (u64 integer)"),
                };
                self.expect(Punct::RBracket)?;
                TypeKind::Array {
                    len,
                    elem: Box::new(self.type_with_effects(allow_effects)?),
                }
            }
        } else if self.eat(Punct::LParen) {
            let mut types = Vec::new();
            while !self.at(Punct::RParen) {
                types.push(self.ty()?);
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
            self.expect(Punct::RParen)?;
            TypeKind::Tuple(types)
        } else if self.kw("fn") || self.kw("async") {
            let is_async = self.eat_kw("async");
            self.expect_kw("fn")?;
            self.expect(Punct::LParen)?;
            let mut params = Vec::new();
            while !self.at(Punct::RParen) {
                params.push(self.ty()?);
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
            self.expect(Punct::RParen)?;
            let ret = if self.eat(Punct::Arrow) {
                Some(Box::new(self.type_with_effects(false)?))
            } else {
                None
            };
            let effects = if allow_effects && self.at(Punct::Bang) {
                Some(self.effects()?)
            } else {
                None
            };
            TypeKind::Fn {
                is_async,
                params,
                ret,
                effects,
            }
        } else {
            TypeKind::Path(self.path()?)
        };
        let mut ty = Type {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            kind,
        };
        loop {
            let kind = if self.eat(Punct::At) {
                TypeKind::Region {
                    inner: Box::new(ty),
                    region: self.ident()?,
                }
            } else if self.eat_kw("where") {
                TypeKind::Refined {
                    inner: Box::new(ty),
                    pred: Box::new(self.expression(false)?),
                }
            } else if self.kw("as")
                && matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::Ident(s)) if s == "newtype")
            {
                self.bump();
                self.bump();
                TypeKind::Newtype(Box::new(ty))
            } else {
                break;
            };
            ty = Type {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                kind,
            };
        }
        Ok(ty)
    }
    pub(super) fn effects(&mut self) -> Parsed<EffectRow> {
        let start = self.span();
        self.expect(Punct::Bang)?;
        self.expect(Punct::LBrace)?;
        self.newlines();
        let mut effects = Vec::new();
        while !self.at(Punct::RBrace) {
            effects.push(self.word()?);
            self.newlines();
            if !self.eat(Punct::Comma) {
                break;
            }
            self.newlines();
        }
        self.expect(Punct::RBrace)?;
        let mut plus = Vec::new();
        while self.eat(Punct::Plus) {
            plus.push(self.ident()?);
        }
        Ok(EffectRow {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            effects,
            plus,
        })
    }
}
