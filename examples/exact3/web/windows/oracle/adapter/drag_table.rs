fn selection(drags: &HeightDrags, snapshot: bool) -> Result<bool, Refusal> {
    use crate::windows_k as k;
    let status = k::web_height_selection(&drags.table, snapshot).unwrap();
    if status > 1 {
        return Err((
            NodesId((status >> 32) as u32),
            k::bytes("drag_error", |dst| {
                k::web_height_message(status as u32, &[], dst).unwrap()
            }),
        ));
    }
    assert!(status >= 0);
    Ok(status == 1)
}

fn literal<'a>(plan: &'a Plan, code: exact_plan::Code) -> Option<&'a str> {
    let mut value = [0];
    (crate::windows_k::web_window_literal(plan.code(code), &mut value).unwrap() == 3)
        .then(|| plan.str(exact_plan::StrId(value[0] as u32)))
}

pub(crate) fn selected<'a>(plan: &'a Plan<'_>) -> Option<&'a HeightDrags> {
    checked(plan)
        .as_ref()
        .ok()
        .filter(|drags| selection(drags, false).unwrap())
}
pub(crate) fn attributes(plan: &Plan, site: NodesId, mut emit: impl FnMut(&str, u32)) {
    if let Some(shape) = selected(plan) {
        let mut attrs = [0; 2];
        assert_eq!(
            crate::windows_k::web_height_attributes(&shape.table, site.0, &mut attrs).unwrap(),
            0
        );
        for (key, id) in ["data-exact-height-target", "data-exact-height-for"]
            .into_iter()
            .zip(attrs)
        {
            if id != 0 {
                emit(key, id - 1)
            }
        }
    }
}
