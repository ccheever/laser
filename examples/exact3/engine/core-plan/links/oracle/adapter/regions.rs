use crate::cp_port::ffi as k;

pub(crate) fn in_forest(
    p: &Plan,
    span: Option<Interval<NodesId>>,
    mut node: exact_plan::NodesRow,
) -> bool {
    loop {
        let contains = span.is_some_and(|s| s.contains(node.parent, node.order));
        match k::cp_links_forest_step(
            span.is_some(),
            node.arm.is_some(),
            contains,
            node.parent.is_some(),
        )
        .unwrap()
        {
            0 => return false,
            1 => return true,
            2 => node = p.node(node.parent.unwrap()),
            _ => unreachable!(),
        }
    }
}

fn lower_tag(rule: Option<Lower>) -> u32 {
    match rule {
        Some(Lower::Metadata) => 0,
        Some(Lower::Literal) => 1,
        Some(Lower::Property(_)) => 2,
        Some(Lower::ControlType) => 3,
        Some(Lower::PlaceholderColour) => 4,
        Some(Lower::Paint(_)) => 5,
        Some(Lower::Node(_)) => 6,
        Some(Lower::Style(_)) => 7,
        Some(Lower::Column(..)) => 8,
        None => 9,
    }
}
// Convert a tagged K result to the borrowed core type without
// calling Rust's field selection or border conversion helpers.
fn materialize(cmd: u32, rule: Option<Lower>, id: u16, written: bool) -> Field {
    let (payload, extra) = match rule {
        Some(Lower::Style(p)) => (p.0, 0),
        Some(Lower::Paint(n)) => (n, 0),
        Some(Lower::Column(n, kind)) => (n, kind as u32),
        _ => (0, 0),
    };
    let mut dst = [0; 3];
    assert_eq!(
        k::cp_links_field(
            cmd,
            lower_tag(rule),
            id.into(),
            payload.into(),
            extra,
            written,
            &mut dst
        )
        .unwrap(),
        0
    );
    let [tag, index, second] = dst;
    match (tag, rule) {
        (0, _) => Field::HostStyle(index as u16),
        (1, _) => Field::Border {
            ordinal: index as u16,
            property: second as u8,
        },
        (5, _) => Field::Style(exact_core::style_ir::StylePropId(index as u16), second != 0),
        (6, _) => Field::String(match index {
            10 => exact_core::scene_delta::StringProperty::ImageSource,
            _ => unreachable!(),
        }),
        (7, _) => Field::Column(index as u16, crate::columns::from_kind(second).unwrap()),
        (8, Some(Lower::Property(f))) => f,
        _ => unreachable!(),
    }
}

pub(crate) fn shape<const LISTS: bool, const ROWS: u32>(
    p: &Plan,
    unit: Option<&crate::StyleUnit>,
    columns: Option<&'static crate::ColumnLink>,
) -> Result<Template, &'static str> {
    let scopes = if k::cp_links_components(ROWS).unwrap() {
        component_scopes(p)
    } else {
        Vec::new()
    };
    Template::declared(
        p,
        scopes,
        |n| selected_layout_kind::<LISTS, ROWS>(p, n),
        |b| {
            let mut rule = None;
            let mut facts = 0;
            let mut answers = 0;
            loop {
                let cmd = k::cp_links_shape(
                    ROWS,
                    LISTS,
                    k::cp_links_images(p.surface.as_bytes(), crate::IMAGE_NODES).unwrap(),
                    columns.is_some(),
                    b.kind == exact_plan::BindingKind::Style,
                    b.id.into(),
                    lower_tag(rule),
                    facts,
                    answers,
                )
                .unwrap();
                let answer = match cmd {
                    0 => return Ok(None),
                    1 => return Err("regions.arm-bindings"),
                    2 => return Err("regions.style-binding.computed"),
                    3 | 5 | 6 | 7 => return Ok(Some(materialize(cmd, rule, b.id, b.written))),
                    4 => return Ok(crate::theme::dynamic_control_field(p, b)),
                    8 => crate::code::Scan::default().literal(p.code(b.expr)).is_ok(),
                    9 => {
                        rule = crate::rule_of(b, columns);
                        rule.is_some()
                    }
                    10 => super::literal_value(p, b).is_some(),
                    11 => unit.and_then(|u| u.prepare(p, b, true)).is_some(),
                    12 => super::code::guarded_values::<ROWS>(p, b, |v| {
                        crate::baked::region_value(p, b, rule.unwrap().style().unwrap(), &v, unit)
                    })
                    .is_some(),
                    13 => super::code::guarded_values::<ROWS>(p, b, |_| Some(())).is_some(),
                    14 => unit.and_then(|u| u.prepare(p, b, false)).is_some(),
                    15 => super::support::unread_style::<ROWS>(b.id),
                    _ => unreachable!(),
                };
                assert_eq!(facts & (1 << cmd), 0);
                facts |= 1 << cmd;
                answers |= (answer as u32) << cmd;
            }
        },
    )
}

pub(super) fn check<const LISTS: bool, const ROWS: u32>(
    p: &Plan,
    styles: Option<&crate::StyleUnit>,
    columns: Option<&'static crate::ColumnLink>,
) -> Result<(), &'static str> {
    let template = shape::<LISTS, ROWS>(p, styles, columns);
    match k::cp_links_lower(true, false, true, template.is_err()).unwrap() {
        0 => Err(template.err().unwrap()),
        1 => Ok(drop(template)),
        _ => unreachable!(),
    }
}

pub(super) fn lower<const ROWS: u32>(
    p: &Plan,
    body: crate::BodyLink,
    styles: Option<&'static crate::StyleUnit>,
    columns: Option<&'static crate::ColumnLink>,
    template: Option<RegionTemplate>,
) -> Result<Box<dyn Any>, String> {
    let prepared = match k::cp_links_lower(false, template.is_some(), false, false).unwrap() {
        3 => template.unwrap()(p, styles, columns),
        4 => shape::<false, ROWS>(p, styles, columns),
        _ => unreachable!(),
    };
    match k::cp_links_lower(false, template.is_some(), true, prepared.is_err()).unwrap() {
        0 => Err(prepared.err().unwrap().into()),
        2 => Ok(Box::new(prepared.unwrap().lower_forest(p, body)?) as Box<dyn Any>),
        _ => unreachable!(),
    }
}
