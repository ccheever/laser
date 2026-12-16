pub(crate) fn scalar_bytes(tag: u16, value: u64, content: u64) -> Vec<u8> {
    let mut dst = [0; 16];
    let n = grbindings::ffi::gr_scalar_write(&mut dst, u32::from(tag), value, content).unwrap();
    dst[..n as usize].to_vec()
}

fn scalar_read(tag: u16, src: &[u8]) -> Result<grbindings::ffi::GrScalar, Error> {
    let r = grbindings::ffi::gr_scalar_read(src, u32::from(tag)).unwrap();
    let at = r.at as usize;
    match r.code {
        0 => Ok(r),
        1 => Err(malformed(data::DecodeError::End { at })),
        2 => Err(malformed(data::DecodeError::Invalid {
            at,
            what: "the end of the value",
        })),
        _ => unreachable!(),
    }
}

fn pointer(e: &mut grbindings::ffi::GrEventRow, p: &exact_game_core::Pointer) {
    use exact_game_core::PointerPhase;
    [e.x, e.y] = p.position.map(|v| v as u32);
    [e.width, e.height] = p.view_size;
    e.view = p.view;
    e.phase = match p.phase {
        PointerPhase::Down => 0,
        PointerPhase::Move => 1,
        PointerPhase::Up => 2,
        PointerPhase::Cancel => 3,
    };
    if let Some(ray) = &p.ray {
        e.ray = 1;
        [e.ox, e.oy, e.oz] = ray.origin.map(|v| v as u32);
        [e.dx, e.dy, e.dz] = ray.direction.map(|v| v as u32);
    }
}

// The projection forwards the two variable payload loans and the
// fixed-width fields of the Rust enum to the K writer.
pub(crate) fn event_bytes(input: &InputEvent) -> Vec<u8> {
    use exact_game_core::InputKind;
    use grbindings::ffi::{gr_pack_event, GrEventRow};
    let mut e = GrEventRow {
        tick: input.at.0,
        player: input.player.0.into(),
        ..Default::default()
    };
    let mut name: &[u8] = &[];
    let mut data: &[u8] = &[];
    e.kind = match &input.kind {
        InputKind::Pressed(s) => {
            name = s.as_bytes();
            0
        }
        InputKind::Released(s) => {
            name = s.as_bytes();
            1
        }
        InputKind::Axis(s, v) => {
            name = s.as_bytes();
            [e.a, e.b] = v.map(|f| u64::from(f.to_bits()));
            2
        }
        InputKind::Pointer(p) => {
            pointer(&mut e, p);
            3
        }
        InputKind::Arguments(b) => {
            data = b;
            4
        }
        InputKind::Message(m) => {
            name = m.topic.as_bytes();
            data = &m.payload;
            5
        }
        InputKind::Content { resource, digest } => {
            e.a = *resource;
            e.b = *digest;
            6
        }
        #[cfg(exact_game_two_contacts)]
        InputKind::Contact(slot, p) => {
            use exact_game_core::ContactSlot;
            e.slot = match slot {
                ContactSlot::First => 0,
                ContactSlot::Second => 1,
            };
            pointer(&mut e, p);
            7
        }
    };
    let mut bytes = vec![0; 66 + name.len() + data.len()];
    let n = gr_pack_event(&mut bytes, &e, name, data).unwrap();
    assert_ne!(n, u32::MAX);
    bytes.truncate(n as usize);
    bytes
}
pub(crate) fn frame_bytes(ordinal: u64, events: &[InputEvent]) -> Vec<u8> {
    let mut body = Vec::new();
    for e in events {
        body.extend_from_slice(&event_bytes(e));
    }
    let mut bytes = vec![0; 12 + body.len()];
    let n = grbindings::ffi::gr_frame_bytes(
        &mut bytes,
        ordinal,
        grbindings::width(events.len()),
        &body,
    )
    .unwrap();
    assert_eq!(n as usize, bytes.len());
    bytes
}
pub(crate) fn block(tag: Option<u16>, data: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 6 + data.len()];
    let n = grbindings::ffi::gr_block(
        &mut out,
        tag.is_some(),
        tag.unwrap_or_default().into(),
        data,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    out.truncate(n as usize);
    out
}
