use crate::vp::{emit, flags, k};

pub(crate) fn enabled(plan: &Plan) -> bool {
    let platforms = crate::resource::sources::platforms(plan);
    let rows: Vec<_> = plan.regions.iter().enumerate().map(|(i, r)| {
        (r.kind == RegionKind::Each) as u8 | ((crate::list_window::contains_region(plan, i) as u8) << 1)
    }).collect();
    k::web_viewport_enabled(platforms, &rows).unwrap()
}

pub(crate) fn retained(plan: &Plan, id: usize) -> bool {
    k::web_viewport_retained(crate::resource::sources::platforms(plan),
        plan.regions[id].kind == RegionKind::Each, crate::list_window::contains_region(plan, id)).unwrap()
}

pub(crate) fn adopt_rows(plan: &Plan, development: bool, startup: bool) -> &'static str {
    // Seven immutable program variants, shared for the static lifetime of this API.
    use std::sync::OnceLock;
    static TEXT: [OnceLock<String>; 16] = [const { OnceLock::new() }; 16];
    let f = flags(&[development, startup, enabled(plan), plan.facts.tx_split]);
    TEXT[f as usize].get_or_init(|| emit(0, f, 0, "", "", &[],
        || Ok(reference_adopt_rows(plan, development, startup).into())).unwrap())
}

pub(crate) fn dom(plan: &Plan, source: String, retire: &str) -> Checked<String> {
    let f = flags(&[plan.facts.development, plan.facts.flat_view.get(),
        crate::list_window::containment(plan), enabled(plan)]);
    emit(3, f, 0, &source, retire, &[], || reference_dom(plan, source.clone(), retire))
}

pub(crate) fn preserve(plan: &Plan, source: String, retire: &str, window: bool) -> Checked<String> {
    let f = flags(&[plan.facts.development, crate::resource::sources::platforms(plan), enabled(plan), window]);
    emit(4, f, 0, &source, retire, &[], || reference_preserve(plan, source.clone(), retire, window))
}

pub(crate) fn finish(plan: &Plan, source: String) -> Checked<String> {
    let f = flags(&[plan.facts.drawings.enabled(), false, false, enabled(plan)]);
    emit(5, f, 0, &source, "", &[], || reference_finish(plan, source.clone()))
}
