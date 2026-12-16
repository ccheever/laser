use crate::ah_trace::{emit, words};
use exact_engine_api::WindowIntent;
pub(crate) fn units(s: &str) -> Vec<u16> {
    let result = original_units(s);
    emit(
        1,
        s.as_bytes(),
        &result
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    result
}
pub(crate) fn safe(message: &str) -> String {
    let result = original_safe(message);
    emit(2, message.as_bytes(), result.as_bytes());
    result
}
pub(crate) fn frame(aborted: Vec<u64>) -> Vec<u8> {
    let x = words(&aborted);
    let result = original_frame(aborted);
    emit(3, &x, &result);
    result
}
pub(crate) fn decimal(n: u64) -> String {
    let s = n.to_string();
    emit(4, &words(&[n]), s.as_bytes());
    s
}
fn strings(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s.as_bytes());
}
pub(crate) fn intents(intents: Vec<WindowIntent>) -> Vec<String> {
    let mut x = Vec::new();
    for intent in &intents {
        match intent {
            WindowIntent::Open {
                url,
                target_id,
                reuse,
                ..
            } => {
                x.extend([1, *reuse as u8, target_id.is_some() as u8]);
                strings(&mut x, url);
                strings(&mut x, target_id.as_deref().unwrap_or_default());
            }
            WindowIntent::Close { force, .. } => {
                x.extend([0, *force as u8, 0]);
                strings(&mut x, "");
                strings(&mut x, "");
            }
        }
    }
    let flat = original_intents(intents);
    let mut y = Vec::new();
    for s in &flat {
        strings(&mut y, s);
    }
    emit(5, &x, &y);
    flat
}
pub(crate) fn select(op: u32, a: u64, b: u64) -> u64 {
    let result = original_select(op, a, b);
    let tag=if op==4 && cfg!(target_arch="aarch64") {18} else {10+op};
    emit(tag, &words(&[a, b]), &result.to_le_bytes());
    result
}
