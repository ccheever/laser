pub fn apply(&mut self, node: u32, entry: DialogEntry) {
    self.roots.set(node, entry.root);
    self.ids.set(node, entry.id);
    self.parts.set(node, entry.part);
}
pub fn remove(&mut self, node: u32) {
    self.roots.set(node, None);
    self.ids.set(node, None);
    self.parts.set(node, None);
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
        if at > 32 {
            p.words[at - 31] = u32::try_from(at).unwrap();
        }
        p.words.resize(at + 32, 0);
        p.words[at + 7] = self.roots.get(&n).is_some() as u32;
    }
    if let Some((props, _)) = self.parts.get(&node) {
        p.words[47] = p.column(props, PropId::ContextPopover)
    }
    if let Some(s) = self.ids.get(&node) {
        p.words[56] = p.text(s)
    }
    let mut new = [0; 32];
    if let Some(e) = next {
        new[7] = e.root.is_some() as u32;
        new[24] = e.id.as_ref().map_or(0, |s| p.text(s));
        if let Some((props, _)) = &e.part {
            new[15] = p.column(props, PropId::ContextPopover);
            new[17] = p.column(props, PropId::Commandfor);
            new[18] = p.column(props, PropId::Popovertarget);
            new[20] = p.column(props, PropId::Command);
        }
    }
    ce_native_abi::ce_native_delta(&p.words, &p.pool, &new, UIKIT_BAR_MENUS).unwrap() == 1
}
pub fn menu_for(
    &self,
    scene: &exact_scene::Snapshot,
    node: u32,
    entry: &DialogEntry,
) -> Option<exact_scene::ContextMenu> {
    let mut p = packet::Packet::new(Default::default());
    let name = entry
        .part
        .as_ref()
        .map_or(0, |(props, _)| p.column(props, PropId::ContextPopover));
    for (&n, s) in self.ids.iter() {
        let mut r = [0; 32];
        r[0] = n;
        r[24] = p.text(s);
        p.words.extend(r);
    }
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
