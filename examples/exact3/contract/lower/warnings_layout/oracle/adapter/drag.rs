use exact_kernel_style::{
    BorderStyle, Dimension, NodeType, RowValue, StyleCodec, StyleId, StyleProps, StyleValue,
};

// Ordered kernel properties. Each setter query is independent. No effective
// property, path or warning state is retained between service calls.
const PROPS: &[StyleId] = {
    use StyleId::*;
    &[
        Display,
        Rotate,
        Scale,
        TranslatePercent,
        Translate,
        Width,
        Height,
        BoxSizing,
        TransformOrigin,
        MarginTop,
        MarginRight,
        MarginBottom,
        MarginLeft,
        Top,
        Right,
        Bottom,
        Left,
        OverflowX,
        OverflowY,
        PaddingTop,
        PaddingRight,
        PaddingBottom,
        PaddingLeft,
        BorderWidthTop,
        BorderWidthRight,
        BorderWidthBottom,
        BorderWidthLeft,
        BorderStyleTop,
        BorderStyleRight,
        BorderStyleBottom,
        BorderStyleLeft,
    ]
};
fn kernel_row(id: StyleId, s: &StyleProps) -> (u32, u32, u32) {
    use StyleId::*;
    let (a, b) = match id {
        Display => (u32::from(s.display == exact_kernel_style::Display::None), 0),
        Rotate => (s.rotate.to_bits(), 0),
        Scale => (s.scale.to_bits(), 0),
        TranslatePercent => (
            s.translate_percent.x.to_bits(),
            s.translate_percent.y.to_bits(),
        ),
        Translate => (s.translate.x.to_bits(), s.translate.y.to_bits()),
        BoxSizing => (
            u32::from(s.box_sizing == exact_kernel_style::BoxSizing::BorderBox),
            0,
        ),
        TransformOrigin => (s.transform_origin.centred().into(), 0),
        OverflowX => (
            u32::from(s.overflow_x == exact_kernel_style::Overflow::Hidden),
            0,
        ),
        OverflowY => (
            u32::from(s.overflow_y == exact_kernel_style::Overflow::Hidden),
            0,
        ),
        BorderWidthTop => (s.border_width_top.to_bits(), 0),
        BorderWidthRight => (s.border_width_right.to_bits(), 0),
        BorderWidthBottom => (s.border_width_bottom.to_bits(), 0),
        BorderWidthLeft => (s.border_width_left.to_bits(), 0),
        BorderStyleTop | BorderStyleRight | BorderStyleBottom | BorderStyleLeft => {
            let style = match id {
                BorderStyleTop => s.border_style_top,
                BorderStyleRight => s.border_style_right,
                BorderStyleBottom => s.border_style_bottom,
                _ => s.border_style_left,
            };
            (
                match style {
                    BorderStyle::None => 0,
                    BorderStyle::Hidden => 1,
                    _ => 2,
                },
                0,
            )
        }
        _ => {
            return match s.get(id) {
                RowValue::Dimension(Dimension::Points(v)) => (1, v.to_bits(), 0),
                RowValue::Dimension(Dimension::Percent(v)) => (2, v.to_bits(), 0),
                RowValue::Dimension(Dimension::Auto) => (3, 0, 0),
                RowValue::Dimension(_) => (4, 0, 0),
                _ => (5, 0, 0),
            };
        }
    };
    (0, a, b)
}
impl Tree {
    fn prop(&mut self, phase: u32, id: StyleId, expr: Option<&Expr>) {
        let Some(slot) = PROPS.iter().position(|v| *v == id) else {
            return;
        };
        let at = Span::default();
        self.open(phase, "", at, word(slot), 0);
        // Project both the expression kind and the library responses.
        if let Some(e) = expr {
            self.expr(e);
            let mut candidates = vec![];
            if let Expr::Str(s, _) = e {
                candidates.push((79, StyleValue::Text(s.as_str().into())));
                candidates.push((80, StyleValue::Auto));
                self.rows[self.parent][11] = u32::from(id.codec() == StyleCodec::Enum);
            } else if let Expr::None(_) = e {
                candidates.push((79, StyleValue::Text("unset".into())));
            } else if let Some(n) = crate::values::numeric_literal(e) {
                candidates.push((79, StyleValue::Number(n)));
            }
            for (kind, v) in candidates {
                let mut s = StyleProps::default();
                let flags = u32::from(
                    matches!(&v,StyleValue::Text(t) if exact_kernel_style::style::theme::names(t.trim())),
                ) | u32::from(exact_kernel_style::style::metrics::of(id, &v).is_some())
                    << 1
                    | u32::from(v.unsets(id)) << 2
                    | u32::from(s.set_dynamic(id, &v).is_err()) << 3
                    | u32::from(s.relative.get(id).is_some()) << 4;
                self.open(kind, "", at, flags, 0);
                let (ty, x, y) = kernel_row(id, &s);
                self.leaf(81 + ty, "", at, x, y);
                self.close();
            }
        }
        self.close();
    }
    pub(super) fn drag_input(class: &[Attr], attrs: &[Attr]) -> Self {
        let mut t = Self::new();
        // Keep the two sources separate. Return ordinals into [direct, class].
        for (kind, list, base) in [(16, attrs, 0), (70, class, attrs.len())] {
            t.open(kind, "", Span::default(), 0, 0);
            for (j, a) in list.iter().enumerate() {
                t.leaf(20, &a.name, a.span, 0, word(base.checked_add(j).unwrap()));
            }
            t.close();
        }
        t
    }
    // Project the unselected service answers for each candidate stream.
    fn drag_services(&mut self, kind: u32, rows: &[Attr]) {
        self.open(kind, "", Span::default(), 0, 0);
        for a in rows {
            let state = contract_syntax::state::state_of(&a.name);
            let values = crate::shorthands::style_values(&a.name, &a.value);
            self.open(
                77,
                &a.name,
                a.span,
                u32::from(state.is_some()),
                u32::from(values.is_err()),
            );
            for (id, v) in values.into_iter().flatten() {
                self.prop(72, id, Some(&v));
            }
            for id in crate::tags::rows(a) {
                self.prop(73, id, None);
            }
            if let Some((_, name)) = state {
                let row = Attr {
                    name: name.into(),
                    ..a.clone()
                };
                for id in crate::tags::rows(&row) {
                    self.prop(74, id, None);
                }
            }
            self.close();
        }
        self.close();
    }
    pub(super) fn drag(
        view: &[Node],
        styles: &[StyleDecl],
        order: fn(&[Attr], &[Attr]) -> Vec<Attr>,
    ) -> Self {
        let mut t = Self::new();
        let initial = StyleProps::default();
        for &id in PROPS {
            let (ty, x, y) = kernel_row(id, &initial);
            t.leaf(81 + ty, "", Span::default(), x, y);
        }
        t.drag_nodes(view, styles, order);
        t
    }
    fn drag_nodes(
        &mut self,
        view: &[Node],
        styles: &[StyleDecl],
        order: fn(&[Attr], &[Attr]) -> Vec<Attr>,
    ) {
        for n in view {
            match n {
                Node::Element {
                    tag,
                    attrs,
                    children,
                    span,
                    ..
                } => {
                    self.open(1, tag, *span, 0, 0);
                    if let Some(t) = crate::tags::tag(tag) {
                        let defaults: Vec<_> = t
                            .fixed_styles
                            .iter()
                            .map(|(id, v)| (*id, Expr::Str((*v).into(), Span::default())))
                            .collect();
                        if let Ok(class) = crate::class::rows(
                            attrs,
                            &|name| {
                                styles
                                    .iter()
                                    .find(|s| s.name == name)
                                    .map(|s| s.attrs.as_slice())
                            },
                            &defaults,
                        ) {
                            let class = class.map(|x| x.1).unwrap_or_default();
                            self.open(70, "", *span, u32::from(t.node_type == NodeType::View), 0);
                            self.attrs(&class);
                            self.close();
                            self.attrs(attrs);
                            let rows = order(&class, attrs);
                            self.rows[self.parent][11] = match crate::grouped::style(tag, &rows) {
                                Ok(None) => 0,
                                Ok(Some(_)) => 1,
                                Err(_) => 2,
                            };
                            for (id, e) in defaults {
                                self.prop(71, id, Some(&e))
                            }
                            self.drag_services(75, &rows);
                            if let Ok(Some(boxed)) = crate::box_transform::lower(tag, false, &rows)
                            {
                                self.drag_services(76, &boxed);
                            }
                        }
                    }
                    self.drag_nodes(children, styles, order);
                    self.close();
                }
                Node::Use { children, span, .. } => {
                    self.open(2, "", *span, 0, 0);
                    self.drag_nodes(children, styles, order);
                    self.close();
                }
                _ => {
                    for list in n.child_lists() {
                        self.drag_nodes(list, styles, order)
                    }
                }
            }
        }
    }
}
