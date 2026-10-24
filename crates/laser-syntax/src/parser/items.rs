use super::*;

impl Parser<'_> {
    pub(super) fn attr(&mut self) -> Parsed<Attr> {
        let start = self.span();
        self.expect(Punct::Hash)?;
        self.expect(Punct::LBracket)?;
        let name = self.ident()?;
        let mut args = Vec::new();
        if self.eat(Punct::LParen) {
            while !self.at(Punct::RParen) {
                args.push(match self.kind() {
                    TokenKind::Str(s) => {
                        let s = s.clone();
                        AttrArg::Str(self.bump().span, s)
                    }
                    TokenKind::Int(n) if *n <= u64::MAX as u128 => {
                        let n = *n as u64;
                        AttrArg::Int(self.bump().span, n)
                    }
                    TokenKind::Int(_) => return self.expected("attribute integer fitting u64"),
                    _ => AttrArg::Ident(self.word()?),
                });
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
            self.expect(Punct::RParen)?;
        }
        self.expect(Punct::RBracket)?;
        Ok(Attr {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            name,
            args,
        })
    }
    pub(super) fn item(
        &mut self,
        top: bool,
        first: bool,
        profile: &mut Option<Attr>,
    ) -> Parsed<Option<Item>> {
        let start = self.span();
        let mut docs = Vec::new();
        let mut attrs = Vec::new();
        loop {
            if let TokenKind::DocComment(s) = self.kind() {
                docs.push(s.clone());
                self.bump();
                self.newlines();
            } else if self.at(Punct::Hash) {
                let attr = self.attr()?;
                if attr.name.name == "profile" {
                    if top && first && profile.is_none() && attrs.is_empty() {
                        *profile = Some(attr);
                    } else {
                        self.diags.push(
                            Diagnostic::error(
                                "E_PROFILE_NOT_FIRST",
                                attr.span,
                                "module profile must occur once, before all item attributes and items",
                            )
                            .needs_intent(
                                "choose the module profile and move it before all item attributes and items",
                            ),
                        );
                    }
                } else {
                    attrs.push(attr);
                }
                self.newlines();
            } else {
                break;
            }
        }
        if self.eof() && docs.is_empty() && attrs.is_empty() {
            return Ok(None);
        }
        let is_pub = self.eat_kw("pub");
        if is_pub {
            self.rust_visibility()?;
        }
        let kind = if self.kw("fn") || self.kw("async") {
            ItemKind::Fn(self.function()?)
        } else if self.kw("type") || self.kw("object") || self.kw("value") || self.kw("frozen") {
            ItemKind::Type(self.type_decl()?)
        } else if self.rust_word("struct") {
            self.divergence("D003", self.span());
            self.bump();
            let name = self.ident()?;
            let generics = self.generics()?;
            self.newlines();
            ItemKind::Type(TypeDecl {
                name,
                form: None,
                generics,
                def: TypeDef::Record(self.fields()?),
            })
        } else if self.rust_word("use") {
            ItemKind::Import(self.rust_import()?)
        } else if self.eat_kw("enum") {
            let name = self.ident()?;
            let generics = self.generics()?;
            self.newlines();
            self.expect(Punct::LBrace)?;
            self.newlines();
            let mut variants = vec![];
            while !self.at(Punct::RBrace) {
                let start = self.span();
                let name = self.ident()?;
                let payload = if self.eat(Punct::LParen) {
                    let mut types = Vec::new();
                    while !self.at(Punct::RParen) {
                        types.push(self.list_type()?);
                        if !self.eat(Punct::Comma) {
                            break;
                        }
                    }
                    self.expect(Punct::RParen)?;
                    VariantPayload::Tuple(types)
                } else if self.at(Punct::LBrace) {
                    VariantPayload::Record(self.fields()?)
                } else {
                    VariantPayload::Unit
                };
                variants.push(Variant {
                    id: NodeId::DUMMY,
                    span: self.end_span(start),
                    name,
                    payload,
                });
                self.separator(Punct::RBrace)?;
            }
            self.expect(Punct::RBrace)?;
            ItemKind::Enum(EnumDecl {
                name,
                generics,
                variants,
            })
        } else if self.eat_kw("trait") {
            let name = self.ident()?;
            let generics = self.generics()?;
            let mut supertraits = Vec::new();
            if self.eat(Punct::Colon) {
                loop {
                    supertraits.push(self.path()?);
                    if !self.eat(Punct::Plus) {
                        break;
                    }
                }
            }
            self.newlines();
            self.expect(Punct::LBrace)?;
            self.newlines();
            let mut items = vec![];
            while !self.at(Punct::RBrace) {
                let item = self.member()?;
                items.push(if matches!(item.kind, ItemKind::Fn(_)) {
                    TraitItem::Fn(item)
                } else {
                    TraitItem::Type(item)
                });
                self.newlines();
            }
            self.expect(Punct::RBrace)?;
            ItemKind::Trait(TraitDecl {
                name,
                generics,
                supertraits,
                items,
            })
        } else if self.eat_kw("impl") {
            let generics = self.generics()?;
            let first_type = self.ty()?;
            let (trait_, for_type) = if self.eat_kw("for") {
                let TypeKind::Path(path) = first_type.kind else {
                    return self.expected("trait path before `for`");
                };
                (Some(path), self.ty()?)
            } else {
                (None, first_type)
            };
            self.newlines();
            self.expect(Punct::LBrace)?;
            self.newlines();
            let mut items = vec![];
            while !self.at(Punct::RBrace) {
                let item = self.member()?;
                items.push(if matches!(item.kind, ItemKind::Fn(_)) {
                    ImplItem::Fn(item)
                } else {
                    ImplItem::Type(item)
                });
                self.newlines();
            }
            self.expect(Punct::RBrace)?;
            ItemKind::Impl(ImplDecl {
                generics,
                trait_,
                for_type,
                items,
            })
        } else if self.eat_kw("resource") {
            let name = self.ident()?;
            let generics = self.generics()?;
            self.newlines();
            self.expect(Punct::LBrace)?;
            self.newlines();
            let mut fields = vec![];
            let mut signatures = vec![];
            while !self.at(Punct::RBrace) {
                if matches!(
                    self.kind(),
                    TokenKind::Ident(_) | TokenKind::Keyword("value" | "self" | "Self")
                ) && signatures.is_empty()
                {
                    fields.push(self.field()?);
                    self.separator(Punct::RBrace)?;
                } else {
                    let item = self.member()?;
                    if !matches!(
                        &item.kind,
                        ItemKind::Fn(FnDecl {
                            body: FnBody::None,
                            ..
                        })
                    ) {
                        return self.expected(
                            "resource method signature without a body (bodies belong in an impl)",
                        );
                    }
                    signatures.push(item);
                    self.newlines();
                }
            }
            self.expect(Punct::RBrace)?;
            ItemKind::Resource(ResourceDecl {
                name,
                generics,
                fields,
                signatures,
            })
        } else if self.eat_kw("const") {
            let name = self.ident()?;
            let ty = if self.eat(Punct::Colon) {
                Some(self.ty()?)
            } else {
                None
            };
            self.expect(Punct::Eq)?;
            let value = self.expression(true)?;
            ItemKind::Const(ConstDecl { name, ty, value })
        } else if self.eat_kw("import") {
            let mut module = vec![self.ident()?];
            let kind = loop {
                if self.eat_kw("as") {
                    break ImportKind::Alias(self.ident()?);
                }
                self.expect(Punct::Dot)?;
                if self.eat(Punct::LBrace) {
                    self.newlines();
                    let mut names = Vec::new();
                    while !self.at(Punct::RBrace) {
                        names.push(self.ident()?);
                        self.newlines();
                        if !self.eat(Punct::Comma) {
                            break;
                        }
                        self.newlines();
                    }
                    self.expect(Punct::RBrace)?;
                    break ImportKind::Names(names);
                }
                module.push(self.ident()?);
            };
            ItemKind::Import(ImportDecl { module, kind })
        } else if self.kw("test") || self.contextual("property") {
            let is_property = self.eat_contextual("property");
            if !is_property {
                self.expect_kw("test")?;
            }
            let TokenKind::Str(name) = self.kind() else {
                return self.expected("test name string");
            };
            let name = name.clone();
            let name_span = self.bump().span;
            self.newlines();
            ItemKind::Test(TestDecl {
                is_property,
                name_span,
                name,
                body: self.block()?,
            })
        } else {
            return self
                .expected("item: fn, type, enum, trait, impl, resource, const, import, or test");
        };
        Ok(Some(Item {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            docs,
            attrs,
            is_pub,
            kind,
        }))
    }
    fn member(&mut self) -> Parsed<Item> {
        match self.item(false, false, &mut None)? {
            Some(item) if matches!(item.kind, ItemKind::Fn(_) | ItemKind::Type(_)) => Ok(item),
            _ => self.expected("method or associated type"),
        }
    }
    fn type_decl(&mut self) -> Parsed<TypeDecl> {
        let form = if self.eat_kw("value") {
            Some(Form::Value)
        } else if self.eat_kw("object") {
            Some(Form::Object)
        } else if self.eat_kw("frozen") {
            Some(Form::Frozen)
        } else {
            None
        };
        self.expect_kw("type")?;
        let name = self.ident()?;
        let generics = self.generics()?;
        let def = if self.eat(Punct::Eq) {
            if self.at(Punct::LBrace) {
                TypeDef::Record(self.fields()?)
            } else {
                let ty = self.declaration_type()?;
                if let Some(patch) = self.shape_suffix() {
                    let TypeKind::Path(source) = ty.kind else {
                        return self.expected("source type path before a projection or patch");
                    };
                    self.bump();
                    if patch {
                        self.bump();
                    }
                    let fields = self.shape_fields(patch)?;
                    if patch {
                        TypeDef::Patch { source, fields }
                    } else {
                        TypeDef::Projection { source, fields }
                    }
                } else {
                    TypeDef::Alias(ty)
                }
            }
        } else {
            TypeDef::Opaque
        };
        Ok(TypeDecl {
            name,
            form,
            generics,
            def,
        })
    }
    fn field(&mut self) -> Parsed<Field> {
        let start = self.span();
        let name = self.ident()?;
        self.expect(Punct::Colon)?;
        let ty = self.ty()?;
        Ok(Field {
            id: NodeId::DUMMY,
            span: self.end_span(start),
            name,
            ty,
        })
    }
    fn fields(&mut self) -> Parsed<Vec<Field>> {
        self.expect(Punct::LBrace)?;
        self.newlines();
        let mut fields = Vec::new();
        while !self.at(Punct::RBrace) {
            fields.push(self.field()?);
            self.separator(Punct::RBrace)?;
        }
        self.expect(Punct::RBrace)?;
        Ok(fields)
    }
    pub(super) fn signature_lines(&mut self) {
        let mut next = self.pos;
        while self.tokens[next].kind == TokenKind::Newline {
            next += 1;
        }
        if matches!(
            self.tokens[next].kind,
            TokenKind::Keyword("uses" | "requires" | "ensures" | "todo" | "where")
                | TokenKind::Punct(Punct::Arrow | Punct::Bang | Punct::LBrace)
        ) || matches!(&self.tokens[next].kind, TokenKind::Ident(s) if s == "decreases")
        {
            self.pos = next;
        }
    }
    fn function(&mut self) -> Parsed<FnDecl> {
        let is_async = self.eat_kw("async");
        self.expect_kw("fn")?;
        let name = self.ident()?;
        let mut generics = self.generics()?;
        self.rust_where_clause(&mut generics)?;
        self.expect(Punct::LParen)?;
        let mut self_param = None;
        let mut params = Vec::new();
        while !self.at(Punct::RParen) {
            let start = self.span();
            let mut attrs = Vec::new();
            while self.at(Punct::Hash) {
                let attr = self.attr()?;
                if attr.name.name == "profile" {
                    self.diags.push(
                        Diagnostic::error(
                            "E_PROFILE_NOT_FIRST",
                            attr.span,
                            "module profile is not allowed on a parameter",
                        )
                        .needs_intent("move the module profile before the first item"),
                    );
                }
                attrs.push(attr);
            }
            let mode = if self.kw("mut") {
                self.divergence("D010", self.span());
                self.bump();
                ParamMode::Inout
            } else {
                self.param_mode()
            };
            if self.eat_kw("self") {
                if self_param.is_some() || !params.is_empty() || !attrs.is_empty() {
                    return self.expected("unattributed self as the first parameter");
                }
                self_param = Some(SelfParam {
                    id: NodeId::DUMMY,
                    span: self.end_span(start),
                    mode,
                });
            } else {
                let name = self.ident()?;
                self.expect(Punct::Colon)?;
                let ty = self.ty()?;
                params.push(Param {
                    id: NodeId::DUMMY,
                    span: self.end_span(start),
                    attrs,
                    mode,
                    name,
                    ty,
                });
            }
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        self.expect(Punct::RParen)?;
        self.signature_lines();
        self.rust_where_clause(&mut generics)?;
        let ret = if self.eat(Punct::Arrow) {
            Some(self.type_with_effects(false)?)
        } else {
            None
        };
        self.signature_lines();
        self.rust_where_clause(&mut generics)?;
        let effects = if self.at(Punct::Bang) {
            Some(self.effects()?)
        } else {
            None
        };
        self.signature_lines();
        let mut uses = vec![];
        if self.eat_kw("uses") {
            loop {
                uses.push(self.ident()?);
                if !self.eat(Punct::Comma) {
                    break;
                }
            }
        }
        self.signature_lines();
        self.rust_where_clause(&mut generics)?;
        let mut requires = vec![];
        while self.eat_kw("requires") {
            requires.push(self.expression(false)?);
            self.signature_lines();
        }
        let mut ensures = vec![];
        while self.eat_kw("ensures") {
            ensures.push(self.expression(false)?);
            self.signature_lines();
        }
        let decreases = if self.contextual("decreases") {
            let start = self.bump().span;
            let mut clause = self.expression(false)?;
            clause.span = self.end_span(start);
            self.signature_lines();
            Some(clause)
        } else {
            None
        };
        let body = if self.at(Punct::LBrace) {
            FnBody::Block(self.block()?)
        } else if self.kw("todo") {
            FnBody::Todo(self.bump().span)
        } else {
            FnBody::None
        };
        Ok(FnDecl {
            name,
            is_async,
            generics,
            self_param,
            params,
            ret,
            effects,
            uses,
            requires,
            ensures,
            decreases,
            body,
        })
    }
}
