// Both K consumers borrow the same plan columns. The request tags select
// whether the plan projection consumes the body or the derive pool.
pub(super) fn paged(plan: &exact_plan::Plan, code: exact_plan::Code, derives: &[u32]) -> bool {
    use crate::windows_k as k;
    let body = plan.code(code);
    let pages = plan
        .resource_pages
        .iter()
        .map(|p| p.resource.0)
        .collect::<Vec<_>>();
    let resources = plan
        .resources
        .iter()
        .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len])
        .collect::<Vec<_>>();
    let types = plan
        .types
        .iter()
        .flat_map(|t| {
            [
                t.kind as u32,
                t.elem.map_or(u32::MAX, |a| a.0),
                t.fields.start,
                t.fields.len,
            ]
        })
        .collect::<Vec<_>>();
    let request = k::web_window_page_source(body, &pages, &resources, &types).unwrap();
    k::observed("page_source");
    let (data, derive, index) = match request {
        -1 => return false,
        -2 => return true,
        -3 => (body, false, 0),
        id => (plan.code.as_ref(), true, u32::try_from(id).unwrap()),
    };
    let fields = plan.fields.iter().map(|f| f.ty.0).collect::<Vec<_>>();
    match k::plan_code_project(
        data,
        derive,
        index,
        derives,
        &pages,
        &resources,
        &types,
        &fields,
        &mut [0; 4],
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        other => panic!("invalid projection {other}"),
    }
}
