extern crate event_bindings as k;
use crate::{plan::Plan, projection::Page};
fn cues(p: &Plan, rows: impl Iterator<Item = exact_plan::BindingsRow>) -> u32 {
    let mut words = Vec::new();
    let mut data = String::new();
    for b in rows {
        data.push_str(crate::routes::split::literal_value(p, b.expr).unwrap_or(""));
        words.extend([
            (b.kind as u32) << 16 | b.id as u32,
            data.len().try_into().unwrap(),
        ]);
    }
    k::web_events_cues(data.as_bytes(), &words)
        .unwrap()
        .try_into()
        .unwrap()
}
pub(crate) fn marker(p: &Plan, id: exact_plan::NodesId, tag: &str) -> Option<&'static str> {
    static SPELLINGS: [std::sync::OnceLock<String>; 3] = [const { std::sync::OnceLock::new() }; 3];
    let node = p.node(id);
    let events = node
        .handlers
        .iter()
        .map(|h| p.handler(h).event as u8)
        .collect::<Vec<_>>();
    let local = cues(p, node.bindings.iter().map(|i| p.binding(i)));
    let emitted = p.facts.emitted_press_haptic.get() as u32;
    let query =
        |global| k::web_events_effect(tag.as_bytes(), &events, local, global, emitted).unwrap();
    let mut value = query(p.facts.has_press_haptic.get().map_or(2, |v| *v as u32));
    if value == -5 {
        value = query(cues(p, p.view_bindings()));
    }
    let bits = u32::try_from(value).unwrap();
    let cache = (bits >> 8) & 255;
    if cache < 2 {
        p.facts.has_press_haptic.get_or_init(|| cache != 0);
    }
    p.facts.emitted_press_haptic.set(bits >> 16 != 0);
    let code = bits & 255;
    (code != 0).then(|| {
        SPELLINGS[code as usize]
            .get_or_init(|| k::text(|dst| k::web_events_attribute(code, dst)))
            .as_str()
    })
}
pub(crate) fn install(args: &str) -> String {
    k::text(|dst| k::web_events_install(args.as_bytes(), dst))
}
pub(crate) fn publish(page: &mut Page) {
    page.html.push_str(&k::text(k::web_events_haptic));
    page.has_inline_script = true;
}
