use crate::resources_abi::*;
use crate::{expr::Scope, plan::Plan, plan_view};
use exact_plan::{Code, NodesId, NodesRow, RegionsId};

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
    let view = plan_view::view(plan);
    let mut first = node.bindings.start;
    let end = first + node.bindings.len;
    loop {
        let next = checked(web_resource_heading_next(&view.bindings, first, end - first).unwrap())?;
        if next == 0 {
            break;
        }
        first = next >> 2;
        let binding = next & 3;
        let b = plan.binding(exact_plan::BindingsId(first - 1));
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

pub(crate) fn navigation_shell(plan: &Plan, id: NodesId) -> bool {
    let v = plan_view::view(plan);
    let n = plan.regions.len();
    let baked = plan_view::baked(
        n,
        plan.baked_arms().iter().map(|(id, &a)| (id.0 as usize, a)),
    );
    let selected: Vec<_> = (0..n)
        .map(|i| {
            plan.route_arm(i as u32)
                .map_or(plan_view::NONE, |a| a.try_into().unwrap())
        })
        .collect();
    let component: Vec<_> = (0..n)
        .map(|i| plan.is_component_region(RegionsId(i as u32)) as u8)
        .collect();
    let answer = web_resource_navigation_shell(
        id.0,
        &v.nodes,
        &v.regions,
        &v.arms,
        &v.bindings,
        &v.handlers,
        &v.actions,
        &baked,
        &selected,
        &component,
    )
    .unwrap();
    crate::resource::observe_call();
    match answer {
        0 => false,
        1 => true,
        other => panic!("resource navigation ABI {other}"),
    }
}

pub(crate) fn outlet_key(plan: &Plan) -> Option<Code> {
    *plan.facts.outlet_key.get_or_init(|| {
        let v = plan_view::view(plan);
        let index = web_resource_outlet_key(&v.nodes, &v.bindings).unwrap();
        crate::resource::observe_call();
        if index == 0 {
            return None;
        }
        let pos = usize::try_from(index - 1).unwrap() * 5;
        Some(Code {
            offset: v.bindings[pos + 2],
            len: v.bindings[pos + 3],
        })
    })
}

pub(crate) fn pane_inputs(plan: &Plan, site: usize) -> Option<Code> {
    let count = plan.resources.len().try_into().unwrap();
    let pane = crate::routes::split::pane(plan, site) as u8;
    if !web_resource_pane_query(count, pane).unwrap() {
        return None;
    }
    let code = outlet_key(plan)?;
    let words = crate::resource_closure::walk(plan, 0, [code], &[]);
    match web_resource_pane_inputs(count, pane, 1, &words).unwrap() {
        0 => None,
        1 => Some(code),
        other => panic!("resource pane ABI {other}"),
    }
}
