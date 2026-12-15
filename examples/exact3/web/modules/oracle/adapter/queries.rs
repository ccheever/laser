pub(crate) fn admits_view(&self, plan: &Plan, node: &NodesRow) -> bool {
    crate::kw::k::web_modules_admits_view(
        self.enabled(),
        node.node_type == exact_kernel_style::NodeType::NativeView as u8,
        native_view_tag(plan, node).is_some_and(|s| self.views.contains_key(s)),
    )
    .unwrap()
}
pub(crate) fn view_tag<'a>(&self, plan: &'a Plan, node: &NodesRow) -> Option<&'a str> {
    let name = native_view_tag(plan, node)?;
    let selected = crate::kw::k::web_modules_view_tag(
        self.enabled(),
        node.node_type == exact_kernel_style::NodeType::NativeView as u8,
        self.views.contains_key(name),
        1,
    )
    .unwrap();
    (selected != 0).then_some(name)
}
pub(crate) fn has_operation(&self, source: &str) -> bool {
    let (data, ends) = crate::kw::table(self.ops.keys().map(String::as_str));
    crate::kw::k::web_modules_has_operation(&data, &ends, source.as_bytes()).unwrap()
}
pub(crate) fn data_operations(&self, plan: &Plan) -> BTreeSet<String> {
    let keys: Vec<_> = self.ops.keys().collect();
    let local: Vec<u8> = keys
        .iter()
        .map(|key| self.is_local(plan, key).into())
        .collect();
    let id = |s| {
        keys.binary_search_by(|name| name.as_str().cmp(plan.str(s)))
            .map_or(0, |i| u32::try_from(i + 1).unwrap())
    };
    let resources: Vec<_> = plan.resources.iter().map(|r| id(r.source)).collect();
    let sends: Vec<_> = exact_plan::bytecode::instructions(&plan.code)
        .filter_map(Result::ok)
        .filter(|i| i.op == Opcode::Send)
        .map(|i| id(StrId(i.args[1] as u32)))
        .collect();
    let mut out = vec![0; keys.len()];
    let count =
        crate::kw::k::web_modules_data_operations(&local, &resources, &sends, &mut out).unwrap();
    out[..usize::try_from(count).unwrap()]
        .iter()
        .map(|&i| keys[i as usize].clone())
        .collect()
}
pub(crate) fn is_local(&self, plan: &Plan, name: &str) -> bool {
    let pkg = self
        .ops
        .get(name)
        .map(|&i| plan.str(plan.modules[i].package));
    crate::kw::k::web_modules_is_local(pkg.is_some(), pkg.unwrap_or("").as_bytes()).unwrap()
}
