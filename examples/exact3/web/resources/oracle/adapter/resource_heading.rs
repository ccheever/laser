use crate::resources_abi::*;
use crate::{active, expr::Scope, plan::Plan};
use exact_plan::{ArmsId, BindingKind, Code, NodesId, NodesRow};

fn checked(code: i64) -> Result<u32, String> {
    match code {
        -6..=-4 => Err(crate::resource::resource_failure((-code) as u32)),
        n => n
            .try_into()
            .map_err(|_| format!("resource heading ABI {n}")),
    }
}

pub(crate) fn heading_tag(
    plan: &Plan,
    node: &NodesRow,
    scope: &Scope,
) -> Result<Option<String>, String> {
    use crate::lowering::{lower, Expr};
    use exact_kernel_style::PropValue;
    let mut state = 0;
    for id in node.bindings.iter() {
        let b = plan.binding(id);
        let binding =
            web_resource_heading_binding((b.kind == BindingKind::Prop) as u8, b.id.into()).unwrap();
        if binding == 0 {
            continue;
        }
        let step = |kind, text: &str, level| {
            checked(
                web_resource_heading_step(state, binding, kind, text.as_bytes(), level).unwrap(),
            )
        };
        let value = match lower(plan, b.expr).map(|body| body.value) {
            Ok(Expr::Number(n)) => exact_plan::Value::Number(n),
            Ok(Expr::Text(s)) => exact_plan::Value::str(&s),
            _ => {
                assert_eq!(step(2, "", 0)?, 512);
                let mut scope = scope.clone();
                scope.finite_items = true;
                crate::expr::finite(plan, b.expr, &scope, &mut |v| {
                    match v.as_str() {
                        Some(s) => step(3, s, 0)?,
                        None => step(4, "", 0)?,
                    };
                    Ok(String::new())
                })?;
                continue;
            }
        };
        let (_, prop) = exact_plan_kernel_helpers::bridge::prop_value(b.id, &value)
            .map_err(|e| format!("{e:?}"))?;
        state = match prop {
            PropValue::Int(n) => step(1, "", n)?,
            PropValue::Str(s) => step(0, &s, 0)?,
            _ => unreachable!(),
        };
    }
    let mut tag = [0; 2];
    let n = checked(web_resource_heading_emit(state, &mut tag).unwrap())?;
    crate::resource::observe_call();
    Ok((n != 0).then(|| String::from_utf8(tag[..n as usize].to_vec()).unwrap()))
}

fn props(plan: &Plan, node: &NodesRow) -> Vec<u32> {
    node.bindings
        .iter()
        .map(|id| {
            let b = plan.binding(id);
            if b.kind == BindingKind::Prop {
                b.id.into()
            } else {
                65536
            }
        })
        .collect()
}

pub(crate) fn navigation_shell(plan: &Plan, id: NodesId) -> bool {
    let node = plan.node(id);
    let mut offsets = vec![];
    let mut rows = vec![];
    let frames = std::iter::once((Some(id), node.arm)).chain(
        plan.arms
            .iter()
            .enumerate()
            .map(|(i, _)| (None, Some(ArmsId(i.try_into().unwrap())))),
    );
    for (parent, arm) in frames {
        offsets.push(rows.len().try_into().unwrap());
        let (nodes, regions) = plan.children(parent, arm);
        for &i in nodes {
            let p = props(plan, &plan.node(NodesId(i.try_into().unwrap())));
            rows.extend([0, p.len().try_into().unwrap()]);
            rows.extend(p);
        }
        for &i in regions {
            let selected = plan
                .route_arm(i.try_into().unwrap())
                .map_or(0, |n| u32::try_from(n).unwrap() + 1);
            for (n, a) in plan.regions[i].arms.iter().enumerate() {
                rows.extend([
                    1,
                    a.0 + 1,
                    plan.baked_arm(a) as u32,
                    u32::try_from(n).unwrap() + 1,
                    selected,
                ]);
            }
        }
    }
    offsets.push(rows.len().try_into().unwrap());
    match web_resource_navigation_shell(
        node.handlers.len.into(),
        &props(plan, &node),
        &offsets,
        &rows,
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        other => panic!("resource navigation ABI {other}"),
    }
}

pub(crate) fn outlet_key(plan: &Plan) -> Option<Code> {
    *plan.facts.outlet_key.get_or_init(|| {
        let mut tags = vec![];
        let mut codes = vec![None];
        for node in plan.nodes.iter() {
            tags.extend(props(plan, &node).into_iter().map(|id| id + 1));
            codes.extend(node.bindings.iter().map(|id| Some(plan.binding(id).expr)));
            tags.push(0);
            codes.push(None);
        }
        let pos = web_resource_outlet_key(&tags).unwrap();
        codes[usize::try_from(pos).unwrap()]
    })
}

pub(crate) fn pane_inputs(plan: &Plan, site: usize) -> Option<Code> {
    let count = plan.resources.len().try_into().unwrap();
    let pane = crate::routes::split::pane(plan, site) as u8;
    if !web_resource_pane_query(count, pane).unwrap() {
        return None;
    }
    let code = outlet_key(plan);
    let mut operands = vec![];
    for i in active::walk(plan, code.into_iter().collect()).iter() {
        for operand in i.op.operands() {
            operands.push((*operand == exact_plan::Operand::Idx("resources")) as u8);
        }
    }
    code.filter(|_| web_resource_pane_inputs(count, pane, 1, &operands).unwrap() == 1)
}
