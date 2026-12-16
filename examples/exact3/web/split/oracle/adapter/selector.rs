// View is the lead's projection. The route-name and owner tables are
// separate because those fields are absent from View.
fn selector_rows(plan: &Plan) -> (split_view::View,Vec<u32>,Vec<u32>,[u32;3]) {
    let view=split_view::view(plan);
    let code=split_view::code(plan);
    let routes=plan.routes.iter().map(|r|r.name.0).collect();
    let mut derives=vec![];
    for (d,span) in plan.derives.iter().zip(code.derives) {
        derives.extend([d.owner.map_or(split_view::NONE,|a|a.0),(span>>32) as u32,span as u32]);
    }
    #[cfg(test)]
    let seeds=plan.facts.publication_work.any_route_test as u32 | ((plan.facts.publication_work.item_frame_zero as u32)<<1);
    #[cfg(not(test))]
    let seeds=0;
    (view,routes,derives,[code.router,RegionKind::Each as u32,seeds])
}
