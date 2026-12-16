use crate::resources_abi::*;

fn draft(capacity: usize, mut fill: impl FnMut(&mut [u8]) -> i64) -> Checked<String> {
    let limit = u32::MAX as usize;
    let mut dst = Vec::new();
    let mut next = capacity.min(limit);
    loop {
        dst.try_reserve_exact(next - dst.len())
            .map_err(|e| e.to_string())?;
        dst.resize(next, 0);
        match fill(&mut dst) {
            -1 if next < limit => next = next.max(8).saturating_mul(2).min(limit),
            n if n >= 0 => {
                dst.truncate(n.try_into().unwrap());
                return Ok(String::from_utf8(dst).unwrap());
            }
            n => return Err(format!("resource ABI {n}")),
        }
    }
}

pub(crate) fn quote(s: &str) -> String {
    if s.len() > PART {
        return quote_parts(s, PART);
    }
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
    fields(&[&value], &[], |v| {
        draft(v[0].len() + 16, |dst| {
            web_resource_key_expr(v[0].as_bytes(), guard as u8, dst).unwrap()
        })
    })
}

pub(crate) fn each_runtime(plan: &Plan, source: &str, flat: bool) -> Checked<String> {
    let scoped = crate::projection::nodes::scoped_ids(plan);
    if source.len() > PART {
        return each_parts(source, flat, scoped, PART);
    }
    let mut dst = vec![0; source.len() + 128];
    let n =
        web_resource_each_runtime(source.as_bytes(), flat as u8, scoped as u8, &mut dst).unwrap();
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
    packed(args, |data, dst| {
        web_resource_fragment(code, data, dst).unwrap()
    })
}

const PART: usize = 1 << 20;
pub(crate) fn quote_parts(mut text: &str, window: usize) -> String {
    let mut result = String::new();
    let mut first = true;
    let mut state = [0; 2];
    loop {
        let mut end = text.len().min(window);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let (piece, rest) = text.split_at(end);
        let mut scratch = vec![0; 6 * end + 2];
        let mut dst = vec![0; 6 * end + 2];
        let n = web_resource_quote_part(
            piece.as_bytes(),
            first as u8,
            rest.is_empty() as u8,
            &mut state,
            &mut scratch,
            &mut dst,
        )
        .unwrap();
        result.push_str(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        if rest.is_empty() {
            return result;
        }
        first = false;
        text = rest;
    }
}

pub(crate) fn each_parts(source: &str, flat: bool, scoped: bool, window: usize) -> Checked<String> {
    let mut data = source.as_bytes().to_vec();
    for phase in 0..5 {
        let mut state = [0; 2];
        let mut start = 0;
        let mut next = Vec::new();
        let mut dst = vec![0; window + 128];
        loop {
            let end = data.len().min(start + window);
            let n = web_resource_each_part(
                &data[start..end],
                flat as u8,
                scoped as u8,
                phase,
                (end == data.len()) as u8,
                &mut state,
                &mut dst,
            )
            .map_err(|e| format!("{e:?}"))?;
            if n == -9 {
                break;
            }
            if n < 0 {
                return Err(draft(140, |dst| {
                    web_resource_hook_error((-n) as u32, dst).unwrap()
                })?);
            }
            next.extend_from_slice(&dst[..n as usize]);
            start += state[0] as usize;
            if start == data.len() {
                data = next;
                break;
            }
        }
    }
    String::from_utf8(data).map_err(|e| e.to_string())
}
