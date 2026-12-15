use contract_syntax::{Node, StyleDecl};

impl Tree {
    pub(super) fn styles(&mut self, styles: &[StyleDecl]) {
        for s in styles {
            self.open(21, &s.name, s.span, 0, 0);
            self.attrs(&s.attrs);
            self.close();
        }
    }
    pub(super) fn view(&mut self, view: &[Node]) {
        self.nodes(view, None);
    }
    pub(super) fn nodes(&mut self, view: &[Node], lowered: Option<&super::TextStyles>) {
        for n in view {
            let (kind, name, tag) = match n {
                Node::Element { tag, instance, .. } => (1, tag.as_str(), *instance),
                Node::Use { name, .. } => (2, name.as_str(), 0),
                Node::When { tag, .. } => (3, "", *tag),
                Node::Each { tag, var, .. } => (4, var.as_str(), *tag),
                Node::Match { tag, some, .. } => (5, some.0.as_str(), *tag),
                Node::MatchArms { tag, .. } => (6, "", *tag),
                Node::Let { name, .. } => (7, name.as_str(), 0),
                Node::WithStyle { .. } => (8, "", 0),
                Node::Section { name, .. } => (9, name.as_str(), 0),
                Node::Empty(..) => (10, "", 0),
                Node::Children { .. } => (11, "", 0),
                Node::Hole(..) => (12, "", 0),
                Node::Slot { .. } => (13, "", 0),
            };
            self.open(kind, name, n.span(), tag, 0);
            match n {
                Node::Element {
                    attrs,
                    positional,
                    tag,
                    span,
                    instance,
                    ..
                } => {
                    let t = crate::tags::tag(tag);
                    self.rows[self.parent][11] =
                        u32::from(t.is_some_and(|t| t.node_type.is_metadata()))
                            | (u32::from(contract_syntax::input_control(tag, attrs).is_some())
                                << 1);
                    for e in positional {
                        self.expr(e);
                    }
                    self.attrs(attrs);
                    if let Some(style) =
                        lowered.and_then(|l| l.get(&(*span, *instance, tag.clone())))
                    {
                        if let Some(style) = style {
                            let tri = |x: Option<bool>| x.map_or(0, |v| if v { 2 } else { 1 });
                            self.open(
                                24,
                                "",
                                *span,
                                tri(style.native),
                                tri(style.parent_horizontal_flex),
                            );
                            self.attrs(&style.layout);
                            if let Some(font) = &style.font {
                                self.open(25, "", *span, 0, 0);
                                self.attrs(std::slice::from_ref(font));
                                self.close();
                            }
                            self.close();
                        } else {
                            self.leaf(23, "", *span, 0, 0)
                        }
                    }
                }
                Node::WithStyle { attrs, .. } | Node::Use { args: attrs, .. } => self.attrs(attrs),
                Node::Section { attrs, when, .. } => {
                    self.attrs(attrs);
                    if let Some(e) = when {
                        self.expr(e)
                    }
                }
                _ => {
                    for e in n.exprs() {
                        self.expr(e)
                    }
                }
            }
            for (j, (list, names)) in n.scoped_child_lists().enumerate() {
                self.open(14, "", n.span(), word(j), 0);
                for name in names.iter() {
                    self.leaf(15, name, n.span(), 0, 0)
                }
                let saved = self.child_scope(n, j);
                self.nodes(list, lowered);
                if let Some(old) = saved {
                    self.scope.as_mut().unwrap().0 = old;
                }
                self.close();
            }
            self.close();
        }
    }
}

impl Tree {
    pub(super) fn axis(defaults: &[(exact_kernel_style::StyleId, &str)], rows: &[Attr]) -> Self {
        use exact_kernel_style::StyleId;
        let mut t = Self::new();
        for (id, v) in defaults {
            let name = match *id {
                StyleId::Display => "display",
                StyleId::FlexDirection => "flex-direction",
                _ => continue,
            };
            t.open(22, name, Span::default(), 0, 0);
            t.leaf(31, v, Span::default(), 0, 0);
            t.close();
        }
        t.attrs(rows);
        t
    }
    // Raw service replies from outside this group. Callers keep the typed
    // input and the service result together through the loan.
    fn services(&mut self, a: &Attr) {
        use exact_kernel_style::style::relative::{Unit, parse};
        use exact_kernel_style::{Dimension, StyleId, StyleValue};
        let at = a.span;
        let e = &a.value;
        let name = contract_syntax::state::state_of(&a.name).map_or(a.name.as_str(), |x| x.1);
        let bare = name.strip_prefix("-exact-").unwrap_or(name);
        let event = exact_plan::EventKind::from_name(bare).is_some();
        let handler = matches!(
            crate::tags::attr(bare),
            Some(crate::tags::AttrTarget::Handler(_))
        );
        if event || handler || name != a.name {
            self.leaf(60, name, at, event.into(), handler.into());
        }
        match a.name.as_str() {
            "flex" => {
                if let Some((g, s, b)) = crate::values::flex_longhands(e) {
                    self.open(50, "", at, 0, 0);
                    self.expr(&Expr::Number(g, at));
                    self.expr(&Expr::Number(s, at));
                    self.expr(&Expr::Str(b, at));
                    self.close();
                }
            }
            "flex-grow" | "flex-shrink" => {
                if let Some(n) = crate::values::numeric_literal(e) {
                    self.leaf(51, "", at, n.to_bits() as u32, (n.to_bits() >> 32) as u32);
                }
            }
            "columns" => {
                for j in 0..2 {
                    self.open(56 + j, "", at, 0, 0);
                    if let Ok(v) = crate::shorthands::component(e, "columns", j as usize) {
                        if let Expr::Str(s, _) = &v {
                            self.rows[self.parent][10] =
                                StyleValue::text_unsets(s, StyleId::ColumnWidth).into();
                        }
                        self.expr(&v);
                    }
                    self.close();
                }
            }
            _ => {}
        }
        if crate::tags::rows(a)
            .into_iter()
            .any(crate::fields::disables)
        {
            self.rows[self.parent][11] |= 1;
        }
        if matches!(
            a.name.as_str(),
            "font" | "font-size" | "width" | "min-width" | "max-width" | "column-width"
        ) {
            let size;
            let source = if a.name == "font" {
                size = crate::shorthands::component(e, "font", 1).ok();
                self.open(52, "", at, 0, 0);
                if let Some(v) = &size {
                    self.expr(v)
                }
                self.close();
                size.as_ref()
            } else {
                Some(e)
            };
            if let Some(Expr::Str(s, _)) = source {
                let mut flags = 0;
                for (i, key) in [StyleId::ColumnWidth, StyleId::MinWidth, StyleId::FontSize]
                    .into_iter()
                    .enumerate()
                {
                    flags |= u32::from(StyleValue::text_unsets(s, key)) << i;
                }
                self.leaf(55, "", at, flags, 0);
                if let Some(Dimension::Points(n)) = Dimension::parse_calc(&format!("calc({s})")) {
                    self.leaf(53, "", at, n.to_bits(), 0);
                }
                if let Some((unit, n)) = parse(s) {
                    let tag = match unit {
                        Unit::Em => 1,
                        Unit::Rem => 2,
                        Unit::TextStyle(_) => 3,
                        Unit::Ramp(_) => 4,
                        _ => 5,
                    };
                    self.leaf(54, "", at, tag, n.to_bits());
                }
            }
        }
    }
}

impl Tree {
    pub(super) fn route(
        &mut self,
        route: (&str, &[Attr]),
        children: &[Node],
        prior: &[LowerError],
    ) {
        self.open(16, route.0, Span::default(), 0, 0);
        self.attrs(route.1);
        self.open(14, "", Span::default(), 0, 0);
        self.view(children);
        self.close();
        self.close();
        for e in prior {
            self.leaf(17, e.id, e.span, 0, 0)
        }
    }
}
