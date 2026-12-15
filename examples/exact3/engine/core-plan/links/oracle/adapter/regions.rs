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
                    p.surface == "terminal" || crate::IMAGE_NODES,
                    columns.is_some(),
                    b.kind == exact_plan::BindingKind::Style,
                    b.id.into(),
                    lower_tag(rule),
                    facts,
                    answers,
                )
                .unwrap();
                let field = || rule.unwrap().field(b.written).unwrap();
                let answer = match cmd {
                    0 => return Ok(None),
                    1 => return Err("regions.arm-bindings"),
                    2 => return Err("regions.style-binding.computed"),
                    3 => return Ok(Some(field())),
                    4 => return Ok(crate::theme::dynamic_control_field(p, b)),
                    5 => {
                        return Ok(Some(match rule.unwrap() {
                            Lower::Paint(id) => Field::HostStyle(id),
                            Lower::PlaceholderColour => Field::HostStyle(b.id),
                            _ => unreachable!(),
                        }));
                    }
                    6 => {
                        return Ok(Some(
                            Field::border(b.id, rule.unwrap().style().unwrap(), b.written)
                                .unwrap_or_else(field),
                        ));
                    }
                    7 => {
                        return Ok(Some(Field::String(
                            exact_core::scene_delta::StringProperty::ImageSource,
                        )));
                    }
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
    let make = match k::cp_links_lower(false, template.is_some(), false, false).unwrap() {
        3 => template.unwrap(),
        4 => shape::<false, ROWS>,
        _ => unreachable!(),
    };
    let prepared = make(p, styles, columns);
    match k::cp_links_lower(false, template.is_some(), true, prepared.is_err()).unwrap() {
        0 => Err(prepared.err().unwrap().into()),
        2 => Ok(Box::new(prepared.unwrap().lower_forest(p, body)?)),
        _ => unreachable!(),
    }
}
