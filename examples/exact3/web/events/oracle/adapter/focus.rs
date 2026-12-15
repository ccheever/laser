extern crate event_bindings as k;
use crate::{expr, plan::Plan, projection::props};
use exact_kernel_style::PropId;
use exact_plan::{Opcode, RegionKind, Stdlib, Value};

fn arms(p: &Plan, site: usize) -> Vec<u32> {
    let mut result = vec![];
    for arm in props::idref::arms(p, site) {
        let id = p.arm(arm).region;
        let r = p.region(id);
        let scope = props::site_scope(p, r.parent, r.arm);
        let value = match (r.kind, expr::constant(p, r.subject, &scope)) {
            (RegionKind::When, Some(Value::Bool(b))) => {
                (r.arms.iter().nth(usize::from(!b)) == Some(arm)) as u32
            }
            (RegionKind::Each, Some(Value::List(items))) => items.len() as u32,
            (RegionKind::Each, _) => {
                let mut ops = exact_plan::bytecode::instructions(p.code(r.subject));
                let n = ops.next().and_then(Result::ok);
                let call = ops.next().and_then(Result::ok);
                let end = ops.next().and_then(Result::ok);
                k::web_focus_range(
                    n.as_ref().is_some_and(|x| x.op == Opcode::Number) as u32,
                    call.is_some_and(|x| x.op == Opcode::Call && x.args[0] == Stdlib::Range as u64)
                        as u32,
                    (end.is_some_and(|x| x.op == Opcode::Return) && ops.next().is_none()) as u32,
                    n.map_or(0, |x| x.number.to_bits()),
                )
                .unwrap()
            }
            _ => 2,
        };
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
    let mut targets = vec![];
    for i in 0..p.nodes.len() {
        if (aliases.get(&i).map(String::as_str) == Some(id)
            || props::literal(p, i, PropId::Id).as_deref() == Some(id))
            && included(p, i)
        {
            let path = arms(p, i);
            targets.push(path.len() as u32);
            targets.extend(path);
        }
    }
    match k::web_focus_validate(&origin,&targets).unwrap(){
        0=>Ok(()),
        1=>Err(format!("browser Command {command} target {id:?} is ambiguous; use an id unique to the mount or call {command} from its keyed row")),
        _=>panic!("invalid focus path")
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
