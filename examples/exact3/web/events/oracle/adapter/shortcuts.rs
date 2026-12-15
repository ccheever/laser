extern crate event_bindings as k;
use crate::{
    plan::Plan,
    projection::Page,
    tooltip::{bad, fields, tag},
};
#[derive(Clone, Default)]
pub(crate) struct Policy([Vec<String>; 3]);
pub(crate) fn read(manifest: &serde_json::Value, p: &Plan) -> Result<Option<Policy>, String> {
    let Some(v) = manifest.get("web_shortcuts") else {
        return Ok(None);
    };
    let mut result = Policy::default();
    fields(v, false, |field, value| {
        let slot = k::web_events_shortcuts_read(field, tag(value), 0).unwrap();
        if slot < 0 {
            return Err(bad(value, "a sequence"));
        }
        for item in value.as_array().unwrap() {
            if k::web_events_shortcuts_read(field, tag(item), 1).unwrap() < 0 {
                return Err(bad(item, "a string"));
            }
            result.0[slot as usize].push(item.as_str().unwrap().to_owned());
        }
        Ok(())
    })?;
    let props = p
        .view_bindings()
        .map(|b| ((b.kind as u32) << 16) | b.id as u32)
        .collect::<Vec<_>>();
    Ok(k::web_events_shortcuts_used(&props)
        .unwrap()
        .then_some(result))
}
pub(crate) fn publish(policy: &Policy, page: &mut Page) {
    let mut data = String::new();
    let mut ends = Vec::new();
    for item in policy.0.iter().flatten() {
        data.push_str(item);
        ends.push(data.len().try_into().unwrap());
    }
    let a = policy.0[0].len() as u32;
    let b = a + policy.0[1].len() as u32;
    page.html.push_str(&k::text(|dst| {
        k::web_events_shortcuts(data.as_bytes(), &ends, a, b, dst)
    }));
    page.has_inline_script = true;
}
