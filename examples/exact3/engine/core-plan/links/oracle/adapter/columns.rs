use crate::cp_port::ffi as k;

fn tag(v: Option<&exact_plan::Value>) -> u32 {
    use exact_plan::Value as V;
    match v {
        None => 0,
        Some(V::Bool(_)) => 1,
        Some(V::Number(_)) => 2,
        Some(v) if v.as_str().is_some() => 3,
        Some(V::Option(None)) => 5,
        Some(V::Option(Some(_))) => 6,
        _ => 4,
    }
}

fn publish(
    store: &'static Link,
    turn: &mut exact_core::Turn<'_>,
    id: exact_core::SlotId,
    column: u16,
    kind: Kind,
    value: Option<&exact_plan::Value>,
) -> Result<bool, exact_core::CoreFault> {
    use exact_core::scene_delta::Operand;
    use exact_plan::Value as V;
    let inner = match value {
        Some(V::Option(v)) => v.as_deref(),
        _ => value,
    };
    let t = k::cp_links_operand(tag(value), tag(inner)).unwrap();
    let text = inner.and_then(V::as_str).unwrap_or_default();
    let n = match inner {
        Some(V::Number(n)) => *n,
        _ => 0.0,
    };
    let operand = match t {
        0 => None,
        1 => Some(Operand::Bool(matches!(inner, Some(V::Bool(true))))),
        2 => Some(Operand::Number(n)),
        3 => Some(Operand::Text(text)),
        4 => Some(Operand::Other),
        _ => unreachable!(),
    };
    let accepted = turn.set_column(store, id, column, kind, operand)?;
    let mut row = [0; 4];
    assert_eq!(
        k::cp_publish(
            column.into(),
            t,
            accepted,
            n.to_bits(),
            text.as_bytes(),
            &mut row
        )
        .unwrap(),
        0
    );
    let [op, present, x, y] = row;
    let scalar = (present == 1).then_some(x);
    match op {
        0 => {}
        1 => turn.set_svg_view_box(id, scalar.map(|a| (f32::from_bits(a), f32::from_bits(y))))?,
        2 => turn.set_textarea_rows(id, scalar)?,
        3 | 4 => turn.set_table_span(id, op == 4, scalar)?,
        _ => unreachable!(),
    }
    Ok(accepted)
}

fn unset_line(prop: u16) -> String {
    let mut buf = [0; 128];
    let n = k::cp_links_unset_line(prop.into(), &mut buf).unwrap();
    assert!(n > 0);
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

fn read(p: &exact_core::scene_delta::Properties, flags: u32, masks: [u32; 2]) -> [u32; 3] {
    let mut data = Vec::new();
    if let Some(s) = p.carried() {
        s.encode(&mut data)
    } else {
        data.extend([0, 0])
    }
    let mut output = [0; 3];
    assert_eq!(
        k::cp_links_state(&data, flags, masks[0], masks[1], &mut output).unwrap(),
        0
    );
    output
}
fn flags(p: &exact_core::scene_delta::Properties, f: u32, m: [u32; 2]) -> u32 {
    read(p, f, m)[0]
}
fn state(p: &exact_core::scene_delta::Properties) -> (u32, u32) {
    let [_, bits, value] = read(p, 0, [0, 0]);
    (bits, value)
}

pub fn carried_kind(id: u16) -> Option<Kind> {
    from_kind(k::cp_carried_kind(id.into()).unwrap())
}

pub(super) fn from_kind(kind: u32) -> Option<Kind> {
    match kind {
        0 => Some(Kind::Str),
        1 => Some(Kind::Bool),
        2 => Some(Kind::Int),
        3 => Some(Kind::Float),
        255 => None,
        _ => unreachable!(),
    }
}

pub(crate) fn column(b: &BindingsRow, columns: Option<&'static ColumnLink>) -> Option<Lower> {
    let prop = b.kind == BindingKind::Prop;
    if !k::cp_column(prop, columns.is_some(), 0).unwrap() {
        return None;
    }
    let kind = (columns.unwrap().kind)(b.id);
    k::cp_column(prop, true, kind.map_or(255, |v| v as u32))
        .unwrap()
        .then(|| Lower::Column(b.id, kind.unwrap()))
}

pub(crate) fn rule_of(b: &BindingsRow, columns: Option<&'static ColumnLink>) -> Option<Lower> {
    let key = binding_name(b);
    let supported = support::lookup(&key);
    if k::cp_links_rule_of(supported.is_some(), false).unwrap() == 0 {
        return supported;
    }
    let terminal = crate::terminal_style(&key);
    match k::cp_links_rule_of(false, terminal.is_some()).unwrap() {
        1 => terminal,
        2 => column(b, columns),
        _ => unreachable!(),
    }
}

fn scan(p: &Plan, authored_only: bool) -> bool {
    let mut cursor = [0; 2];
    let mut answer = 0;
    loop {
        let request = k::cp_links_scan(
            authored_only,
            p.bindings.len().try_into().unwrap(),
            p.nodes.len().try_into().unwrap(),
            answer,
            &mut cursor,
        )
        .unwrap();
        let i = cursor[1];
        answer = match request {
            0 => return false,
            1 => return true,
            2 => crate::lists::uses_window(p) as u32,
            3 => match rule_of(&p.binding(exact_plan::BindingsId(i)), Some(&COLUMNS)) {
                None => 0,
                Some(Lower::Column(..)) => 1,
                Some(_) => 2,
            },
            4 => crate::theme::dynamic_text_input_type(p, &p.binding(exact_plan::BindingsId(i)))
                as u32,
            5 => {
                (crate::sites::form_control(p, &p.node(exact_plan::NodesId(i)))
                    == Some(exact_core::layout_seam::LayoutKind::Range)) as u32
            }
            _ => unreachable!(),
        };
    }
}

fn authored_columns(p: &Plan) -> bool {
    scan(p, true)
}
pub fn needs_columns(p: &Plan) -> bool {
    scan(p, false)
}

fn admission(p: &Plan, a: &mut Admission, tabbed: bool) {
    let mut last = 0;
    let mut reply = 0;
    loop {
        let request = k::cp_links_admission(tabbed, last, reply).unwrap();
        last = request as u32;
        let count = (request >> 32) as usize;
        reply = 0;
        match last {
            0 => return,
            1 => a
                .missing
                .retain(|key, _| !k::cp_links_remove(key.as_bytes(), false).unwrap()),
            2 => reply = authored_columns(p) as u32,
            3 => reply = panels::deferred(p).try_into().unwrap(),
            4 => a.count("navigation.tab-panel".into(), count, false),
            5 => {
                a.missing.remove("navigation.tab-panel");
            }
            6 => reply = crate::tabs::unwrapped_panels(p).try_into().unwrap(),
            7 => a.count("navigation.tab-panel-role".into(), count, false),
            _ => unreachable!(),
        }
    }
}

fn admit(p: &Plan, a: &mut Admission) {
    admission(p, a, false)
}

fn admit_tabbed(p: &Plan, a: &mut Admission) {
    admission(p, a, true)
}
