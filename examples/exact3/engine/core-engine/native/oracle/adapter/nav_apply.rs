pub fn apply(&mut self, node: u32, update: NavUpdate) {
    self.routes.set(node, update.route);
    let children = update.children.unwrap_or_else(|| {
        self.nodes
            .get(&node)
            .map_or_else(Vec::new, |old| old.children.clone())
    });
    self.nodes.set(
        node,
        Some(NavNode {
            facts: update.facts,
            children,
            name: update.name,
            scrolls: update.scrolls,
            disabled: update.disabled,
            symbol: update.symbol,
        }),
    );
}
pub fn remove(&mut self, node: u32) {
    self.routes.set(node, None);
    self.nodes.set(node, None);
}
