extern crate event_bindings as k;
use crate::{expr, plan::Plan, projection::props};
use exact_kernel_style::PropId;
use exact_plan::Value;

fn arms(p: &Plan, site: usize) -> Vec<u32> {
    let mut result = vec![];
    for arm in props::idref::arms(p, site) {
        let id = p.arm(arm).region;
        let r = p.region(id);
        let scope = props::site_scope(p, r.parent, r.arm);
        let (tag, payload) = match expr::constant(p, r.subject, &scope) {
            Some(Value::Bool(b)) => (1, b as u32),
            Some(Value::List(xs)) => (2, xs.len() as u32),
            _ => (0, 0),
        };
        let mut ids = r.arms.iter().map(|a| a.0);
        let mut ops = [u32::MAX; 4];
        let (mut bits, mut callee, mut len) = (0, 0, 0);
        for (at, op) in exact_plan::bytecode::instructions(p.code(r.subject))
            .take(4)
            .enumerate()
        {
            len += 1;
            if let Ok(op) = op {
                ops[at] = op.op as u32;
                if at == 0 {
                    bits = op.number.to_bits();
                }
                if at == 1 {
                    callee = op.args[0];
                }
            }
        }
        let value = k::web_focus_arm(
            r.kind as u32,
            arm.0,
            ids.next().unwrap_or(u32::MAX),
            ids.next().unwrap_or(u32::MAX),
            tag,
            payload,
            &ops[..len],
            callee,
            bits,
        )
        .unwrap();
        result.extend([id.0, r.kind as u32, value]);
    }
    result
}
fn included(p: &Plan, site: usize) -> bool {
    let node = p.node(exact_plan::NodesId(site as u32));
    crate::regions::included(p, node.parent, node.arm)
}
pub(crate) fn reachable(p: &Plan, site: usize) -> bool {
    k::web_focus_reachable(included(p, site) as u32, &arms(p, site)).unwrap()
}
pub(crate) fn validate(
    p: &Plan,
    from: Option<usize>,
    id: &str,
    command: &str,
) -> Result<(), String> {
    if from.is_some_and(|i| !reachable(p, i)) {
        return Ok(());
    }
    let origin = from.map_or_else(Vec::new, |i| arms(p, i));
    let aliases = p.facts.dialog_row_ids.borrow();
    let mut state = 0;
    let query = |phase, s: Option<&str>| {
        k::web_focus_query(
            phase,
            s.is_some() as u32,
            s.unwrap_or("").as_bytes(),
            id.as_bytes(),
        )
        .unwrap()
    };
    for i in 0..p.nodes.len() {
        let mut request = query(0, aliases.get(&i).map(String::as_str));
        if request == 1 {
            request = query(1, props::literal(p, i, PropId::Id).as_deref());
        }
        if request == 2 && included(p, i) {
            state = k::web_focus_step(&origin, &arms(p, i), state).unwrap();
        }
    }
    match k::web_focus_result(state).unwrap() {
        0 => Ok(()),
        1 => Err(k::text(|dst| {
            k::web_focus_error(command.as_bytes(), id.as_bytes(), dst)
        })),
        _ => panic!("invalid focus path"),
    }
}
pub(crate) fn row(p: &Plan, site: usize) -> String {
    let enabled = crate::commands::selected(p).focus;
    let has = enabled && props::has_prop(p, site, PropId::Id);
    let node = p.node(exact_plan::NodesId(site as u32));
    let repeated = has && crate::admission::repeated(p, node.parent, node.arm);
    let alias = repeated
        .then(|| props::idref::repeated_id(p, site))
        .flatten();
    k::text(|dst| {
        k::web_focus_row(
            enabled as u32,
            has as u32,
            repeated as u32,
            alias.is_some() as u32,
            alias.as_deref().unwrap_or("").as_bytes(),
            dst,
        )
    })
}
pub(crate) fn runtime(
    dev: bool,
    text: bool,
    reveal: bool,
    geometry: bool,
) -> Result<String, String> {
    Ok(k::text(|dst| {
        k::web_focus_emit(k::flags(&[dev, text, reveal, geometry]), dst)
    }))
}
