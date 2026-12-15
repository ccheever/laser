// The staged component is an ABI sink for child results. All dispatch,
// singleton checks, scope bounds and recovery decisions come from K.
#[derive(Default)]
struct Frame {
    component: Option<Box<Component>>,
    failure: Option<SyntaxError>,
}
impl Parser<'_> {
    pub(super) fn component(&mut self) -> R<Component> {
        self.decoded_component(39)
    }
    pub(super) fn members_block(&mut self) -> R<Component> {
        self.decoded_component(139)
    }
    fn decoded_component(&mut self, op: u32) -> R<Component> {
        let from = self.hidden.len();
        let mut d = Rows::parse(self, op, self.peek().span)?;
        let mut c = *d.frame.component.take().unwrap();
        let root = d.row(d.root);
        c.slot = root[4] != 0;
        if root[23] != NONE {
            let last = d.span(root[23]).line;
            for h in &mut self.hidden[from..] {
                h.lines = Some((c.span.line, last));
            }
        }
        Ok(c)
    }
}
impl Rows {
    #[inline(never)]
    fn member(p: &mut Parser, c: &mut Component, id: u32, start: u32, d: &Rows) -> R<()> {
        match id {
            20 | 21 => {
                let x = Self::run(p, 41, c.span, &c.name)?;
                let b = x.row(x.root);
                let name = x.word(b[0]);
                let span = x.span(b[2]);
                let mut expr = x.expression(b[1]);
                if b[4] != NONE {
                    let t = x.row(b[4]);
                    c.persist.push(Persist { name: x.word(t[0]), span: x.span(t[1]) });
                }
                if b[3] != NONE {
                    expr = Expr::Typed(Box::new(expr), x.ty(b[3]), span);
                }
                let binding = Binding { name, expr, span };
                if id == 20 { c.states.push(binding) } else { c.derives.push(binding) }
            }
            22 => c.resources.push(p.resource()?),
            23 => c.mutations.push(p.mutation()?),
            24 => c.actions.push(p.action(&c.name)?),
            25 => c.tasks.push(p.task()?),
            26 => c.sequences.push(p.sequence()?),
            27 => p.tool(c)?,
            28 | 29 | 30 | 128 | 129 => {
                let op = if id >= 128 { 204 } else { id - 28 + 201 };
                let x = Self::run(p, op, c.span, &c.name)?;
                for i in x.list(x.row(x.root)[0]) {
                    let r = x.row(i);
                    let name = x.word(r[0]);
                    let span = x.span(r[2]);
                    if id == 30 {
                        c.provides.push(Binding { name, expr: x.expression(r[1]), span })
                    } else {
                        let param = Param { name, ty: Some(x.ty(r[1])), span };
                        if id == 28 { c.props.push(param) } else { c.injects.push(param) }
                    }
                }
            }
            31 => p.names.vnext_mut().named_slots.entry(c.name.clone()).or_default().push(d.word(start)),
            32 => {
                c.view = p.view_block()?;
                c.anatomy.marks = crate::anatomy::take_marks(&mut c.view);
            }
            33 => c.params.list = p.params_section()?,
            34 => c.anatomy.parts = p.parts_section()?,
            35..=38 => p.parse_directional_member(c, &d.word(start))?,
            39 => p.parse_fragment_member(&c.name)?,
            40 => p.parse_chrome_member(&c.name)?,
            41 => c.derives.push(p.parse_query_member()?),
            42 => {
                let at = crate::members::Splice::after(c);
                c.members.lines.push(crate::members::MembersLine {
                    path: d.word(start + 1),
                    at,
                    span: d.span(start),
                });
            }
            43..=45 => c.properties.push(p.property_decl()?),
            46 => c.requires.push(p.requires_clause()?),
            _ => unreachable!("section {id}"),
        }
        Ok(())
    }
    #[inline(never)]
    fn component_request(&mut self, p: &mut Parser, child: u32) -> R<usize> {
        let arg = self.a[5];
        if child == 10 || child == 11 {
            let name = self.word(arg);
            let props = if child == 10 { p.parse_component_inline_params(&name)? } else { vec![] };
            let slot = p.names.vnext().and_then(|v| v.named_slots.get(&name)).is_some_and(|s| !s.is_empty());
            self.frame.component =
                Some(Box::new(Component { name, props, slot, span: self.span(0), ..Default::default() }));
            return Ok(slot as usize);
        }
        if child == 51 {
            return Err(self.frame.failure.take().unwrap());
        }
        let mut c = self.frame.component.take().unwrap();
        let mut value = 0;
        if child == 50 {
            if arg != NONE {
                p.hidden.push(Hidden {
                    name: self.word(arg + 1),
                    kind: self.word(arg),
                    component: Some(c.name.clone()),
                    lines: None,
                });
            }
            p.recovered.push(self.frame.failure.take().unwrap());
        } else if child >= 120 {
            let id = if matches!(child, 128 | 129) { child } else { child - 100 };
            p.discarding(|q| Self::member(q, &mut c.clone(), id, arg, self))?;
        } else if let Err(e) = Self::member(p, &mut c, child, arg, self) {
            if !(20..=27).contains(&child) {
                return Err(e);
            }
            self.frame.failure = Some(e);
            value = NONE as usize;
        }
        self.frame.component = Some(c);
        Ok(value)
    }
    fn binding_request(&mut self, p: &mut Parser, child: u32, component: &str, data: &mut Vec<u32>) -> R<usize> {
        use crate::ast::vnext::RefinementTarget;
        let arg = self.a[5];
        match child {
            60 => {
                p.parse_optional_refinement(RefinementTarget::State {
                    component: component.into(),
                    state: self.word(arg),
                })?;
            }
            61 => {
                let e = p.expr()?;
                data.push(matches!(e, Expr::None(_)) as u32);
                self.expr.push(e);
                return Ok(self.expr.len() - 1);
            }
            62 => {
                let mut e = Expr::Ident(self.word(arg), self.span(arg));
                p.record_expression(self.base + arg as usize, &mut e);
                self.expr.push(e);
                return Ok(self.expr.len() - 1);
            }
            63 => {
                p.parse_optional_refinement(RefinementTarget::Prop {
                    component: component.into(),
                    prop: self.word(arg),
                })?;
            }
            64 => {
                let e = p.expr()?;
                p.names.vnext_mut().prop_defaults.insert((component.into(), self.word(arg)), e);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
