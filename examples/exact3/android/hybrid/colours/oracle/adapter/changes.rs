pub(crate) fn argb_to_rgba(argb: u32) -> u32 {
    k::ah_colour_paint(argb, 4, 0).unwrap()
}

fn interest(snap: &Snapshot, id: u32) -> u32 {
    let mut roles = Vec::new();
    if let Some((row, _)) = snap.row::<ColourRoles>(id) {
        roles.extend(row.roles().map(|(_, role)| role as u32));
    }
    #[cfg(exact_canvas_images)]
    let ink = snap
        .row::<exact_scene::ImageStyle>(id)
        .map_or(0, |(s, _)| s.symbol_ink);
    #[cfg(not(exact_canvas_images))]
    let ink = 0;
    k::ah_colour_interest(&roles, ink).unwrap()
}

pub(crate) fn node_follows_accent(snap: &Snapshot, id: u32) -> bool {
    interest(snap, id) & 1 != 0
}

fn chain(snap: &Snapshot, id: u32) -> Vec<u32> {
    std::iter::successors(Some(id), |i| snap.parent(*i))
        .take(crate::MAX_SCENE_DEPTH)
        .collect()
}

pub(crate) fn record_whole_accent_text(snap: &Snapshot, id: u32, state: &mut DynamicColourState) {
    if interest(snap, id) & 2 != 0 {
        state.set_accent_text(id, chain(snap, id));
    }
}

pub(crate) fn collect_role_invalidations(
    snap: &Snapshot,
    rev: &Revision,
    scope_changed: &[u32],
    reparented_roots: &[u32],
    state: &mut DynamicColourState,
) -> Vec<u32> {
    let mut out = crate::material::Traversal::default();
    let mut changed = crate::material::Traversal::default();
    let mut change = |id, kind| {
        let action = k::ah_colour_change(kind, interest(snap, id) & 2 != 0).unwrap();
        if action & 1 != 0 {
            state.remove_accent_text(id);
        }
        if action & 2 != 0 {
            state.set_accent_text(id, chain(snap, id));
        }
        changed.append(&[id], action, 4);
        out.append(&[id], action, 8);
    };
    #[cfg(exact_canvas_images)]
    let image = Table::ImageStyle as u32;
    #[cfg(not(exact_canvas_images))]
    let image = u32::MAX;
    let tables = [
        Table::Node as u32,
        Table::ColourRoles as u32,
        image,
        Table::Paint as u32,
        Table::Material as u32,
    ];
    for r in &rev.removals {
        let kind = k::ah_colour_removed(r.table, &tables).unwrap();
        change(r.key as u32, kind);
    }
    for r in &rev.colour_roles {
        change(r.node, 5);
    }
    #[cfg(exact_canvas_images)]
    for r in &rev.imagery {
        change(r.node, 6);
    }
    for r in &rev.paints {
        changed.append(&[r.node], 1, 1);
    }
    for r in &rev.materials {
        changed.append(&[r.node], 1, 1);
    }
    changed.append(scope_changed, 1, 1);
    changed.append(reparented_roots, 1, 1);
    let mut bank = Vec::new();
    let mut ids = Vec::new();
    loop {
        let result = k::ah_colour_wave(
            &state.accent_ancestors.0,
            changed.values(),
            &mut bank,
            &mut ids,
        )
        .unwrap();
        assert_ne!(result, u64::MAX);
        let capacity = (result >> 32) as usize;
        let size = result as u32 as usize;
        if capacity == 0 {
            for &id in &ids[..size] {
                state.set_accent_text(id, chain(snap, id));
            }
            out.append(&ids[..size], 1, 1);
            return out.values().to_vec();
        }
        bank.resize(capacity, 0);
        ids.resize(size, 0);
    }
}
