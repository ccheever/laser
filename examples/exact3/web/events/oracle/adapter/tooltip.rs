extern crate event_bindings as k;
use crate::{plan::Plan, projection::Page};
use serde_json::Value;
#[derive(Clone, Copy)]
pub(crate) struct Policy([u32; 8]);
impl Default for Policy {
    fn default() -> Self {
        Self([0, 0, 0, 0, 180, 380, 0, 0])
    }
}
pub(crate) fn tag(v: &Value) -> u32 {
    match v {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Number(x) if x.is_u64() => 2,
        Value::String(_) => 3,
        Value::Array(_) => 4,
        Value::Object(_) => 5,
        Value::Number(_) => 6,
    }
}
pub(crate) fn bad(v: &Value, expected: &str) -> String {
    let desc = match v {
        Value::Null => "null".into(),
        Value::Bool(x) => format!("boolean `{x}`"),
        Value::Number(x) if x.is_f64() => format!("floating point `{x}`"),
        Value::Number(x) => format!("integer `{x}`"),
        Value::String(x) => format!("string {x:?}"),
        Value::Array(_) => "sequence".into(),
        Value::Object(_) => "map".into(),
    };
    let what = if expected == "u16" && v.is_number() && !v.is_f64() {
        "value"
    } else {
        "type"
    };
    format!("invalid {what}: {desc}, expected {expected}")
}
pub(crate) fn fields(
    value: &Value,
    tooltip: bool,
    mut set: impl FnMut(u32, &Value) -> Result<(), String>,
) -> Result<(), String> {
    match value {
        Value::Object(o) => {
            for (key, v) in o {
                let field = k::web_events_policy_field(tooltip as u32, key.as_bytes()).unwrap();
                if field == 0 {
                    let known = if tooltip {
                        "one of `dismiss_on_keydown`, `placement`, `viewport_inset`, `show_shortcuts`, `focus_delay_ms`, `hover_delay_ms`, `pointer_center_max_width`, `follow_on_resize`"
                    } else {
                        "one of `in_editors`, `repeat`, `when_hidden`"
                    };
                    return Err(format!("unknown field `{key}`, expected {known}"));
                }
                set(field, v)?;
            }
        }
        Value::Array(a) => {
            let n = if tooltip { 8 } else { 3 };
            for (i, v) in a.iter().take(n).enumerate() {
                set(i as u32 + 1, v)?;
            }
            if a.len() > n {
                return Err(format!(
                    "invalid length {}, expected {} elements in sequence",
                    a.len(),
                    n
                ));
            }
        }
        _ => return Err(bad(value, "struct Policy")),
    }
    Ok(())
}
impl Policy {
    pub(super) fn from_manifest(manifest: &Value) -> Result<Self, exact_diag::Diagnostic> {
        let mut policy = Self::default();
        if let Some(v) = manifest.get("web_tooltips") {
            fields(v, true, |field, x| {
                let num = x
                    .as_u64()
                    .unwrap_or_else(|| x.as_bool().unwrap_or_default() as u64);
                let text = x.as_str().unwrap_or("");
                let n = k::web_events_tooltip_read(field, tag(x), num, text.as_bytes()).unwrap();
                policy.0[field as usize - 1] = match n {
                    -4 => return Err(bad(x, "a boolean")),
                    -5 => return Err(bad(x, "string or map")),
                    -6 => {
                        return Err(format!(
                            "unknown variant `{text}`, expected `above` or `below`"
                        ))
                    }
                    -7 => return Err(bad(x, "u16")),
                    _ => u32::try_from(n).unwrap(),
                };
                Ok(())
            })
            .map_err(|why| {
                crate::diagnostic::refusal(
                    crate::diagnostic::INPUT,
                    why,
                    "Check the web_tooltips settings in app.json",
                )
            })?;
        }
        Ok(policy)
    }
    pub(crate) fn publish(self, p: &Plan, page: &mut Page) {
        let [dismiss, below, inset, show, focus, hover, center, follow] = self.0;
        let flags = dismiss | (below << 1) | (show << 2) | (follow << 3);
        let emit = |part| {
            k::text(|dst| k::web_events_tooltip(part, flags, inset, focus, hover, center, dst))
        };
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
