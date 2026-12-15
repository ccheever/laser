use crate::{
    diagnostic::{refusal, STATIC},
    plan::Plan,
    provenance,
};
use exact_plan::{ArmsId, Code, NodesId, RegionKind, TypeKind};
use std::collections::BTreeSet;

pub(crate) fn reads(plan: &Plan, code: Code, snapshot: bool) -> Option<&'static str> {
    reads_in(plan, code, None, snapshot)
}
pub(crate) fn reads_in(
    plan: &Plan,
    code: Code,
    arm: Option<ArmsId>,
    snapshot: bool,
) -> Option<&'static str> {
    let d = inputs(plan, Some((code, arm)), false);
    match k::web_url_inputs_read(&d.0, snapshot as u8).unwrap() {
        0 => None,
        1 => Some("query"),
        2 => Some("fragment"),
        3 => Some("url"),
        4 => Some("query or fragment"),
        e => panic!("invalid URL plan {e}"),
    }
}
pub(crate) fn needed(plan: &Plan) -> bool {
    let result = k::web_url_inputs_read(&inputs(plan, None, false).0, 0).unwrap();
    assert!(result >= 0);
    result != 0
}
pub(crate) fn admit(
    plan: &Plan,
    map: &contract::SourceMap,
    app: &std::path::Path,
    snapshot: bool,
) -> Result<(), Box<exact_diag::Diagnostic>> {
    let mut site = [0];
    let d = inputs(plan, None, false);
    let code = k::web_routespec_admit(&d.0, snapshot as u8, &mut site).unwrap();
    if code == 0 {
        return Ok(());
    }
    let range = site[0]
        .checked_sub(1)
        .map(|id| provenance::range(map, id as usize, app))
        .transpose();
    let failure = range.as_ref().err().map_or("", String::as_str);
    let bytes =
        output(|dst| k::web_routespec_diagnose(code as u32, site[0], failure.as_bytes(), dst));
    let text = std::str::from_utf8(&bytes).unwrap();
    let (message, fix) = text.rsplit_once('\0').unwrap();
    let mut diagnostic = refusal(STATIC, message, fix);
    diagnostic.range = range.unwrap_or(None);
    Err(diagnostic.into())
}
pub(crate) fn shared_hrefs(plan: &Plan) -> BTreeSet<NodesId> {
    let d = inputs(plan, None, true);
    output(|dst| k::web_routespec_hrefs(&d.0, dst))
        .chunks_exact(4)
        .map(|s| NodesId(word(s) as u32))
        .collect()
}
