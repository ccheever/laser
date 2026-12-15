use super::*;
include!("geometry.rs");

impl Default for ViewportGeometry {
    fn default() -> Self {
        Self::from_width_class(WidthClass::Compact)
    }
}
impl ViewportGeometry {
    pub const COMPACT_MAX_PX: u32 = 600;
    pub fn new(width_px: u32, dual_screen: bool) -> Self {
        Self {
            width_px,
            dual_screen,
            hinge: None,
        }
    }
    pub fn with_hinge(width: u32, dual: bool, x: u32, w: u32) -> Self {
        Self::with_separating_hinge(width, dual, false, x, w)
    }
    pub fn with_separating_hinge(width: u32, dual: bool, sep: bool, x: u32, w: u32) -> Self {
        let pos = k::route_hinge(width, dual as u32, sep as u32, x, w).unwrap();
        Self {
            width_px: width,
            dual_screen: dual,
            hinge: (pos != 0).then_some(HingeRect {
                x_px: pos,
                width_px: w,
            }),
        }
    }
    pub fn width_class(self) -> WidthClass {
        if k::route_regular(self.width_px).unwrap() {
            WidthClass::Regular
        } else {
            WidthClass::Compact
        }
    }
    pub fn from_width_class(w: WidthClass) -> Self {
        Self::new(
            k::route_default_width(w == WidthClass::Regular).unwrap(),
            false,
        )
    }
}
impl SplitSpec {
    pub fn is_open(self, g: ViewportGeometry) -> bool {
        k::route_is_open(g.width_px, self.min_width, g.dual_screen).unwrap()
    }
}

pub(super) fn tags(ps: &[StackPresentation]) -> Vec<u32> {
    ps.iter().map(|&p| p as u32).collect()
}
fn geom(g: ViewportGeometry) -> V {
    let h = g.hinge.unwrap_or(HingeRect {
        x_px: 0,
        width_px: 0,
    });
    json!({"width":g.width_px,"dual":g.dual_screen,"separating":g.hinge.is_some(),"x":h.x_px,"w":h.width_px})
}
fn splits(s: &[SplitSpec]) -> V {
    json!(s
        .iter()
        .map(|s| (s.route, s.width, s.min_width))
        .collect::<Vec<_>>())
}
fn rects(v: &V) -> Vec<ColumnRect> {
    let rows: Vec<(u8, u32, u32, bool)> = decode(v.clone());
    rows.into_iter()
        .map(|(column, x_px, width_px, visible)| ColumnRect {
            column,
            x_px,
            width_px,
            visible,
        })
        .collect()
}
pub fn compute_column_rects(
    x: u32,
    w: u32,
    specs: &[Option<u32>],
    g: ViewportGeometry,
    rtl: bool,
) -> Vec<ColumnRect> {
    let mut q = geom(g);
    q["op"] = json!("rects");
    q["offset"] = json!(x);
    q["outlet"] = json!(w);
    q["specs"] = json!(specs);
    q["rtl"] = json!(rtl);
    rects(&call(q))
}

pub fn project_stacks(t: &Table, r: &Router, p: &[StackPresentation]) -> Vec<ProjectedVisit> {
    project_stacks_for_width(t, r, p, WidthClass::Compact)
}
pub fn project_stacks_for_width(
    t: &Table,
    r: &Router,
    p: &[StackPresentation],
    w: WidthClass,
) -> Vec<ProjectedVisit> {
    project_stacks_for_viewport(t, r, p, &[], ViewportGeometry::from_width_class(w))
}
pub fn project_stacks_for_viewport(
    t: &Table,
    r: &Router,
    p: &[StackPresentation],
    s: &[SplitSpec],
    g: ViewportGeometry,
) -> Vec<ProjectedVisit> {
    let mut q = geom(g);
    q["op"] = json!("project");
    q["table"] = json!(t);
    q["router"] = json!(r);
    q["splits"] = splits(s);
    q["presentations"] = json!(tags(p));
    let result: V = call(q);
    type Row = (u64, u32, u32, u32, u8, Option<u64>, usize, bool, bool);
    use StackPresentation::*;
    decode::<Vec<Row>>(result[0].clone())
        .into_iter()
        .map(
            |(visit_id, route, presented_stack, order, column, modal_group, tag, is_top, inert)| {
                ProjectedVisit {
                    visit_id,
                    route,
                    presented_stack,
                    order,
                    column,
                    modal_group,
                    presentation: [Push, Sheet, FullScreen, ModalOnCompact][tag],
                    is_top,
                    inert,
                }
            },
        )
        .collect()
}
pub fn active_split_layout(
    r: &Router,
    rows: &[ProjectedVisit],
    s: &[SplitSpec],
    g: ViewportGeometry,
    x: u32,
    w: u32,
    rtl: bool,
    placeholder: bool,
) -> ActiveSplitLayout {
    let mut q = geom(g);
    q["op"] = json!("layout");
    q["router"] = json!(r);
    q["splits"] = splits(s);
    q["offset"] = json!(x);
    q["outlet"] = json!(w);
    q["rtl"] = json!(rtl);
    q["placeholder"] = json!(placeholder);
    q["projected"] = json!(rows
        .iter()
        .map(|r| (
            r.visit_id,
            r.route,
            r.presented_stack,
            r.order,
            r.column,
            r.modal_group,
            r.presentation as u32,
            r.is_top,
            r.inert
        ))
        .collect::<Vec<_>>());
    let result: V = call(q);
    ActiveSplitLayout {
        columns: rects(&result[1]),
        placeholder: decode(result[2].clone()),
        active_start: decode(result[3].clone()),
        active_end: decode(result[4].clone()),
    }
}
