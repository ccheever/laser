fn row(
    owner: &Owner,
    scope: Option<ViewId>,
    slot: u8,
    parts: u32,
    clip: Option<ClipKey>,
) -> (crate::g2::G2Held, &[u8]) {
    let (instance, first, second, key) = match owner {
        Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
        Owner::Instance { scope, key } => (1, scope.0, scope.1, &key[..]),
    };
    let [x, y, w, h] = clip.unwrap_or_default();
    let view = scope.map_or(0, |v| u64::from(v.0) + 1);
    (
        crate::g2::G2Held {
            view,
            slot: slot.into(),
            instance,
            first,
            second,
            parts,
            clipped: clip.is_some().into(),
            x,
            y,
            w,
            h,
            ..Default::default()
        },
        key,
    )
}

fn old(row: &crate::g2::G2Held) -> (u32, Option<ClipKey>) {
    (
        row.parts,
        (row.clipped != 0).then_some([row.x, row.y, row.w, row.h]),
    )
}

fn find_held(&self, scope: Option<ViewId>, owner: &Owner, slot: u8) -> usize {
    let (row, key) = Self::row(owner, scope, slot, 0, None);
    crate::g2::g2_held_find(&self.held, &self.keys, &row, key).unwrap() as usize
}

fn edit_held(&mut self, i: usize, row: crate::g2::G2Held, key: &[u8], forget: bool) {
    let n = self.held.len();
    let used = self.keys.len();
    if i == n {
        self.held.push(Default::default());
        self.keys.resize(used + key.len(), 0);
    }
    let sizes = crate::g2::g2_held_edit(
        &mut self.held,
        &mut self.keys,
        n.try_into().unwrap(),
        used.try_into().unwrap(),
        i.try_into().unwrap(),
        &row,
        key,
        forget,
    )
    .unwrap();
    assert_ne!(sizes, u64::MAX);
    self.held.truncate(sizes as u32 as usize);
    self.keys.truncate((sizes >> 32) as usize);
}

fn update_held(
    &mut self,
    i: usize,
    scope: Option<ViewId>,
    owner: &Owner,
    slot: u8,
    parts: u32,
    clip: Option<ClipKey>,
) {
    let (row, key) = Self::row(owner, scope, slot, parts, clip);
    self.edit_held(i, row, key, false);
}

fn pending_view(&mut self, view: ViewId, consume: bool) -> bool {
    let count = self.pending_views.len();
    if !consume {
        self.pending_views.push(0);
    }
    let n = crate::g2::g2_hud_pending(
        &mut self.pending_views,
        count.try_into().unwrap(),
        view.0,
        consume,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    self.pending_views.truncate(n as usize);
    (n as usize) != count
}

fn drain_forgotten_views(&mut self, out: &mut Records<'_>) {
    let Some(scope) = out.view() else { return };
    if !self.pending_view(scope, true) {
        return;
    }
    let mut i = 0usize;
    loop {
        let next = crate::g2::g2_forget_view(&self.held, i.try_into().unwrap(), scope.0).unwrap();
        if next == 0 {
            break;
        }
        i = next as u32 as usize;
        let row = self.held[i];
        let owner = match row.instance {
            0 => Owner::Entity(exact_game_core::Entity {
                index: row.first,
                generation: row.second,
            }),
            1 => Owner::Instance {
                scope: (row.first, row.second),
                key: self.keys[row.start as usize..][..row.length as usize].into(),
            },
            _ => unreachable!(),
        };
        let (parts, clip) = Self::old(&row);
        self.edit_held(i, Default::default(), &[], true);
        Self::remove_parts(out, &owner, Self::base_part(row.slot as u8), 0, parts);
        self.release_clip(out, clip);
    }
}
