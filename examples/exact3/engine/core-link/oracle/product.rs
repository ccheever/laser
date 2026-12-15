use exact_core_plan::{self as cp, AdmissionHost, Counts};
use exact_plan::{EventKind, Plan};

pub fn masks(
    p: &Plan,
    u: &Counts,
    host: AdmissionHost,
    images: bool,
    clipboard: bool,
    commands: bool,
    scroll: bool,
) -> Vec<u32> {
    let has = |k: &str| u.contains_key(k) as u32;
    vec![
        cp::unread_rows(p),
        cp::guard_calls(p) | cp::display_toggles(p) | cp::optional_displays(p),
        images as u32,
        has("node.Image"),
        p.component_defs.len() as u32,
        clipboard as u32,
        cp::needs_property_words(p) as u32,
        has("node.List"),
        has("layout.button-text-direction"),
        cp::lists::uses_window(p) as u32,
        p.handlers
            .iter()
            .any(|h| matches!(h.event, EventKind::Scroll | EventKind::Scrollend)) as u32,
        cp::delivered_regions(p).len() as u32,
        cp::native_bar(p),
        cp::tabs(p),
        cp::needs_paint_order(u) as u32,
        has(cp::POSITIONED_VIEWPORT_GEOMETRY),
        cp::visibility::selected(u) as u32,
        p.timers.len() as u32,
        p.resource_pages.len() as u32,
        p.uses_components_format() as u32,
        commands as u32,
        (host == AdmissionHost::UIKit) as u32,
        (host == AdmissionHost::AppKit) as u32,
        scroll as u32,
        has("command.scrollIntoView"),
        has("command.openURL"),
        has("command.share"),
        cp::sets_root_font(u) as u32,
    ]
}
pub fn data(p: &Plan, u: &Counts, terminal: bool) -> Vec<u8> {
    let has = |k: &str| u.contains_key(k) as u8;
    vec![
        cp::uses_data(p, u) as u8,
        p.package_extensions()
            .values()
            .any(|s| s.starts_with("local/")) as u8,
        has("opcode.Send"),
        has("send.sources"),
        has("send.startActivity"),
        has("send.updateActivity"),
        has("send.endActivity"),
        has("send.scheduled"),
        p.resources.iter().any(|r| r.each.len != 0) as u8,
        (!p.resource_pages.is_empty()) as u8,
        has("resource.exactViewport"),
        terminal as u8,
        has("resource.exactSurface"),
        has("resource.exactTime"),
        has("resource.exactDelivery"),
        has("resource.exactActivities"),
        has("resource.exactPage"),
    ]
}

pub fn collection(p: &exact_plan::collection::CollectionPlan) -> [u8; 6] {
    let d = p.declaration();
    [
        exact_plan::collection::notebook_write_stamps(p),
        d.has_mapped_fields(),
        d.is_in_served_order(),
        d.has_composite_key(),
        d.projected_order().is_some(),
        p.paging().is_some(),
    ]
    .map(u8::from)
}
