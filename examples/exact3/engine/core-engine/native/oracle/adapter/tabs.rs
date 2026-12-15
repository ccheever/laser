use crate::native::packet::Packet;

fn inputs(
    plan: &exact_plan::Plan,
    reader: &ReaderProjection,
    numbers: &NodeNumbers,
    tables: &Tables,
) -> (Packet, Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut nodes: BTreeSet<u32> = tables.roots.iter().copied().collect();
    let mut items = BTreeMap::new();
    for item in &tables.items {
        nodes.insert(item.node.node);
        items.insert(item.node.node, item);
        nodes.extend(item.children.iter().copied());
    }
    let mut p = Packet::new(nodes);
    for (node, at) in p.ids.clone() {
        let mut r = [0; 32];
        r[0] = node;
        if let Some(item) = items.get(&node) {
            r[4] = 1;
            p.children(&mut r, &item.children);
        }
        if let Some(row) = numbers.resolve(reader, node).and_then(|id| reader.get(id)) {
            let props = &row.properties;
            r[2] = 1;
            r[3] = row.layout.is_some_and(|l| l.display == Display::None) as u32;
            r[7] = row.layout.map_or(0, |l| l.appearance as u32);
            r[8] = p.word(props, StringProperty::RoleTokens);
            r[9] = p.column(props, PropId::AccessibilityOrientation);
            r[10] = (props.flag(PropId::AccessibilitySelected as u16) == Some(true)) as u32;
            r[11] = (props.flag(PropId::Disabled as u16) == Some(true)) as u32;
            r[12] = p.column(props, PropId::Rel);
            r[13] = p.word(props, StringProperty::ImageSource);
            r[16] = p.column(props, PropId::ToolbarPlacement);
        }
        if let Some((_, s)) = tables.sides.texts.get(&u64::from(node)) {
            r[14] = p.text(s);
        }
        if let Some((_, s)) = tables.sides.labels.get(&u64::from(node)) {
            r[15] = p.text(s);
        }
        p.words[at as usize..at as usize + 32].copy_from_slice(&r);
    }
    let roots = tables.roots.iter().map(|&id| p.at(id)).collect();
    let entries = tables
        .sides
        .entries
        .values()
        .flat_map(|(v, _)| [v.node, v.outlet, v.modal_group, v.presented_stack])
        .collect();
    let routes = plan.routes.iter().map(|r| r.tab as u32).collect();
    (p, roots, entries, routes)
}
