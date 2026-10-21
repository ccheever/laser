use super::*;

impl Parser<'_> {
    pub(super) fn pattern(&mut self) -> Parsed<Pattern> {
        let start = self.span();
        let kind = if self.eat(Punct::Minus) {
            let TokenKind::Int(n) = self.kind() else {
                return self.expected("integer after `-` in pattern");
            };
            let n = *n;
            self.bump();
            PatternKind::NegativeInt(n)
        } else if self.eat(Punct::LParen) {
            let mut patterns = vec![];
            let mut comma = false;
            while !self.at(Punct::RParen) {
                patterns.push(self.pattern()?);
                if !self.eat(Punct::Comma) {
                    break;
                }
                comma = true;
            }
            self.expect(Punct::RParen)?;
            if patterns.len() == 1 && !comma {
                patterns.pop().unwrap().kind
            } else {
                PatternKind::Tuple(patterns)
            }
        } else if self.at(Punct::LBrace) {
            self.record_pattern(None)?
        } else if let Some(lit) = self.literal() {
            PatternKind::Lit(lit)
        } else {
            let path = self.path()?;
            if self.eat(Punct::LParen) {
                let mut fields = vec![];
                while !self.at(Punct::RParen) {
                    fields.push(self.pattern()?);
                    if !self.eat(Punct::Comma) {
                        break;
                    }
                }
                self.expect(Punct::RParen)?;
                PatternKind::TupleStruct { path, fields }
            } else if self.at(Punct::LBrace) {
                self.record_pattern(Some(path))?
            } else if path.segments.len() == 1
                && path.segments[0].args.is_empty()
                && (self.at(Punct::At)
                    || !path.segments[0]
                        .name
                        .name
                        .starts_with(|c: char| c.is_ascii_uppercase()))
            {
                let name = path.segments.into_iter().next().unwrap().name;
                if name.name == "_" {
                    PatternKind::Wild
                } else {
                    let sub = if self.eat(Punct::At) {
                        Some(Box::new(self.pattern()?))
                    } else {
                        None
                    };
                    PatternKind::Binding { name, sub }
                }
            } else {
                PatternKind::Path(path)
            }
        };
        let kind = if self.at(Punct::DotDot) || self.at(Punct::DotDotEq) {
            let Some(lo) = pattern_integer(&kind) else {
                return self.expected("i128 integer lower bound");
            };
            let inclusive = self.eat(Punct::DotDotEq);
            if !inclusive {
                self.bump();
            }
            let negative = self.eat(Punct::Minus);
            let TokenKind::Int(n) = self.kind() else {
                return self.expected("integer upper bound");
            };
            let n = *n;
            self.bump();
            let bound = if negative {
                PatternKind::NegativeInt(n)
            } else {
                PatternKind::Lit(Lit::Int(n))
            };
            let Some(hi) = pattern_integer(&bound) else {
                return self.expected("i128 integer upper bound");
            };
            PatternKind::Range { lo, hi, inclusive }
        } else {
            kind
        };
        Ok(Pattern {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            kind,
        })
    }
    fn record_pattern(&mut self, path: Option<Path>) -> Parsed<PatternKind> {
        self.expect(Punct::LBrace)?;
        self.newlines();
        let mut fields = vec![];
        let mut rest = false;
        while !self.at(Punct::RBrace) {
            if self.eat(Punct::DotDot) {
                rest = true;
                self.eat(Punct::Comma);
                self.newlines();
                break;
            }
            let start = self.span();
            let name = self.ident()?;
            let pat = if self.eat(Punct::Colon) {
                Some(self.pattern()?)
            } else {
                None
            };
            fields.push(FieldPattern {
                id: NodeId::DUMMY,
                span: self.end_span(start),
                name,
                pat,
            });
            self.separator(Punct::RBrace)?;
        }
        self.expect(Punct::RBrace)?;
        Ok(PatternKind::Record { path, fields, rest })
    }
}

fn pattern_integer(kind: &PatternKind) -> Option<i128> {
    match kind {
        PatternKind::Lit(Lit::Int(n)) => i128::try_from(*n).ok(),
        PatternKind::NegativeInt(n) if *n == 1u128 << 127 => Some(i128::MIN),
        PatternKind::NegativeInt(n) => i128::try_from(*n).ok().map(|n| -n),
        _ => None,
    }
}
