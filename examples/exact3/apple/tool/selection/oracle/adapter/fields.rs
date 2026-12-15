use super::at_views::project;
use crate::at_bridge as k;
use exact_plan::{EventKind, Plan};

pub(crate) fn field_insets(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_field_insets(&v.nodes, &v.bindings).expect("K field edges")
}

pub(super) fn content_insets(plan: &Plan, kind: exact_schema::NodeType) -> bool {
    let v = project(plan);
    k::at_selection_content_insets(&v.nodes, &v.bindings, kind as u8).expect("K insets")
}

pub fn textarea(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_textarea(&v.nodes, &v.bindings, &v.derives, &plan.code, &v.spans, &v.text)
        .expect("K textarea")
}

pub fn growing_textarea(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_growing_textarea(&v.bindings, &v.derives, &plan.code, &v.spans, &v.text)
        .expect("K growing textarea")
}

pub(crate) fn field_policy(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_field_policy(&v.nodes, &v.bindings, &v.events, &v.derives, &plan.code, &v.spans, &v.text)
        .expect("K field policy")
}

pub(crate) fn secure_field_text(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_secure_field_text(&v.nodes, &v.bindings, &v.derives, &plan.code, &v.spans, &v.text)
        .expect("K secure field")
}

pub(crate) fn field_handles(plan: &Plan, event: EventKind) -> bool {
    let v = project(plan);
    k::at_selection_field_handles(&v.nodes, &v.events, event as u8).expect("K field event")
}

pub(crate) fn field_submit(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_field_submit(&v.nodes, &v.events).expect("K field submit")
}

pub(crate) fn field_completion(plan: &Plan) -> bool {
    let v = project(plan);
    k::at_selection_field_completion(&v.nodes, &v.events).expect("K field completion")
}
