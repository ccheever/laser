pub fn managed(plan: &Plan, node: &NodesRow) -> bool {
    crate::kw::k::web_preview_managed(
        (node.node_type == NodeType::WebView as u8).into(),
        node.handlers.len,
        value(plan, node, PropId::Src).is_some().into(),
        value(plan, node, PropId::Sandbox).unwrap_or("").as_bytes(),
    )
    .unwrap()
}
