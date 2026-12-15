extern crate event_bindings as k;
use crate::{plan::Plan, projection::Page};

#[derive(Clone)]
pub(crate) struct Policy(String, Vec<u32>, [u32; 8]);
pub(crate) fn read(manifest: &serde_json::Value, plan: &Plan) -> Result<Option<Policy>, String> {
    let Some(value) = manifest.get("web_shortcuts") else {
        return Ok(None);
    };
    let (data, rows, state) = crate::tooltip::decode(false, value)?;
    let props = plan
        .view_bindings()
        .map(|b| ((b.kind as u32) << 16) | u32::from(b.id))
        .collect::<Vec<_>>();
    Ok(k::web_events_shortcuts_used(&props)
        .unwrap()
        .then_some(Policy(data, rows, state)))
}
pub(crate) fn publish(Policy(data, rows, state): &Policy, page: &mut Page) {
    let mut storage = vec![0; data.len()];
    let mut ends = vec![0; rows.len() / 5];
    page.html.push_str(&k::text(|dst| {
        k::web_events_chords(data.as_bytes(), rows, state, &mut storage, &mut ends, dst)
    }));
    page.has_inline_script = true;
}
