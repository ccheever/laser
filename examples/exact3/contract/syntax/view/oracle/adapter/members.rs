impl Loan {
    fn params(&self, p: &Parser<'_>, types: Vec<TypeExpr>, count: u32) -> Vec<Param> {
        let mut types: Vec<_> = types.into_iter().map(Some).collect();
        self.rows
            .chunks_exact(2)
            .take(count as usize)
            .map(|r| Param {
                name: self.name(r[0]),
                span: self.span(p, r[0]),
                ty: if r[1] == NONE {
                    None
                } else {
                    types[r[1] as usize].take()
                },
            })
            .collect()
    }
}
impl Parser<'_> {
    pub(super) fn parse_grouped_use_names(&mut self, span: Span) -> R<Vec<UseName>> {
        let mut l = Loan::new(self)?;
        let (s, k) = l.step(self, 9)?;
        if l.f[11] != NONE {
            self.names.names.insert(span, l.span(self, l.f[11]));
        }
        if s != 0 {
            return Err(l.error(self, s, k, &[], None));
        }
        // An empty group succeeds without asking K for any rows.
        Ok(l.rows
            .get(3..)
            .unwrap_or_default()
            .chunks_exact(2)
            .take(k as usize)
            .map(|r| UseName {
                name: l.name(r[0]),
                span: l.span(self, r[0]),
                alias: (r[1] != NONE).then(|| l.name(r[1])),
            })
            .collect())
    }
    pub(super) fn parse_source_target(&mut self, owner: Span) -> R<String> {
        let mut l = Loan::new(self)?;
        if let Some(v) = self.names.vnext() {
            for ((api, ep), alias) in &v.api_aliases {
                l.key(api);
                l.key(ep);
                l.key(alias)
            }
        }
        let (s, k) = l.step(self, 10)?;
        if l.f[11] != NONE {
            self.names.sources.insert(owner, l.span(self, l.f[11]));
        }
        if s != 0 {
            return Err(l.error(self, s, k, &[], None));
        }
        Ok(l.output())
    }
    pub(super) fn parse_app_decl(&mut self) -> R<()> {
        let mut l = Loan::new(self)?;
        if let Some(a) = self.names.vnext().and_then(|v| v.app.as_ref()) {
            l.previous(a.span)
        }
        let (s, k) = l.step(self, 11)?;
        if s != 0 {
            return Err(l.error(self, s, k, &[], None));
        }
        let capabilities = l
            .rows
            .chunks_exact(3)
            .take(k as usize)
            .map(|r| {
                let span = l.span(self, r[2]);
                match r[0] {
                    0 => AppCapability::Http(l.name(r[1]), span),
                    1 => AppCapability::Routes(span),
                    2 => AppCapability::Timers(span),
                    3 => AppCapability::Storage(span),
                    4 => AppCapability::Named(l.name(r[1]), span),
                    _ => unreachable!(),
                }
            })
            .collect();
        self.names.vnext_mut().app = Some(AppDecl {
            root: l.name(l.f[10]),
            capabilities,
            span: l.span(self, l.f[1]),
        });
        Ok(())
    }
    pub(super) fn parse_chrome_member(&mut self, comp: &str) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut values = vec![];
        loop {
            let (s, k) = l.step(self, 12)?;
            match s {
                0 => break,
                101 => values.push(Some(if k == 2 {
                    self.discarding(|p| p.expr())?
                } else {
                    self.expr()?
                })),
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
        let mut slot = |i: usize| values.get_mut(l.rows[i] as usize).and_then(Option::take);
        let chrome = ChromeDecl {
            title: slot(0),
            tab_bar: slot(1),
            bar: slot(2),
            scroll_edge_primary: l.rows[3] != 0,
            span: l.span(self, l.f[1]),
        };
        self.names.vnext_mut().chrome.insert(comp.into(), chrome);
        Ok(())
    }
    pub(super) fn parse_query_member(&mut self) -> R<Binding> {
        let mut l = Loan::new(self)?;
        let mut values = [None, None];
        loop {
            let (s, k) = l.step(self, 13)?;
            match s {
                0 => {
                    return Ok(Binding {
                        name: l.name(k),
                        expr: values[0].take().unwrap(),
                        span: l.span(self, l.f[1]),
                    });
                }
                101 => values[k as usize] = Some(self.expr()?),
                136 => {
                    let val = values[1].take().unwrap();
                    let at = l.span(self, k);
                    let output = l.output();
                    let mut keys = output.split('\0');
                    let key = keys.next().unwrap();
                    let mut args = vec![values[0].take().unwrap()];
                    match l.f[21] {
                        1 | 2 => {
                            args.push(Expr::Arrow {
                                params: vec![l.name(l.f[14])],
                                body: Box::new(val),
                                span: at,
                            });
                            if l.f[21] == 2 {
                                args.push(Expr::Str(keys.next().unwrap().into(), at))
                            }
                        }
                        3 => {
                            args.push(Expr::Number(0.0, at));
                            args.push(val);
                        }
                        _ => unreachable!(),
                    }
                    values[0] = Some(Expr::Call(key.into(), args, at));
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
    pub(super) fn parse_fragment_member(&mut self, comp: &str) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut types = vec![];
        let mut body = vec![];
        let count = loop {
            let (s, k) = l.step(self, 14)?;
            match s {
                0 => break k,
                108 => types.push(self.type_expr()?),
                110 => {
                    body = self.view_block()?;
                    if let Some(prev) = self
                        .names
                        .vnext_mut()
                        .fragments
                        .get(&(comp.into(), l.name(k)))
                    {
                        l.previous(prev.span)
                    }
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        };
        let row = FragmentDecl {
            name: l.name(l.f[10]),
            params: l.params(self, types, count),
            body,
            span: l.span(self, l.f[1]),
        };
        self.names
            .vnext_mut()
            .fragments
            .insert((comp.into(), row.name.clone()), row);
        Ok(())
    }
    pub(super) fn parse_data_decl(&mut self) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut ty = None;
        let mut inline_expr = None;
        if let Some(v) = self.names.vnext() {
            l.rows.resize(v.data_decls.len() * 2, 0);
            for (i, d) in v.data_decls.iter().enumerate() {
                l.key(&d.name);
                l.rows[2 * i] = d.span.line;
                l.rows[2 * i + 1] = d.span.col;
            }
        }
        let path = loop {
            let (s, k) = l.step(self, 15)?;
            match s {
                108 => ty = Some(self.type_expr()?),
                109 => {
                    self.parse_optional_refinement(RefinementTarget::Data { name: l.name(k) })?;
                }
                101 => inline_expr = Some(self.expr()?),
                0 => break k,
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        };
        let (path, path_span) = if path == NONE {
            (String::new(), inline_expr.as_ref().unwrap().span())
        } else {
            (l.name(path), l.span(self, path))
        };
        let row = DataDecl {
            name: l.name(l.f[10]),
            ty: ty.unwrap(),
            path,
            path_span,
            inline_expr,
            span: l.span(self, l.f[1]),
            loaded: None,
        };
        self.names.vnext_mut().data_decls.push(row);
        Ok(())
    }
}
