pub fn native_hints(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let tabs: Vec<_> = plan.routes.iter().map(|r| u8::from(r.tab)).collect();
    let result = crate::at_fields::ffi::at_selection_native_hints(
        &v.nodes, &v.bindings, &plan.code, &v.spans, &v.text, &tabs,
        exact_core_link::plan_uses_foreground_blur(plan), press_haptics(plan),
    ).expect("K field hints");
    at_fields_trace("native_hints");
    result
}

pub fn native(plan: &exact_plan::Plan, kind: &str) -> bool {
    let v = at_views::project(plan);
    let result = crate::at_fields::ffi::at_selection_native(
        &v.nodes, &v.bindings, &v.derives, &plan.code, &v.spans, &v.text, kind.as_bytes(),
    ).expect("K native kind");
    at_fields_trace("native");
    result
}

pub fn literal_string(plan: &exact_plan::Plan, expr: exact_plan::Code) -> Option<&str> {
    let v = at_views::project(plan);
    let id = crate::at_fields::ffi::at_selection_literal_string(
        &v.derives, &plan.code, plan.code(expr),
    ).expect("K literal string");
    at_fields_trace("literal_string");
    (id != u32::MAX).then(|| plan.str(exact_plan::StrId(id)))
}
