use crate::resources_abi::*;

fn draft(capacity: usize, mut fill: impl FnMut(&mut [u8]) -> i64) -> Checked<String> {
    let mut dst = vec![0; capacity];
    loop {
        match fill(&mut dst) {
            -1 => dst.resize(dst.len().max(8).checked_mul(2).unwrap(), 0),
            n if n >= 0 => {
                observe_call();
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
    observe_call();
    if n < 0 {
        return Err(draft(140, |dst| {
            web_resource_hook_error((-n).try_into().unwrap(), dst).unwrap()
        })?);
    }
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())
}

pub(crate) fn repeat_keys_qualified(plan: &Plan, instances: bool, session_selection: bool) -> bool {
    probe(3, |i| match i {
        0 => instances,
        1 => session_selection,
        2 => !plan.component_uses.is_empty(),
        3 => crate::routes::joined(plan),
        4 => crate::expr::indexed(plan),
        5 => crate::bindings::scoped(plan),
        6 => plan.component_def_frames.iter().any(|f| f.slots.len > 0),
        7 => plan.slots.iter().any(|s| s.owner.is_some()),
        8 => plan
            .slots
            .iter()
            .any(|s| s.owner.is_some() && sources::delayed(plan, s)),
        _ => unreachable!(),
    })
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

// Test-only evidence. Write at most one observation per test thread
// after a successful call into the generated ABI.
pub(crate) fn observe_call() {
    thread_local! {
        static FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }
    if !FIRST.with(|v| v.replace(false)) {
        return;
    }
    let Some(path) = std::env::var_os("RESOURCE_TRACE") else {
        return;
    };
    let thread = std::thread::current();
    let Some(name) = thread.name() else {
        return;
    };
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(format!("{name}\n").as_bytes()).unwrap();
}
