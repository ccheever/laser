use crate::{
    lowering::{self, Expr},
    plan::Plan,
    webstyles_k as k,
};
use exact_plan::BindingsRow;

fn bytes(dst: &mut Vec<u8>, s: &str) {
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s.as_bytes());
}

fn expression(dst: &mut Vec<u8>, e: &Expr) {
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        match node {
            Expr::Text(s) => {
                dst.push(1);
                bytes(dst, s);
            }
            Expr::Choose(test, yes, no) => {
                dst.push(6);
                stack.extend([no.as_ref(), yes.as_ref(), test.as_ref()]);
            }
            _ => dst.push(0),
        }
    }
}

pub(crate) fn stylesheet(plan: &Plan) -> String {
    let mut data = vec![];
    let mut rules = vec![];
    for rule in &plan.keyframes {
        bytes(&mut rules, plan.str(rule.name));
        bytes(&mut rules, plan.str(rule.css));
    }
    let mut binding = |b: BindingsRow, baked: bool| {
        if k::web_styles_animation_binding(
            rules.len().try_into().unwrap(),
            baked,
            b.kind as u32,
            b.id as u32,
        )
        .unwrap()
        {
            match lowering::lower(plan, b.expr) {
                Ok(body) => expression(&mut data, &body.value),
                Err(_) => data.push(0),
            }
        }
    };
    for b in plan.view_bindings() {
        binding(b, true)
    }
    for look in &plan.looks {
        let baked = plan.baked_site(&plan.node(look.node));
        for id in look.bindings.iter() {
            binding(plan.binding(id), baked)
        }
    }
    let mut rows =
        vec![0.; k::web_styles_animation_room(data.len().try_into().unwrap()).unwrap() as usize];
    let mut dst = vec![0; rules.len()];
    loop {
        let n = k::web_keyframes_emit(&data, &rules, &mut rows, &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert!(n >= 0 && n as usize <= dst.len());
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
