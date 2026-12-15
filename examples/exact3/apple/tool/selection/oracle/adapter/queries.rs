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

pub(crate) fn native_property(plan: &exact_plan::Plan, props: &[exact_schema::PropId]) -> bool {
    let v = at_views::project(plan);
    let ids = props.iter().map(|&id| id as u32).collect::<Vec<_>>();
    crate::at_bridge::at_selection_native_property(&v.bindings, &ids).expect("K native property")
}

pub fn heading(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_heading(&v.bindings).expect("K heading")
}

pub fn test_identifiers(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_test_identifiers(&v.bindings).expect("K test identifiers")
}

pub fn autofocus(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_autofocus(&v.bindings).expect("K autofocus")
}

pub fn drag_links(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_drag_links(&v.bindings).expect("K drag links")
}

pub fn drag_assets(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_drag_assets(&v.bindings).expect("K drag assets")
}

pub fn spring_links(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_spring_links(&v.bindings).expect("K spring links")
}

pub fn hrefs(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_hrefs(&v.bindings).expect("K hrefs")
}

pub fn viewport(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_viewport(&v.bindings).expect("K viewport")
}

pub fn navigation_chrome(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_navigation_chrome(&v.bindings, &v.events, plan.router.is_some()).expect("K navigation chrome")
}

pub fn local_drops(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_local_drops(&v.bindings, &v.events).expect("K local drops")
}

pub fn keyboard_geometry(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_keyboard_geometry(&v.events).expect("K keyboard geometry")
}
