impl Parser<'_> {
    pub(super) fn parse_api_decl(&mut self, file: &mut File) -> R<()> {
        use std::collections::VecDeque;
        let mut l = Loan::new(self)?;
        let mut params = vec![];
        let mut signatures = VecDeque::new();
        let (mut name, mut endpoint, mut lines) = (String::new(), String::new(), vec![]);
        loop {
            let (s, k) = l.step(self, 30)?;
            match s {
                140 => {
                    if k != NONE {
                        self.names
                            .names
                            .insert(l.span(self, k - 1), l.span(self, k));
                    }
                }
                108 | 141 => {
                    let ty = if l.f[20] == 2 {
                        self.discarding(|p| p.type_expr())?
                    } else {
                        self.type_expr()?
                    };
                    if s == 108 {
                        params.push(Param {
                            name: l.name(k),
                            ty: Some(ty),
                            span: l.span(self, k),
                        })
                    } else {
                        signatures.push_back((std::mem::take(&mut params), ty));
                    }
                }
                142 => {
                    name = l.output();
                    endpoint = l.name(k);
                }
                143 => {
                    let row = &l.rows[k as usize..];
                    let words = (row[2]..row[3])
                        .map(|id| match l.tokens[id as usize * 11] {
                            0 => SourceWord::Bare(l.name(id)),
                            1 => SourceWord::Number(
                                self.number_spelling(l.span(self, id)).to_owned(),
                            ),
                            3 => SourceWord::Quoted(l.name(id)),
                            _ => unreachable!(),
                        })
                        .collect();
                    lines.push(SourceLine {
                        key: l.name(row[1]),
                        words,
                        span: l.span(self, row[1]),
                    });
                }
                144 => {
                    let output = l.output();
                    let (key, value) = output.split_at(l.f[25] as usize);
                    lines.push(SourceLine {
                        key: key.into(),
                        words: vec![SourceWord::Quoted(value.into())],
                        span: l.span(self, k),
                    });
                }
                145 => {
                    let (params, shape) = signatures.pop_front().unwrap();
                    self.names.vnext_mut().api_aliases.insert(
                        (l.name(l.f[10]), std::mem::take(&mut endpoint)),
                        name.clone(),
                    );
                    self.names
                        .vnext_mut()
                        .source_shapes
                        .insert(name.clone(), shape.clone());
                    file.sources.push(SourceDecl {
                        name: std::mem::take(&mut name),
                        params,
                        profile: SourceProfile::Shape,
                        shape,
                        lines: std::mem::take(&mut lines),
                        span: l.span(self, k),
                    });
                }
                0 => return Ok(()),
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
}
