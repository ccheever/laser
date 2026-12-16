thread_local! { static LIVE: std::cell::Cell<k::KsLiveProperties> = Default::default(); }
pub struct LiveProperties(k::KsLiveProperties);
fn swap_live(next: bool, previous: Option<k::KsLiveProperties>) -> k::KsLiveProperties {
    LIVE.try_with(|slot| {
        let mut state = slot.get();
        let guard = k::ks_roles_live(
            slot as *const _ as usize as u64,
            &mut state,
            previous.unwrap_or_default(),
            next,
            previous.is_some(),
        )
        .unwrap();
        slot.set(state);
        guard
    })
    .unwrap_or_default()
}
pub fn live_properties(on: bool) -> LiveProperties {
    LiveProperties(swap_live(on, None))
}
impl Drop for LiveProperties {
    fn drop(&mut self) {
        swap_live(false, Some(self.0));
    }
}
#[track_caller]
pub fn reference_css(out: &mut String, c: ColorValue, mode: ColorText) {
    let value = pack(Some(c));
    out.push_str(
        &Paint::new(value, u32::from(mode == ColorText::Wire))
            .render(value, mode == ColorText::Wire),
    );
}
#[track_caller]
pub fn theme_css() -> String {
    let value = pack(None);
    Paint::new(value, 0).render(value, false)
}
pub fn scheme_classes(classes: &[String]) -> String {
    let active = overridden_canvas_text();
    let mut out = String::new();
    let items = classes
        .iter()
        .enumerate()
        .map(|(i, s)| (i as u64 + 1, s.as_str()));
    for (index, text) in items.chain([(0, "")]) {
        let part = write_css(|dst| {
            k::ks_style_roles_scheme_classes(text.as_bytes(), index, active, !out.is_empty(), dst)
                .unwrap()
        })
        .unwrap();
        out.push_str(&part)
    }
    out
}
#[track_caller]
pub fn overridden_canvas_text() -> bool {
    let owner = bound();
    let snapshot = owner.0.borrow();
    k::ks_style_roles_overridden_canvas_text(&snapshot.keys).unwrap()
}
#[track_caller]
pub fn scheme_color(style: &super::StyleProps) -> &'static str {
    let masked = k::ks_roles_mask(&style.mask.words, super::StyleId::TextColor as u32).unwrap();
    if k::ks_style_roles_scheme_color(masked, masked && overridden_canvas_text()).unwrap() {
        "--exact-scheme-color:initial;"
    } else {
        ""
    }
}
