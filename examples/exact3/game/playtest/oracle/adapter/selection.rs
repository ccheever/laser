pub(super) fn held(&self, player: u32) -> Vec<(u8, String)> {
    let mut buf = Vec::new();
    for ev in self.sim.holding() {
        let (tag, name) = match ev.kind {
            InputKind::Pressed(name) => (1, name),
            _ => (0, String::new()),
        };
        buf.extend([tag, ev.player.0]);
        crate::clock::field(&mut buf, name.as_bytes());
    }
    let mut indices = vec![0; buf.len() / 6];
    let n = pt::pt_actions(&buf, player, &mut indices).unwrap();
    indices[..n as usize]
        .iter()
        .map(|&i| {
            let row = &buf[i as usize..];
            let n = u32::from_le_bytes(row[2..6].try_into().unwrap()) as usize;
            (row[1], String::from_utf8(row[6..6 + n].to_vec()).unwrap())
        })
        .collect()
}
fn held_actions_for_player(&self, player: Player) -> Vec<String> {
    self.held(player.0.into())
        .into_iter()
        .map(|(_, name)| name)
        .collect()
}
