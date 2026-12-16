extern crate event_bindings as k;
use crate::event_view::{view, View, NONE};
use crate::{expr, plan::Plan, projection::props};
use exact_kernel_style::PropId;
use exact_plan::Value;

fn arms(p: &Plan, v: &View, site: usize) -> Vec<u32> {
    let mut path = vec![0; p.regions.len()];
    let n = k::web_focus_path(&v.nodes, &v.regions, &v.arms, site as u32, &mut path).unwrap();
    path.truncate(n.try_into().expect("invalid focus ancestry"));
    let mut result = Vec::with_capacity(3 * path.len());
    for arm in path.into_iter().rev() {
        let id = exact_plan::RegionsId(v.arms[arm as usize]);
        let r = p.region(id);
        let scope = props::site_scope(p, r.parent, r.arm);
        let (tag, payload) = match expr::constant(p, r.subject, &scope) {
            Some(Value::Bool(b)) => (1, b as u32),
            Some(Value::List(xs)) => (2, xs.len() as u32),
            _ => (0, 0),
        };
        let value = k::web_focus_region(&v.regions, &v.arms, &p.code, arm, tag, payload).unwrap();
        result.extend([id.0, r.kind as u32, value]);
    }
    result
}
fn included(p: &Plan, site: usize) -> bool {
    let node = p.node(exact_plan::NodesId(site as u32));
    crate::regions::included(p, node.parent, node.arm)
}
pub(crate) fn reachable(p: &Plan, site: usize) -> bool {
    k::web_focus_reachable(included(p, site) as u32, &arms(p, &view(p), site)).unwrap()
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
    let v = view(p);
    let origin = from.map_or_else(Vec::new, |i| arms(p, &v, i));
    let mut names = vec![];
    let mut aliases = vec![NONE; 2 * p.nodes.len()];
    for (&i, name) in p.facts.dialog_row_ids.borrow().iter() {
        if i >= p.nodes.len() {
            continue;
        }
        aliases[i * 2] = names.len().try_into().unwrap();
        aliases[i * 2 + 1] = name.len().try_into().unwrap();
        names.extend_from_slice(name.as_bytes());
    }
    let mut state = 0;
    let mut start = 0;
    loop {
        let next = k::web_focus_next(
            &v.nodes,
            &v.bindings,
            &v.strs,
            &p.code,
            &v.text,
            &aliases,
            &names,
            id.as_bytes(),
            PropId::Id as u32,
            start,
        )
        .unwrap();
        if next == -1 {
            break;
        }
        let request = u32::try_from(next).expect("invalid alias table");
        let i = (request >> 1) as usize;
        start = (request >> 1) + 1;
        if request & 1 != 0 {
            let literal = props::literal(p, i, PropId::Id);
            if k::web_focus_query(
                1,
                literal.is_some() as u32,
                literal.as_deref().unwrap_or("").as_bytes(),
                id.as_bytes(),
            )
            .unwrap()
                != 2
            {
                continue;
            }
        }
        if included(p, i) {
            state = k::web_focus_step(&origin, &arms(p, &v, i), state).unwrap();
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
    let has = enabled && {
        let v = view(p);
        k::web_focus_has_id(&v.nodes, &v.bindings, site as u32, PropId::Id as u32).unwrap()
    };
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
