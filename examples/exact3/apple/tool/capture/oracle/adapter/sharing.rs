use super::captured_inputs::CapturedInputs;
use crate::capture_bridge as k;
use std::path::PathBuf;

fn commands(plan: &exact_plan::Plan) -> u32 {
    let t = k::tables::Tables::new(plan);
    k::at_capture_scan(&t.p, &t.text, &plan.code).unwrap()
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
    const MESSAGES: [(&str, &str); 3] = include!(concat!(env!("CAP"), "/messages.rs"));
    let code = k::at_capture_refusal(commands(plan), canvas, origin).unwrap();
    code.checked_sub(1).map(|index| MESSAGES[index as usize])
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
