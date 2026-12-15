impl Parser<'_> {
    pub(super) fn parse_indented_fn_body(&mut self) -> R<Expr> {
        let mut l = Loan::new(self)?;
        let mut stack = vec![];
        loop {
            let (s, k) = l.step(self, 25)?;
            match s {
                0 => return Ok(stack.pop().unwrap()),
                101 => stack.push(self.expr()?),
                124 => {
                    let body = Box::new(stack.pop().unwrap());
                    let value = Box::new(stack.pop().unwrap());
                    stack.push(Expr::Let {
                        name: l.name(k),
                        value,
                        body,
                        span: l.span(self, k),
                    });
                }
                125 => {
                    let other = Box::new(stack.pop().unwrap());
                    let yes = Box::new(stack.pop().unwrap());
                    let condition = Box::new(stack.pop().unwrap());
                    stack.push(Expr::Ternary(condition, yes, other, l.span(self, k)));
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
    pub(super) fn parse_assert_decl(&mut self) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut steps = vec![];
        let mut args = vec![];
        let mut positional = vec![];
        let mut values = vec![];
        let mut lhs = None;
        let mut rhs = None;
        let span = self.peek().span;
        loop {
            let (s, k) = l.step(self, 26)?;
            match (s, k) {
                (0, 94) => {
                    self.names.vnext_mut().asserts.push(AssertDecl {
                        lhs: lhs.take().unwrap(),
                        rhs,
                        span,
                    });
                    return Ok(());
                }
                (0, 96) => {
                    self.names
                        .vnext_mut()
                        .assert_scenarios
                        .push(AssertScenarioDecl {
                            component: l.name(l.f[11]),
                            args,
                            steps,
                            span,
                        });
                    return Ok(());
                }
                (112, _) => {
                    self.parse_paren_element_args(&l.name(k), &mut positional, &mut args)?;
                    l.f[5] = view_index(positional.len());
                }
                (101, _) | (113, _) => {
                    let child = |p: &mut Self| {
                        let prev = p.stop_before_strict_eq;
                        if s == 113 {
                            p.stop_before_strict_eq = true;
                        }
                        let result = p.expr();
                        p.stop_before_strict_eq = prev;
                        result
                    };
                    let expr = if l.f[20] == 2 {
                        self.discarding(child)?
                    } else {
                        child(self)?
                    };
                    match (s, k) {
                        (113, _) => lhs = Some(expr),
                        (101, 1) => values.push(expr),
                        _ => rhs = Some(expr),
                    }
                }
                (126, _) => {
                    let at = l.span(self, l.f[13]);
                    let step = if l.f[14] == NONE {
                        AssertStep::Expect {
                            span: at,
                            lhs: lhs.take().unwrap(),
                            rhs: rhs.take(),
                        }
                    } else {
                        AssertStep::Do {
                            span: at,
                            action: l.name(l.f[14]),
                            args: std::mem::take(&mut values),
                        }
                    };
                    if k != 2 {
                        steps.push(step);
                    }
                }
                _ => return Err(l.error(self, s, k, &[], positional.first().map(Expr::span))),
            }
        }
    }
    pub(super) fn parse_preview_decl(&mut self) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut options = vec![];
        let mut provides = vec![];
        let mut body = vec![];
        loop {
            let (s, k) = l.step(self, 27)?;
            match s {
                112 => self.parse_paren_element_args(&l.name(k), &mut vec![], &mut options)?,
                101 => {
                    let id = l.rows[l.f[19] as usize];
                    if k == 2 {
                        self.discarding(|p| p.expr())?;
                    } else {
                        provides.push(Binding {
                            name: l.name(id),
                            span: l.span(self, id),
                            expr: self.expr()?,
                        });
                    }
                }
                111 => body = self.view_rest()?,
                0 => {
                    let row = PreviewDecl {
                        name: l.name(k),
                        options,
                        provides,
                        body,
                        span: l.span(self, l.f[1]),
                    };
                    self.names.vnext_mut().previews.push(row);
                    return Ok(());
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
}
