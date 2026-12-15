impl Parser<'_> {
    pub(super) fn parse_style_vnext(&mut self, file: &mut File) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut types = vec![];
        let (mut attrs, mut reduced_motion) = (vec![], vec![]);
        loop {
            let (s, k) = l.step(self, 28)?;
            match s {
                108 => types.push(self.type_expr()?),
                130 => {
                    l.context = l.output();
                    (attrs, reduced_motion) =
                        self.parse_indented_style_rows_pub(&l.context, k != 0)?;
                    l.attrs(&attrs);
                }
                0 => {
                    file.styles.push(StyleDecl {
                        name: l.name(l.f[10]),
                        base: (l.f[14] != NONE).then(|| l.name(l.f[14])),
                        params: l.params(self, types, k),
                        attrs,
                        reduced_motion,
                        span: l.span(self, l.f[1]),
                    });
                    return Ok(());
                }
                _ => return Err(l.error(self, s, k, &attrs, None)),
            }
        }
    }
    pub(super) fn parse_indented_style_rows_pub(
        &mut self,
        owner: &str,
        allow_expr: bool,
    ) -> R<(Vec<Attr>, Vec<Attr>)> {
        let mut l = Loan::new(self)?;
        l.context = owner.into();
        l.f[7] = allow_expr as u32;
        let (mut attrs, mut reduced, mut nested) = (vec![], vec![], Vec::<Attr>::new());
        loop {
            let (s, k) = l.step(self, 29)?;
            if s == 0 {
                return Ok((attrs, reduced));
            }
            if s >= 400 {
                return Err(l.error(self, s, k, &[], None));
            }
            let disabled = l.f[20] == 2;
            let mut child = |p: &mut Self, a: &mut Vec<Attr>, r: &mut Vec<Attr>| -> R<()> {
                match s {
                    102 => a.extend(p.literal_line(owner)?),
                    103 => {
                        let name = l.name(k);
                        let span = l.span(p, k);
                        let value = p.attr_value()?;
                        let value = p.apply_physical_unit(value)?;
                        p.unquoted_unit(&name, &value)?;
                        p.record_extent(span);
                        a.push(Attr {
                            name,
                            value,
                            span,
                            written: true,
                        });
                    }
                    105 => p.state_part(&l.output(), k != 0, a)?,
                    131 => p.part(&l.output(), k != 0, a)?,
                    132 => p.parse_slate_style_when(owner, k != 0, r)?,
                    133 => {
                        nested = p.parse_indented_style_rows_pub(&l.output(), k != 0)?.0;
                        l.attrs(&nested);
                    }
                    134 => r.extend(p.parse_indented_style_rows_pub(&l.output(), k != 0)?.0),
                    135 => a.push(Attr {
                        name: l.output(),
                        ..nested[k as usize].clone()
                    }),
                    _ => unreachable!(),
                }
                Ok(())
            };
            if disabled {
                self.discarding(|p| child(p, &mut vec![], &mut vec![]))?
            } else {
                child(self, &mut attrs, &mut reduced)?
            }
        }
    }
}
