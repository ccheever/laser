use exact_core_plan::presentation;
pub use exact_core_plan::presentation::has_gesture;
use exact_plan::{BindingsRow, Plan};

pub fn needs_gesture_bridge(plan: &Plan) -> bool {
    let (nodes, events, bindings) = crate::wire::gesture(plan);
    crate::ast::ast_bridge(&nodes, &events, &bindings).unwrap()
}

pub fn presentation_style(plan: &Plan, b: &BindingsRow, gesture: bool) -> bool {
    match crate::ast::ast_presentation(b.id.into(), gesture).unwrap() {
        0 => false,
        1 => presentation::planar_rotation(plan, b).is_some(),
        2 => presentation::carries(plan, b),
        _ => unreachable!(),
    }
}
