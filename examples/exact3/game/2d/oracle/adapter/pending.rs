pub(crate) fn pending_particle() -> [u8; 48] {
    let mut bytes = [0; 48];
    assert!(crate::g2::g2_pending_particle(cfg!(debug_assertions) as u32, &mut bytes).unwrap());
    bytes
}

pub(crate) fn resolve_pending(
    pending: &mut Vec<(usize, exact_game_fx::Frame)>,
    payloads: &mut [[u8; 48]],
    mut resolve: impl FnMut(exact_game_fx::Frame) -> Option<[u8; 48]>,
    mut write: impl FnMut(usize, &[u8; 48]),
) {
    let total = pending.len().try_into().unwrap();
    let mut cursor = [0; 3];
    loop {
        match crate::g2::g2_pending_request(total, &cursor).unwrap() {
            0 => {
                pending.truncate(cursor[1] as usize);
                return;
            }
            1 => (),
            _ => unreachable!(),
        }
        let source = cursor[0] as usize;
        let keep = cursor[1] as usize;
        let (slot, frame) = pending[source];
        let result = resolve(frame);
        let bytes = result.as_ref().map(|v| &v[..]).unwrap_or_default();
        match crate::g2::g2_pending_step(total, &mut cursor, bytes, &mut payloads[slot]).unwrap() {
            1 => pending[keep] = (slot, frame),
            2 => write(slot, &payloads[slot]),
            _ => unreachable!(),
        }
    }
}
