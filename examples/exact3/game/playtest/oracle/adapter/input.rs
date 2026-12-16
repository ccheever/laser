pub(crate) fn authorize_gesture<'a>(
    &self,
    player: Player,
    gid: Option<&'a str>,
) -> Result<Option<&'a str>, PlaytestError> {
    let id = gid.unwrap_or_default();
    match pt::pt_lease(&self.leases, player.0, id.as_bytes(), gid.is_some(), false).unwrap() {
        1 | 2 => {
            let mut dst = [0; 64];
            let n = pt::pt_id_detail(id.len() as u64, &mut dst).unwrap();
            Err(PlaytestError::InvalidGestureId(
                String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
            ))
        }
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

fn submit(&mut self, op: u32, admitted: bool, player: Player, gid: Option<&str>, name: &str) {
    let id = gid.unwrap_or_default().as_bytes();
    let mut next = vec![0; self.leases.len() + id.len() + name.len() + 12];
    let n = pt::pt_submit(
        &self.leases,
        op,
        admitted,
        player.0,
        id,
        name.as_bytes(),
        &mut next,
    )
    .unwrap();
    if n != -3 {
        next.truncate(usize::try_from(n).unwrap());
        self.leases = next;
    }
}

pub(crate) fn finish_self_completing_gesture(&mut self, player: Player, gid: Option<&str>) {
    self.submit(0, true, player, gid, "");
}

pub(crate) fn pointer_state(
    &mut self,
    player: Player,
    gid: Option<&str>,
    view: ViewId,
    pos: [f32; 2],
    size: [u32; 2],
    scale: f32,
    phase: PointerPhase,
) {
    let row = pt::PtContact {
        player: player.0.into(),
        view: view.0,
        x: pos[0].to_bits(),
        y: pos[1].to_bits(),
        width: size[0],
        height: size[1],
        scale: scale.to_bits(),
    };
    let id = gid.unwrap_or_default().as_bytes();
    let phase = match phase {
        PointerPhase::Down => 0,
        PointerPhase::Move => 1,
        PointerPhase::Up => 2,
        PointerPhase::Cancel => 3,
    };
    let mut next = vec![0; self.leases.len() + id.len() + 37];
    let n = pt::pt_pointer_commit(&self.leases, id, phase, &row, &mut next).unwrap();
    next.truncate(usize::try_from(n).unwrap());
    self.leases = next;
}

pub(super) fn active_rows(&self, tag: u8, player: u32) -> Vec<pt::PtContact> {
    let mut order = vec![0; self.leases.len() / 6];
    let mut rows = vec![pt::PtContact::default(); order.len()];
    let n = pt::pt_contacts(&self.leases, tag, player, &mut order, &mut rows).unwrap();
    rows.truncate(n as usize);
    rows
}
