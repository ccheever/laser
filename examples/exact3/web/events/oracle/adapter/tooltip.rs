extern crate event_bindings as k;
use crate::{plan::Plan, projection::Page};
use serde_json::Value;

#[derive(Clone, Copy)]
pub(crate) struct Policy([u32; 8]);
pub(crate) fn decode(tooltip: bool, value: &Value) -> Result<(String, Vec<u32>, [u32; 8]), String> {
    let (data, rows) = value_table(value);
    let mut state = [0; 8];
    let error = k::text(|dst| {
        k::web_events_policy(tooltip as u32, data.as_bytes(), &rows, &mut state, dst)
    });
    if error.is_empty() {
        Ok((data, rows, state))
    } else {
        Err(error)
    }
}
impl Default for Policy {
    fn default() -> Self {
        Self(decode(true, &Value::Object(Default::default())).unwrap().2)
    }
}
impl Policy {
    pub(super) fn from_manifest(manifest: &Value) -> Result<Self, exact_diag::Diagnostic> {
        let Some(value) = manifest.get("web_tooltips") else {
            return Ok(Self::default());
        };
        decode(true, value)
            .map(|(_, _, state)| Self(state))
            .map_err(|why| {
                crate::diagnostic::refusal(
                    crate::diagnostic::INPUT,
                    why,
                    "Check the web_tooltips settings in app.json",
                )
            })
    }
    pub(crate) fn publish(self, p: &Plan, page: &mut Page) {
        let emit = |part| k::text(|dst| k::web_events_tooltip_part(part, &self.0, dst));
        for i in [1, 2] {
            let rule = emit(i);
            if !rule.is_empty() {
                p.facts.part_rules.borrow_mut().insert(rule);
            }
        }
        page.html.push_str(&emit(0));
        page.has_inline_script = true;
    }
}
