pub fn required_inputs(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_required_inputs(&v.nodes, plan.timers.len().try_into().unwrap())
        .expect("K required inputs")
}

pub fn literal_string(plan: &exact_plan::Plan, expr: exact_plan::Code) -> Option<&str> {
    let v = at_views::project(plan);
    let id = crate::at_bridge::at_selection_literal_string(&v.derives, &plan.code, plan.code(expr))
        .expect("K literal string");
    (id != u32::MAX).then(|| plan.str(exact_plan::StrId(id)))
}

pub fn reports(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_reports(&v.nodes, &v.events).expect("K reports")
}
