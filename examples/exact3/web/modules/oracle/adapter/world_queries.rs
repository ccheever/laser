pub(crate) fn admits(&self, plan: &Plan, node: &NodesRow) -> bool {
    let name = node.surface.map(|id| plan.str(plan.surface(id).name));
    crate::kw::k::web_world_admits(
        node.node_type == NodeType::Canvas as u8,
        name.is_some(),
        name.is_some_and(|s| self.contains(s)),
    )
    .unwrap()
}
pub(crate) fn has_live_scale(&self) -> bool {
    crate::kw::k::web_world_has_live_scale(self.scales.len().try_into().unwrap()).unwrap()
}
pub(crate) fn scale(&self, plan: &Plan, node: &NodesRow) -> Option<exact_plan::Code> {
    let name = plan.str(plan.surface(node.surface?).name);
    let (data, ends) = crate::kw::table(self.scales.keys().map(String::as_str));
    let codes: Vec<_> = (1..=ends.len().try_into().unwrap()).collect();
    let index = crate::kw::k::web_world_scale(&data, &ends, &codes, name.as_bytes())
        .unwrap()
        .checked_sub(1)?;
    self.scales.values().nth(index as usize).copied()
}
pub(crate) fn contains(&self, name: &str) -> bool {
    let (data, ends) = crate::kw::table(self.names.iter().map(String::as_str));
    crate::kw::k::web_world_contains(&data, &ends, name.as_bytes()).unwrap()
}
pub(crate) fn surface_name<'a>(&self, plan: &'a Plan, node: &NodesRow) -> Option<&'a str> {
    let name = plan.str(plan.surface(node.surface?).name);
    let selected = crate::kw::k::web_world_surface_name(
        node.node_type == NodeType::Canvas as u8,
        1,
        self.contains(name),
    )
    .unwrap();
    (selected != 0).then_some(name)
}
pub(crate) fn on_route(&self, plan: &Plan, runner: &exact_core_engine::DevStyleSnapshot) -> bool {
    if !self.enabled() {
        return false;
    }
    let mut route = Plan::new(plan);
    route.facts.route_arms = Some(crate::regions::selection(plan, runner));
    let (admitted, included): (Vec<u8>, Vec<u8>) = route
        .nodes
        .iter()
        .map(|n| {
            let world = self.admits(plan, &n);
            (
                u8::from(world),
                u8::from(world && crate::regions::included(&route, n.parent, n.arm)),
            )
        })
        .unzip();
    crate::kw::k::web_world_on_route(self.enabled(), &admitted, &included).unwrap()
}
