pub fn scalar_clear(p: &Plan, word: Option<&str>) -> bool {
    word.is_some_and(|s| {
        crate::paint_ffi::cp_baked_scalar_clear(
            s.as_bytes(),
            crate::theme::any_token(p, s).is_some(),
        )
        .unwrap()
    })
}
pub fn mounts_any(p: &Plan, bindings: &BTreeSet<exact_plan::BindingsId>) -> bool {
    let span = exact_core_regions::template::interval(p);
    let mut nodes = Vec::new();
    for node in p.nodes.iter() {
        for id in node.bindings.iter() {
            nodes.extend([
                id.0,
                id.0 + 1,
                crate::regions::in_forest(p, span, node) as u32,
            ]);
        }
    }
    let ids = bindings.iter().map(|id| id.0).collect::<Vec<_>>();
    crate::paint_ffi::cp_baked_mounts_any(&nodes, &ids).unwrap()
}
pub fn needs_table(
    p: StylePropId,
    v: &exact_plan::Value,
    declaration: &crate::Declaration,
) -> bool {
    let tag = match declaration {
        crate::Declaration::Set(_) => 0,
        crate::Declaration::Clear => 1,
        _ => 2,
    };
    let names = Some(exact_core::style_ir::named::NAMED_STYLES);
    let clear = v
        .as_str()
        .is_some_and(|s| crate::paint_ffi::cp_baked_scalar_clear(s.as_bytes(), false).unwrap());
    crate::paint_ffi::cp_baked_needs_table(
        tag,
        scalar(p, v, names).is_some(),
        v.as_str().is_some(),
        clear,
    )
    .unwrap()
}
