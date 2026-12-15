extern crate event_bindings as k;
use crate::{plan::Plan, projection::Page};
fn cue(p: &Plan, b: exact_plan::BindingsRow) -> bool {
    let literal = crate::routes::split::literal_value(p, b.expr).unwrap_or("");
    k::web_events_cue(b.kind as u32, b.id as u32, literal.as_bytes()).unwrap()
}
pub(crate) fn marker(p: &Plan, id: exact_plan::NodesId, tag: &str) -> Option<&'static str> {
    let n = p.node(id);
    let events: Vec<_> = n
        .handlers
        .iter()
        .map(|h| p.handler(h).event as u8)
        .collect();
    let local = n.bindings.iter().any(|i| cue(p, p.binding(i)));
    let query =
        |global| k::web_events_marker(tag.as_bytes(), &events, local as u32, global).unwrap();
    let mut answer = query(2);
    if answer == 3 {
        answer = query(
            *p.facts
                .has_press_haptic
                .get_or_init(|| p.view_bindings().any(|b| cue(p, b))) as u32,
        );
    }
    match answer {
        0 => None,
        1 => {
            p.facts.emitted_press_haptic.set(true);
            Some("data-exact-press-haptic")
        }
        2 => Some("data-exact-press-owner"),
        _ => unreachable!(),
    }
}
pub(crate) fn install(args: &str) -> String {
    k::text(|dst| k::web_events_install(args.as_bytes(), dst))
}
pub(crate) fn publish(page: &mut Page) {
    page.html.push_str(&k::text(k::web_events_haptic));
    page.has_inline_script = true;
}
