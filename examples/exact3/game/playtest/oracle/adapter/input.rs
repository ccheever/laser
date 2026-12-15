pub(crate) fn authorize_gesture<'a>(
    &self,
    player: Player,
    gid: Option<&'a str>,
) -> Result<Option<&'a str>, PlaytestError> {
    let id = gid.unwrap_or_default();
    match pt::pt_lease(&self.leases, player.0, id.as_bytes(), gid.is_some(), false).unwrap() {
        1 => Err(PlaytestError::InvalidGestureId("must be non-empty".into())),
        2 => Err(PlaytestError::InvalidGestureId(format!(
            "length {} exceeds {MAX_GESTURE_ID_BYTES} bytes",
            id.len()
        ))),
        3 => Err(PlaytestError::GestureRetired(id.into())),
        4 => Err(PlaytestError::GestureOwned {
            player: player.0,
            owner: self.active_gesture(player).unwrap().to_owned(),
        }),
        5 => unreachable!(),
        _ => Ok(gid),
    }
}

pub fn active_gesture(&self, player: Player) -> Option<&str> {
    let r = pt::pt_lease(&self.leases, player.0, &[], false, true).unwrap();
    let p = r as u32 as usize;
    (r != 0).then(|| std::str::from_utf8(&self.leases[p..p + (r >> 32) as usize]).unwrap())
}

pub(crate) fn commit_input(&mut self, op: u32, player: Player, gid: Option<&str>, data: &[u8]) {
    let id = gid.unwrap_or_default().as_bytes();
    let mut next = vec![0; self.leases.len() + id.len() + data.len() + 12];
    let n = pt::pt_input(&self.leases, op, player.0, id, data, &mut next).unwrap();
    next.truncate(usize::try_from(n).unwrap());
    self.leases = next;
}

pub(crate) fn finish_self_completing_gesture(&mut self, player: Player, gid: Option<&str>) {
    self.commit_input(0, player, gid, &[]);
}

pub(crate) fn pointer_state(
    &mut self,
    player: Player,
    gid: Option<&str>,
    view: ViewId,
    ap: ActivePointer,
    phase: PointerPhase,
) {
    let data = [
        view.0,
        ap.pos_px[0].to_bits(),
        ap.pos_px[1].to_bits(),
        ap.view_size_px[0],
        ap.view_size_px[1],
        ap.scale.to_bits(),
    ];
    let mut payload = [0; 25];
    for (i, x) in data.iter().enumerate() {
        payload[4 * i..4 * i + 4].copy_from_slice(&x.to_le_bytes());
    }
    let op = pt::pt_pointer_operation(match phase {
        PointerPhase::Down => 0,
        PointerPhase::Move => 1,
        PointerPhase::Up => 2,
        PointerPhase::Cancel => 3,
    })
    .unwrap();
    self.commit_input(op, player, gid, &payload);
}

pub(super) fn active_rows(&self, tag: u8, player: u32) -> Vec<u32> {
    let mut rows = vec![0; self.leases.len() / 6];
    let n = pt::pt_active(&self.leases, tag, player, &mut rows).unwrap();
    rows.truncate(n as usize);
    rows
}

pub(super) fn pointer_row(&self, i: u32) -> (u8, ViewId, ActivePointer) {
    let s = &self.leases[i as usize..];
    let word = |off: usize| u32::from_le_bytes(s[off..off + 4].try_into().unwrap());
    (
        s[1],
        ViewId(word(6)),
        ActivePointer {
            pos_px: [f32::from_bits(word(10)), f32::from_bits(word(14))],
            view_size_px: [word(18), word(22)],
            scale: f32::from_bits(word(26)),
        },
    )
}
