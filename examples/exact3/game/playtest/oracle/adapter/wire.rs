use exact_game_core::{InputEvent, InputKind};

pub(crate) fn event(e: &InputEvent, enqueue: Option<u64>) -> (u32, [u64;16], &[u8], &[u8]) {
    let mut v = [0;16];
    v[..3].copy_from_slice(&[enqueue.unwrap_or_default(), e.at.0, e.player.0.into()]);
    let empty: &[u8] = &[];
    let (tag, a, b) = match &e.kind {
        InputKind::Pressed(name) => (0, name.as_bytes(), empty),
        InputKind::Released(name) => (1, name.as_bytes(), empty),
        InputKind::Axis(name, xy) => {
            v[3..5].copy_from_slice(&xy.map(|x| u64::from(x.to_bits())));
            (2, name.as_bytes(), empty)
        }
        InputKind::Pointer(p) => {
            v[3..5].copy_from_slice(&p.position.map(|x| x as u64));
            v[5..7].copy_from_slice(&p.view_size.map(u64::from));
            v[7] = p.view.into();
            v[8] = p.phase as u64;
            v[9] = p.ray.is_some() as u64;
            if let Some(ray) = p.ray {
                v[10..13].copy_from_slice(&ray.origin.map(|x| x as u64));
                v[13..].copy_from_slice(&ray.direction.map(|x| x as u64));
            }
            (3, empty, empty)
        }
        InputKind::Arguments(bytes) => (4, bytes.as_slice(), empty),
        InputKind::Message(m) => (5, m.topic.as_bytes(), m.payload.as_slice()),
        InputKind::Content{resource,digest} => {
            v[3] = *resource;
            v[4] = *digest;
            (6, empty, empty)
        }
    };
    (tag, v, a, b)
}

#[cfg(not(stock))]
pub(crate) fn append(bytes: &mut Vec<u8>, recorded: bool, row: (u32,[u64;16],&[u8],&[u8])) {
    let (tag, v, first, second) = row;
    let mut dst = [0;70];
    let span = pt::pt_wire(tag,recorded,&v,first.len() as u64,second.len() as u64,&mut dst).unwrap();
    assert_ne!(span, 0, "a length fits in 32 bits");
    let (cut,end) = ((span >> 8) as usize,(span & 255) as usize);
    bytes.extend_from_slice(&dst[..cut]);
    bytes.extend_from_slice(first);
    bytes.extend_from_slice(&dst[cut..end]);
    bytes.extend_from_slice(second);
}
