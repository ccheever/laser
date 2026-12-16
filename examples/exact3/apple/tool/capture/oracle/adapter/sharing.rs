use super::captured_inputs::CapturedInputs;
use crate::capture_bridge as k;
use std::path::PathBuf;

fn commands(plan: &exact_plan::Plan) -> u32 {
    let mut seen = 0;
    exact_core_plan::any_command(plan, |name, n| {
        seen = k::at_capture_command(seen, name.as_bytes(), n).unwrap();
        false
    });
    seen
}

pub(super) fn uses_share(plan: &exact_plan::Plan) -> bool {
    commands(plan) & 1 != 0
}
pub(super) fn uses_open_url(plan: &exact_plan::Plan) -> bool {
    commands(plan) & 2 != 0
}

pub(crate) fn command_refusal(
    plan: &exact_plan::Plan,
    canvas: bool,
    origin: bool,
) -> Option<(&'static str, &'static str)> {
    use std::sync::OnceLock;
    static ERRORS: [OnceLock<(String, String)>; 3] = [const { OnceLock::new() }; 3];
    let code = k::at_capture_refusal(commands(plan), canvas, origin).unwrap();
    if code == 0 {
        return None;
    }
    let (key, text) = ERRORS[(code - 1) as usize]
        .get_or_init(|| (k::render(2, code, 0, ""), k::render(2, code, 1, "")));
    Some((key, text))
}

pub(super) fn emit_drain(
    inputs: Option<CapturedInputs>,
    sources: &mut Vec<PathBuf>,
    header: &mut String,
    swift: &mut String,
) {
    let f = inputs.is_some() as u32;
    k::paths(sources, k::render(1, f, 2, ""));
    k::pair(1, f, "", header, swift);
}

pub(super) fn emit(
    inputs: Option<CapturedInputs>,
    c: Commands,
    sources: &mut Vec<PathBuf>,
    header: &mut String,
    swift: &mut String,
) {
    let f = k::bits(&[
        c.field_drain,
        c.share,
        c.reveal,
        c.scheme,
        c.open_url,
        inputs.is_some(),
    ]);
    k::paths(sources, k::render(0, f, 2, ""));
    k::pair(0, f, "", header, swift);
}
