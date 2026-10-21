use super::*;

impl Parser<'_> {
    pub(super) fn generics(&mut self) -> Parsed<Vec<GenericParam>> {
        let mut params = Vec::new();
        if !self.eat(Punct::Lt) {
            return Ok(params);
        }
        self.newlines();
        while !self.type_close() {
            if self.at(Punct::Apostrophe) {
                self.rust_lifetime()?;
                self.newlines();
                if !self.eat(Punct::Comma) {
                    break;
                }
                self.newlines();
                continue;
            }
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
    pub(super) fn refinement_type_close(&self, saw_comparison: bool) -> bool {
        // @ref LLP 0001.002#16-grammar-sketch — type arguments and predicates share `>`.
        // `>=` may be a closer plus assignment even after a grouped predicate;
        // an operator interpretation needs a later closer in this argument list.
        if self.at(Punct::Ge) {
            return saw_comparison || !self.later_refinement_close(self.pos + 1);
        }
        self.refinement_close_at(self.pos)
    }
    fn next_non_newline(&self, mut next: usize) -> usize {
        while matches!(
            self.tokens.get(next).map(|t| &t.kind),
            Some(TokenKind::Newline)
        ) {
            next += 1;
        }
        next
    }
    fn refinement_close_at(&self, pos: usize) -> bool {
        let next = self.next_non_newline(pos + 1);
        let Some(token) = self.tokens.get(next) else {
            return true;
        };
        // Blocks, grouping/call parentheses, and `!` can start an operand or
        // follow a type. Keep an operand when its expression has a later closer.
        if matches!(
            token.kind,
            TokenKind::Punct(Punct::LBrace | Punct::LParen | Punct::Bang)
        ) || (self.type_args_in_expr
            && matches!(
                token.kind,
                TokenKind::Punct(Punct::Minus | Punct::Pipe | Punct::PipePipe)
            ))
        {
            return !self.later_refinement_close(next);
        }
        self.type_follower(next) || (next > pos + 1 && !self.later_refinement_close(next))
    }
    fn type_follower(&self, next: usize) -> bool {
        let Some(token) = self.tokens.get(next) else {
            return true;
        };
        matches!(
            token.kind,
            TokenKind::Punct(
                Punct::Comma
                    | Punct::Gt
                    | Punct::Shr
                    | Punct::Ge
                    | Punct::RParen
                    | Punct::RBracket
                    | Punct::RBrace
                    | Punct::Eq
                    | Punct::At
                    | Punct::Dot
                    | Punct::ColonColon
                    | Punct::LBrace
                    | Punct::LParen
                    | Punct::Bang
            ) | TokenKind::Eof
                | TokenKind::Keyword(
                    "where" | "as" | "uses" | "todo" | "requires" | "ensures" | "for"
                )
        ) || self.starts_item(next)
            || (self.type_args_in_expr
                && (super::expr::binary(&token.kind).is_some()
                    || matches!(
                        token.kind,
                        TokenKind::Punct(
                            Punct::LBracket | Punct::Question | Punct::DotDot | Punct::DotDotEq
                        ) | TokenKind::Keyword("else")
                    )))
    }
    fn later_refinement_close(&self, from: usize) -> bool {
        // Scan only this expression's delimiter level. A `>` inside a block
        // or parenthesized comparison cannot close the surrounding type list.
        let mut groups = Vec::new();
        let mut operand = true;
        for next in from..self.tokens.len() {
            let kind = &self.tokens[next].kind;
            if groups.is_empty() {
                match kind {
                    TokenKind::Punct(Punct::Gt | Punct::Shr) if !operand => {
                        // A brace/call follower is sufficient here: the caller
                        // decides whether that group itself needs to be scanned.
                        if self.type_follower(self.next_non_newline(next + 1)) {
                            return true;
                        }
                    }
                    TokenKind::Punct(Punct::Ge) if !operand => return true,
                    TokenKind::Newline if !operand => {
                        let after = self.next_non_newline(next);
                        return matches!(
                            self.tokens[after].kind,
                            TokenKind::Punct(Punct::Gt | Punct::Shr | Punct::Ge)
                        );
                    }
                    TokenKind::Eof
                    | TokenKind::Punct(
                        Punct::RParen
                        | Punct::RBracket
                        | Punct::RBrace
                        | Punct::Eq
                        | Punct::At
                        | Punct::Colon,
                    ) => return false,
                    TokenKind::Punct(Punct::LBrace) if !operand => return false,
                    TokenKind::Keyword("uses" | "todo" | "requires" | "ensures") => return false,
                    _ => {}
                }
                if !operand && self.starts_item(next) {
                    return false;
                }
            }
            match kind {
                TokenKind::Punct(Punct::LParen) => groups.push(Punct::RParen),
                TokenKind::Punct(Punct::LBracket) => groups.push(Punct::RBracket),
                TokenKind::Punct(Punct::LBrace) => groups.push(Punct::RBrace),
                TokenKind::Punct(p @ (Punct::RParen | Punct::RBracket | Punct::RBrace)) => {
                    if groups.pop() != Some(*p) {
                        return false;
                    }
                    operand = false;
                }
                TokenKind::Newline => {}
                _ if groups.is_empty() => {
                    operand = super::expr::binary(kind).is_some()
                        || matches!(kind, TokenKind::Punct(Punct::Bang | Punct::Comma));
                }
                _ => {}
            }
        }
        false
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
    pub(super) fn type_args(&mut self, in_expr: bool) -> Parsed<Vec<Type>> {
        if !self.eat(Punct::Lt) {
            return Ok(vec![]);
        }
        self.newlines();
        let mut args = vec![];
        while !self.type_close() {
            if self.at(Punct::Apostrophe) {
                self.rust_lifetime()?;
                self.newlines();
                if !self.eat(Punct::Comma) {
                    break;
                }
                self.newlines();
                continue;
            }
            let saved = self.expr_stops.len();
            self.expr_stops.extend([Punct::Gt, Punct::Shr, Punct::Ge]);
            let saved_context = self.type_args_in_expr;
            self.type_args_in_expr = in_expr;
            let arg = self.list_type();
            self.type_args_in_expr = saved_context;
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
        self.type_path(false)
    }
    fn type_path(&mut self, shaping_source: bool) -> Parsed<Path> {
        let start = self.span();
        let mut segments = vec![];
        loop {
            let name = self.ident()?;
            let args = self.type_args(false)?;
            segments.push(PathSegment { name, args });
            // A declaration's selection suffix is not part of its source path.
            if (shaping_source && self.shape_suffix().is_some())
                || (!self.eat(Punct::Dot) && !self.eat(Punct::ColonColon))
            {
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
    pub(super) fn list_type(&mut self) -> Parsed<Type> {
        let saved = self.uses_boundary;
        self.uses_boundary = UsesBoundary::List;
        let result = self.ty();
        self.uses_boundary = saved;
        result
    }
    fn parenthesized_types(&mut self) -> Parsed<(Vec<Type>, bool)> {
        // A surrounding generic cannot close inside a grouped type or a
        // function parameter list, just as it cannot close inside an expression.
        let stops = std::mem::take(&mut self.expr_stops);
        let boundary = self.uses_boundary;
        self.uses_boundary = UsesBoundary::Group;
        let result = self.type_list_contents();
        self.uses_boundary = boundary;
        self.expr_stops = stops;
        result
    }
    fn type_list_contents(&mut self) -> Parsed<(Vec<Type>, bool)> {
        let mut types = Vec::new();
        let mut comma = false;
        while !self.at(Punct::RParen) {
            types.push(self.ty()?);
            if !self.eat(Punct::Comma) {
                break;
            }
            comma = true;
        }
        self.expect(Punct::RParen)?;
        Ok((types, comma))
    }
    pub(super) fn type_with_effects(&mut self, allow_effects: bool) -> Parsed<Type> {
        self.type_with_origin(allow_effects, true, false)
    }
    pub(super) fn declaration_type(&mut self) -> Parsed<Type> {
        self.type_with_origin(true, true, true)
    }
    fn type_with_origin(
        &mut self,
        allow_effects: bool,
        allow_at: bool,
        shaping_source: bool,
    ) -> Parsed<Type> {
        // @ref LLP 0001.002#45-functions-closures-and-effects — the declaration owns its row.
        // An ungrouped return type leaves `! {…}` and `uses` for the enclosing function:
        // `fn f() -> fn() ! {io}` declares f's effects. Grouping resets that
        // boundary: `fn f() -> (fn() ! {io}) ! {alloc}` gives each its own row.
        // The same grouping distinguishes a returned callback's authority bound.
        let start = self.span();
        if self.at(Punct::Amp) || self.at(Punct::AmpAmp) {
            self.divergence("D004", self.span());
            self.bump();
            if self.at(Punct::Apostrophe) {
                self.rust_lifetime()?;
            }
            self.eat_kw("mut");
            return self.type_with_effects(allow_effects);
        }
        if self.at(Punct::Apostrophe) {
            self.rust_lifetime()?;
            return self.type_with_effects(allow_effects);
        }
        if self.rust_word("dyn")
            && matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(
                    TokenKind::Ident(_)
                        | TokenKind::Keyword("Self" | "fn" | "async")
                        | TokenKind::Punct(
                            Punct::Amp
                                | Punct::AmpAmp
                                | Punct::LBracket
                                | Punct::LParen
                                | Punct::Apostrophe
                        )
                )
            )
        {
            self.divergence("D011", self.span());
            self.bump();
            return self.type_with_effects(allow_effects);
        }
        let kind = if self.eat(Punct::LBracket) {
            if self.eat(Punct::RBracket) {
                let mutable = self.eat_kw("mut");
                TypeKind::View {
                    mutable,
                    elem: Box::new(self.type_with_origin(allow_effects, false, false)?),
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
                    elem: Box::new(self.type_with_origin(allow_effects, false, false)?),
                }
            }
        } else if self.eat(Punct::LParen) {
            let (mut types, comma) = self.parenthesized_types()?;
            if types.len() == 1 && !comma {
                types.pop().unwrap().kind
            } else {
                TypeKind::Tuple(types)
            }
        } else if self.kw("fn") || self.kw("async") {
            let is_async = self.eat_kw("async");
            self.expect_kw("fn")?;
            self.expect(Punct::LParen)?;
            let (params, param_modes) = self.function_type_params()?;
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
            let uses = if allow_effects && self.kw("uses") {
                Some(self.type_uses()?)
            } else {
                None
            };
            TypeKind::Fn {
                is_async,
                params,
                param_modes,
                ret,
                effects,
                uses,
            }
        } else {
            TypeKind::Path(self.type_path(shaping_source)?)
        };
        let mut ty = Type {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            kind,
        };
        loop {
            if self.rust_where_bounds() {
                break;
            }
            let kind = if allow_at && self.eat(Punct::At) {
                TypeKind::At {
                    inner: Box::new(ty),
                    name: self.ident()?,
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
    pub(super) fn param_mode(&mut self) -> ParamMode {
        if self.eat_kw("own") {
            ParamMode::Own
        } else if self.eat_kw("inout") {
            ParamMode::Inout
        } else if self.rust_word("read")
            && matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(
                    TokenKind::Ident(_)
                        | TokenKind::Keyword("self" | "Self" | "value" | "fn" | "async")
                        | TokenKind::Punct(Punct::LParen | Punct::LBracket)
                )
            )
        {
            // A mode starts another type/binding; `<`, `.`, `@`, and suffix
            // keywords continue a type named `read` instead.
            self.bump();
            ParamMode::Read
        } else {
            ParamMode::Default
        }
    }
    fn function_type_params(&mut self) -> Parsed<(Vec<Type>, Vec<ParamMode>)> {
        let stops = std::mem::take(&mut self.expr_stops);
        let result = (|| {
            let mut params = Vec::new();
            let mut modes = Vec::new();
            while !self.at(Punct::RParen) {
                modes.push(self.param_mode());
                params.push(self.list_type()?);
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
            self.expect(Punct::RParen)?;
            Ok((params, modes))
        })();
        self.expr_stops = stops;
        result
    }
    fn type_uses(&mut self) -> Parsed<Vec<Ident>> {
        self.expect_kw("uses")?;
        if self.eat(Punct::LBrace) {
            self.newlines();
            self.expect(Punct::RBrace)?;
            return Ok(Vec::new());
        }
        let mut uses = vec![self.bound_capability()?];
        while self.at(Punct::Comma) {
            // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — grouping delimits multi-capability bounds in unnamed lists.
            // A group can also be a tuple: only capability names continue a
            // bound there; other names start the next tuple element.
            if self.uses_boundary == UsesBoundary::List {
                break;
            }
            let next = self.next_non_newline(self.pos + 1);
            if !matches!(
                self.tokens.get(next).map(|t| &t.kind),
                Some(TokenKind::Ident(_) | TokenKind::Keyword("self" | "Self" | "value"))
            ) || self.parameter_declaration_at(next)
                || (self.uses_boundary == UsesBoundary::Group
                    && !matches!(&self.tokens[next].kind, TokenKind::Ident(s) if capability_bound_name(s)))
            {
                break;
            }
            self.bump();
            self.newlines();
            uses.push(self.bound_capability()?);
        }
        Ok(uses)
    }
    fn bound_capability(&mut self) -> Parsed<Ident> {
        let name = self.ident()?;
        if !capability_bound_name(&name.name) {
            self.diags.push(Diagnostic::error(
                "E_UNRESOLVED_NAME",
                name.span,
                format!(
                    "unknown capability {}; use a capability name in a uses bound",
                    name.name
                ),
            ));
            return Err(());
        }
        Ok(name)
    }
    fn parameter_declaration_at(&self, start: usize) -> bool {
        let kind = |pos: usize| self.tokens.get(pos).map(|t| &t.kind);
        let named = |pos| {
            matches!(
                kind(pos),
                Some(TokenKind::Ident(_) | TokenKind::Keyword("self" | "Self" | "value"))
            ) && matches!(
                kind(self.next_non_newline(pos + 1)),
                Some(TokenKind::Punct(Punct::Colon))
            )
        };
        if named(start) {
            return true;
        }
        let mode = matches!(kind(start), Some(TokenKind::Keyword("own" | "inout")))
            || matches!(kind(start), Some(TokenKind::Ident(s)) if s == "read");
        mode && named(self.next_non_newline(start + 1))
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

fn capability_bound_name(name: &str) -> bool {
    matches!(name, "clock" | "net" | "console" | "random" | "env" | "fs")
}
