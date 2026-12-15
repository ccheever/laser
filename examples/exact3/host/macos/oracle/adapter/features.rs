// Lend the plan columns once. The tag array is the schema wire vocabulary,
// in the same order as the reads in node_features.lsrk.
fn node_features(plan: &Plan) -> (crate::adapter::tables::Tables, u32) {
    use exact_plan::BindingKind;
    let tags = [
        BindingKind::Prop as u32, BindingKind::Style as u32,
        PropId::Href as u32, PropId::Target as u32,
        PropId::AccessibilityKeyShortcuts as u32, PropId::AccessibilityRole as u32,
        exact_schema::StyleId::Appearance as u32, PropId::SemanticTag as u32,
        PropId::Type as u32, PropId::Multiple as u32, PropId::MenuPlacement as u32,
        PropId::AccessibilitySelected as u32, PropId::AccessibilityChecked as u32,
        NodeType::TextInput as u32, NodeType::Control as u32,
    ];
    let table = crate::adapter::tables::Tables::new(plan);
    let types: Vec<_> = plan.nodes.iter().map(|n| n.node_type).collect();
    let flags = crate::adapter::k::mac_node_features(
        &table.p, &table.text, &plan.code, &types, &tags,
    ).unwrap();
    (table, flags)
}

fn plan_uses_prop(table: &crate::adapter::tables::Tables, prop: PropId) -> bool {
    let p = &table.p;
    crate::adapter::k::mac_has_prop(&p[p[5] as usize..p[6] as usize],
        exact_plan::BindingKind::Prop as u32, prop as u32).unwrap()
}
