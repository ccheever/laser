pub fn apply(&mut self, node: u32, entry: DialogEntry) {
    self.roots.set(node, Some(entry.0))
}
pub fn remove(&mut self, node: u32) {
    self.roots.set(node, None)
}
pub fn independent(
    &self,
    scene: &exact_scene::Snapshot,
    node: u32,
    next: Option<&DialogEntry>,
) -> bool {
    let mut p = packet::Packet::new(Default::default());
    for n in std::iter::successors(Some(node), |&n| scene.parent(n)) {
        let at = p.words.len();
        if !packet::fits(at, 32) {
            return false;
        }
        if at > 32 {
            p.words[at - 31] = at as u32;
        }
        p.words.resize(at + 32, 0);
        if let Some(v) = self.roots.get(n) {
            v.attach(&mut p, at, true)
        }
    }
    if let Some(e) = next {
        e.0.attach(&mut p, 0, true)
    }
    if p.overflow {
        return false;
    }
    let mut new = [0; 32];
    new.copy_from_slice(&p.words[..32]);
    p.words[..32].fill(0);
    ce_native_abi::ce_native_delta(&p.words, &p.pool, &new, UIKIT_BAR_MENUS).unwrap() == 1
}
pub fn menu_for(
    &self,
    scene: &exact_scene::Snapshot,
    node: u32,
    entry: &DialogEntry,
) -> Option<exact_scene::ContextMenu> {
    let mut p = packet::Packet::new(self.roots.keys().copied().collect());
    p.check().ok()?;
    for (&n, v) in self.roots.iter() {
        let at = p.at(n) as usize;
        v.attach(&mut p, at, true);
    }
    entry.0.attach(&mut p, 0, true);
    p.check().ok()?;
    let name = p.words[15];
    p.words[..32].fill(0);
    let shown = scene.row::<exact_scene::ContextMenu>(node).map(|(m, _)| *m);
    let target = ce_native_abi::ce_native_menu_target(
        &p.words,
        &p.pool,
        name,
        shown.map_or(0, |m| m.target),
        UIKIT_BAR_MENUS,
    )
    .unwrap();
    if target as u32 != 1 {
        return None;
    }
    if UIKIT_BAR_MENUS {
        return shown;
    }
    Some(exact_scene::ContextMenu::new(node, (target >> 32) as u32))
}
