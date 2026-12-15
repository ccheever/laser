pub fn apply(&mut self, node: u32, update: NavUpdate) {
    let old = self.nodes.get(node).map_or(&[][..], |v| &v.edges[..]);
    let payload = Payload::pack(
        update.children.is_some() as u32,
        &update.row,
        &update.pool,
        old,
        update.children.as_deref().unwrap_or_default(),
    );
    self.nodes.set(node, Some(payload));
}
pub fn remove(&mut self, node: u32) {
    self.nodes.set(node, None)
}
