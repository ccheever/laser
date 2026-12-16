use super::window_hooks::OwnerPolicy;
use super::SwiftHooks;
use exact_plan::Plan;

// Borrow strings and code without resolving aliases or classifying values.
pub fn codes(p: &Plan) -> Vec<u32> {
    let mut rows = Vec::new();
    p.each_code(&mut |c| rows.extend([c.offset, c.len]));
    rows
}

pub fn words(specs: &[(u32, Vec<String>)]) -> (Vec<u32>, Vec<u8>) {
    let mut rows = Vec::new();
    let mut text = Vec::new();
    for (route, words) in specs {
        rows.extend([*route, words.len().try_into().unwrap()]);
        for w in words {
            rows.extend([
                u32::try_from(text.len()).unwrap(),
                u32::try_from(w.len()).unwrap(),
            ]);
            text.extend(w.as_bytes());
        }
    }
    (rows, text)
}

pub fn owner(p: OwnerPolicy) -> [u8; 14] {
    [
        p.enabled,
        p.keep_height,
        p.owner_keyboard,
        p.regions,
        p.inspector,
        p.search_detail,
        p.inset_padding,
        p.dynamic_inset_padding,
        p.scroll_credit,
        p.reorder_credit,
        p.element_scroll,
        p.scroll_indicators,
        p.scroll_completion,
        p.routed,
    ]
    .map(u8::from)
}

pub fn hooks(h: &SwiftHooks) -> [u8; 14] {
    [
        h.chrome_badges,
        h.resident,
        h.development,
        h.scroll,
        h.hrefs,
        h.drag_links,
        h.local_drops,
        h.spring_links,
        h.header_search,
        h.window_host,
        h.snap,
        h.gestures,
        h.viewport,
        h.modal_sheets,
    ]
    .map(u8::from)
}

pub fn split_rows(p: &Plan) -> Vec<u32> {
    p.route_splits
        .iter()
        .flat_map(|s| [s.route.0, s.width, s.min_pane, s.max_pane])
        .collect()
}

pub fn raw(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut ends = Vec::new();
    let mut text = Vec::new();
    for r in p.routes.iter() {
        text.extend(p.str(r.detents).as_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    (ends, text)
}
