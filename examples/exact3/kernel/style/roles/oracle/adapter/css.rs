thread_local! { static LIVE: std::cell::Cell<bool> = const {std::cell::Cell::new(false)}; }
pub struct LiveProperties(bool);
fn swap_live(next: bool) -> bool {
    let action = k::ks_style_roles_live_properties(LIVE.get(), next).unwrap();
    LIVE.set(action & 2 != 0);
    action & 1 != 0
}
pub fn live_properties(on: bool) -> LiveProperties {
    LiveProperties(swap_live(on))
}
impl Drop for LiveProperties {
    fn drop(&mut self) {
        swap_live(self.0);
    }
}

#[track_caller]
pub fn reference_css(out: &mut String, c: ColorValue, mode: ColorText) {
    let wire = mode == ColorText::Wire;
    let mut property = [0];
    let mut v = pack(Some(c));
    if let ColorValue::Role(id) = c {
        if role_of(id).is_none() {
            v = pack(None)
        } else {
            let owner = bound();
            let s = owner.0.borrow();
            v = k::ks_role_reference_plan(
                &s.keys,
                &s.tags,
                &s.bits,
                v,
                wire,
                LIVE.get(),
                &mut property,
            )
            .unwrap();
        }
    }
    let mut external = String::new();
    let p = match unpack(v) {
        Some(ColorValue::Platform(id)) => platform(id),
        Some(value @ (ColorValue::Profiled(_) | ColorValue::Wide(_) | ColorValue::Moving(..))) => {
            crate::gradient::color_text(&mut external, value, mode);
            None
        }
        _ => None,
    };
    let web = p.as_ref().and_then(|p| p.web.as_deref()).unwrap_or("");
    let canonical = p.as_ref().map_or("", |p| p.text.as_ref());
    let fallback = pack(p.as_ref().map(|p| p.fallback));
    out.push_str(
        &write_css(|dst| {
            k::ks_style_roles_reference_css(
                v,
                wire,
                column() == Column::Neutral,
                property[0],
                web.as_bytes(),
                canonical.as_bytes(),
                external.as_bytes(),
                fallback,
                dst,
            )
            .unwrap()
        })
        .unwrap(),
    );
}

#[track_caller]
pub fn theme_css() -> String {
    let owner = bound();
    let s = owner.0.borrow();
    let mut out = String::new();
    let mut cursor = 0;
    loop {
        let next = k::ks_role_theme_next(&s.keys, cursor).unwrap();
        cursor = next as u32;
        let mut value = String::new();
        if cursor != 0 {
            let color = k::ks_roles_overrides(&s.tags, &s.bits, (next >> 32) as u32).unwrap();
            crate::gradient::color_css(&mut value, unpack(color).unwrap());
        }
        let piece = write_css(|dst| {
            k::ks_style_roles_theme_css(&s.keys, cursor, !out.is_empty(), value.as_bytes(), dst)
                .unwrap()
        })
        .unwrap();
        out.push_str(&piece);
        if cursor == 0 {
            return out;
        }
    }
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
    let masked = style.mask.has(super::StyleId::TextColor);
    if k::ks_style_roles_scheme_color(masked, masked && overridden_canvas_text()).unwrap() {
        "--exact-scheme-color:initial;"
    } else {
        ""
    }
}
