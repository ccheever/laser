pub(crate) fn scope(snap: &Snapshot, id: u32) -> [u32; 4] {
    snap.row::<ColourScope>(id)
        .map_or([0; 4], |(s, _)| [s.scheme, s.accent, s.light, s.dark])
}
pub(crate) fn chain(snap: &Snapshot, node: u32) -> Vec<u32> {
    std::iter::successors(Some(node), |id| snap.parent(*id))
        .take(crate::MAX_SCENE_DEPTH)
        .flat_map(|id| scope(snap, id))
        .collect()
}
pub(crate) fn effective_dark(snap: &Snapshot, node: u32, host: bool, ignore: bool) -> bool {
    k::ah_effective_scope(&chain(snap, node), host, ignore, false).unwrap() != 0
}
fn update(sent: &mut impl ScopeRows, id: u32, row: [u32; 4], op: u32, live: bool) -> u32 {
    let [a, b, c, d] = sent.get_row(id).unwrap_or_default();
    let action = k::ah_scope_delta(op, &[a, b, c, d], &row, live).unwrap();
    if action & 4 != 0 {
        sent.drop_row(id);
    }
    if action & 8 != 0 {
        sent.put_row(id, row);
    }
    action
}
pub(crate) fn record_whole_scope(snap: &Snapshot, id: u32, sent: &mut impl ScopeRows) {
    let row = scope(snap, id);
    if k::ah_scope_capture(row[0], row[1]).unwrap() {
        update(sent, id, row, 4, true);
    }
}
pub(crate) fn collect_scope_invalidations(
    snap: &Snapshot,
    rev: &Revision,
    moved: &[u32],
    sent: &mut impl ScopeRows,
) -> ScopeInvalidations {
    let mut scheme = Traversal::default();
    let mut accent = Traversal::default();
    let mut notify = |id, op, row, live| {
        let action = update(sent, id, row, op, live);
        scheme.append(&[id], action, 1);
        accent.append(&[id], action, 2);
    };
    for &id in moved {
        notify(id, 0, scope(snap, id), true)
    }
    for r in &rev.removals {
        let id = r.key as u32;
        let op = k::ah_scope_remove(
            r.table,
            Table::ColourScope as u32,
            Table::Node as u32,
            snap.row::<ColourScope>(id).is_some(),
        )
        .unwrap();
        if op != 0 {
            notify(id, op, [0; 4], snap.item(id).is_some());
        }
    }
    for r in &rev.scopes {
        notify(r.node, 3, [r.scheme, r.accent, r.light, r.dark], true)
    }
    let walk = |mut work: Traversal, accent: bool| {
        let mut roots = ScopeStore::new();
        for &id in work.values() {
            roots.put_row(id, [0; 4]);
        }
        let mut visited = ScopeStore::new();
        let mut published = Traversal::default();
        while let Some(id) = work.pop() {
            let item = snap.item(id);
            let result = k::ah_scope_visit(
                accent,
                roots.get_row(id).is_some(),
                visited.get_row(id).is_some(),
                item.is_some(),
                crate::dynamic_colours::node_follows_accent(snap, id),
                scope(snap, id)[accent as usize],
            )
            .unwrap();
            if result & 1 != 0 {
                visited.put_row(id, [0; 4]);
            }
            published.append(&[id], result, 2);
            work.append(item.map_or(&[][..], |v| v.children.as_slice()), result, 4);
        }
        published.values().to_vec()
    };
    ScopeInvalidations {
        scheme: walk(scheme, false),
        accent: walk(accent, true),
    }
}
pub(crate) fn mat(m: &Material) -> [u32; 5] {
    [
        m.material,
        m.button_style,
        m.tinted,
        m.tint_light,
        m.tint_dark,
    ]
}
pub(crate) fn material_background_rgba(m: &Material, dark: bool) -> Option<u32> {
    let value = k::ah_material_background_rgba(&mat(m), dark).unwrap();
    (value != 0).then_some(value as u32)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_material_fallback(
    m: &Material,
    dark: bool,
    bg: &mut u32,
    top: &mut f32,
    right: &mut f32,
    bottom: &mut f32,
    left: &mut f32,
    bt: &mut u32,
    br: &mut u32,
    bb: &mut u32,
    bl: &mut u32,
) {
    let mut paint = [
        *bg,
        top.to_bits(),
        right.to_bits(),
        bottom.to_bits(),
        left.to_bits(),
        *bt,
        *br,
        *bb,
        *bl,
    ];
    if k::ah_material_fallback(&mat(m), dark, &mut paint).unwrap() {
        *bg = paint[0];
        for (i, p) in [top, right, bottom, left].into_iter().enumerate() {
            *p = f32::from_bits(paint[i + 1])
        }
        [*bt, *br, *bb, *bl] = [paint[5], paint[6], paint[7], paint[8]];
    }
}
