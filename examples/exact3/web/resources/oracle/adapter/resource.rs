use crate::resources_abi::*;

fn draft(capacity: usize, mut fill: impl FnMut(&mut [u8]) -> i64) -> Checked<String> {
    let mut dst = vec![0; capacity];
    loop {
        match fill(&mut dst) {
            -1 => dst.resize(dst.len().max(8).checked_mul(2).unwrap(), 0),
            n if n >= 0 => {
                dst.truncate(n.try_into().unwrap());
                return Ok(String::from_utf8(dst).unwrap());
            }
            n => return Err(format!("resource ABI {n}")),
        }
    }
}

pub(crate) fn quote(s: &str) -> String {
    let mut scratch = vec![0; 6 * s.len() + 2];
    draft(s.len() + 2, |dst| {
        web_resource_quote(s.as_bytes(), &mut scratch, dst).unwrap()
    })
    .unwrap()
}

pub(crate) fn shadow_binding(b: &exact_plan::BindingsRow) -> bool {
    web_resource_shadow_binding((b.kind == BindingKind::Style) as u8, b.id.into()).unwrap()
}

pub(crate) fn key_expr(plan: &Plan, code: Code, scope: &Scope) -> Checked<String> {
    let value = lower(plan, code, scope)?;
    let guard = guarded(plan, Some(code));
    if guard {
        plan.facts.expr_finite.set(true);
    }
    draft(value.len() + 16, |dst| {
        web_resource_key_expr(value.as_bytes(), guard as u8, dst).unwrap()
    })
}

pub(crate) fn each_runtime(plan: &Plan, source: &str, flat: bool) -> Checked<String> {
    let scoped = crate::projection::nodes::scoped_ids(plan);
    let mut dst = vec![0; source.len() + 128];
    let n =
        web_resource_each_runtime(source.as_bytes(), flat as u8, scoped as u8, &mut dst).unwrap();
    if n < 0 {
        let anchor = [
            "rows,key,emit)",
            "key(v)",
            "return emit(v,id+':'+ordinal);",
            "function each(",
            "return emit(v,id+':'+ordinal,site);",
        ][(-4 - n) as usize];
        return Err(format!(
            "event attachment needs exactly one {anchor:?} hook; restore the DOM attachment seam"
        ));
    }
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())
}

pub(crate) fn repeat_keys_qualified(plan: &Plan, instances: bool, session_selection: bool) -> bool {
    let owned = plan.slots.iter().filter(|s| s.owner.is_some());
    web_resource_repeat_keys_qualified(
        instances as u8,
        session_selection as u8,
        (!plan.component_uses.is_empty()) as u8,
        crate::routes::joined(plan) as u8,
        crate::expr::indexed(plan) as u8,
        crate::bindings::scoped(plan) as u8,
        plan.component_def_frames.iter().any(|f| f.slots.len > 0) as u8,
        owned.clone().next().is_some() as u8,
        owned.clone().any(|s| sources::delayed(plan, s)) as u8,
    )
    .unwrap()
}

fn runtime_patch(phase: u8, src: &str, action: &str) -> Checked<String> {
    draft(src.len() + action.len() + 128, |dst| {
        web_resource_runtime_patch(phase, src.as_bytes(), action.as_bytes(), dst).unwrap()
    })
}

fn pack(args: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for s in args {
        bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        bytes.extend(s.as_bytes());
    }
    bytes
}

pub(crate) fn resource_failure(code: u32) -> String {
    draft(96, |dst| web_resource_failure(code, dst).unwrap()).unwrap()
}

fn fragment(code: u32, args: &[&str]) -> Checked<String> {
    let fields = pack(args);
    draft(fields.len() + 64, |dst| {
        web_resource_fragment(code, &fields, dst).unwrap()
    })
}
