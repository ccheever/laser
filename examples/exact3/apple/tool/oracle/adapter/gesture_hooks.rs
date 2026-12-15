use crate::at_bridge as k;

pub const GESTURE_BRIDGE_C_HEADER: &str = include_str!(concat!(env!("AT_WORK"), "/gesture.h"));

pub fn plan_uses_gesture_commits(plan: &exact_plan::Plan) -> bool {
    let events: Vec<u8> = plan.handlers.iter().map(|h| h.event as u8).collect();
    k::at_plan_uses_gesture_commits(&events).expect("K handler scan")
}

pub fn is_gesture_commit(event: exact_plan::EventKind) -> bool {
    k::at_is_gesture_commit(event as u8).expect("K event predicate")
}

pub(super) fn emit_pan(out: &mut String, layout_pan: bool) {
    k::append(out, |dst| k::at_emit_pan(layout_pan, 0, dst))
}
