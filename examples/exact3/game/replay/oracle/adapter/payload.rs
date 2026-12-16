// Typed projection only. K selected the variant, read the scalars,
// validated both variable-length spans and advanced the frame cursor.
fn project_event(bytes: &[u8], e: &grbindings::ffi::GrEventRow) -> InputEvent {
    use exact_game_core::{Inbound, InputKind, Pointer, PointerPhase, Ray};
    let name = || {
        let p = e.text_at as usize;
        String::from_utf8(bytes[p..p + e.text_len as usize].to_vec())
            .expect("K accepted invalid event text")
    };
    let data = || {
        let p = e.data_at as usize;
        bytes[p..p + e.data_len as usize].to_vec()
    };
    let pointer = || Pointer {
        position: [e.x as i32, e.y as i32],
        view_size: [e.width, e.height],
        view: e.view,
        phase: match e.phase {
            0 => PointerPhase::Down,
            1 => PointerPhase::Move,
            2 => PointerPhase::Up,
            3 => PointerPhase::Cancel,
            _ => unreachable!(),
        },
        ray: (e.ray != 0).then_some(Ray {
            origin: [e.ox as i32, e.oy as i32, e.oz as i32],
            direction: [e.dx as i32, e.dy as i32, e.dz as i32],
        }),
    };
    let kind = match e.kind {
        0 => InputKind::Pressed(name()),
        1 => InputKind::Released(name()),
        2 => InputKind::Axis(
            name(),
            [f32::from_bits(e.a as u32), f32::from_bits(e.b as u32)],
        ),
        3 => InputKind::Pointer(pointer()),
        4 => InputKind::Arguments(data()),
        5 => InputKind::Message(Inbound {
            topic: name(),
            payload: data(),
        }),
        6 => InputKind::Content {
            resource: e.a,
            digest: e.b,
        },
        #[cfg(exact_game_two_contacts)]
        7 => {
            use exact_game_core::ContactSlot;
            let slot = match e.slot {
                0 => ContactSlot::First,
                1 => ContactSlot::Second,
                _ => unreachable!(),
            };
            InputKind::Contact(slot, pointer())
        }
        _ => unreachable!(),
    };
    InputEvent {
        at: Tick(e.tick),
        player: Player(e.player as u8),
        kind,
    }
}

fn frame_body(
    bytes: &[u8],
    f: grbindings::ffi::GrFrame,
    list: bool,
) -> Result<FrameData, data::DecodeError> {
    use data::DecodeError;
    use grbindings::ffi::{gr_payload, GrEventRow};
    if f.code == 901 {
        return Err(DecodeError::End { at: f.at as usize });
    }
    let mut rows = [GrEventRow::default(); 32];
    // FrameData via Data checks a list count in K. The capsule reader
    // already checked LEAST_EVENT, except for the deliberate debug seed
    // that allocates against an untrusted count before reading any event.
    let mut events = if list {
        Vec::new()
    } else {
        Vec::with_capacity(f.events as usize)
    };
    let mut pos = 12;
    let mut count = f.events;
    loop {
        let batch = gr_payload(
            bytes,
            pos,
            count,
            cfg!(exact_game_two_contacts),
            list,
            &mut rows,
        )
        .unwrap();
        let at = batch.at as usize;
        match batch.code {
            0 => {}
            1 => return Err(DecodeError::End { at }),
            5..=7 => {
                return Err(DecodeError::UnknownVariant {
                    ty: batch.ty,
                    tag: batch.tag,
                })
            }
            code => {
                let what = match code {
                    2 => "a length within the bytes",
                    3 => "UTF-8",
                    4 => "a bool",
                    8 => "the end of the value",
                    9 => "a count within the bytes",
                    _ => unreachable!(),
                };
                return Err(DecodeError::Invalid { at, what });
            }
        }
        events.extend(
            rows[..batch.written as usize]
                .iter()
                .map(|e| project_event(bytes, e)),
        );
        if batch.left == 0 {
            return Ok(FrameData(f.ordinal, events));
        }
        assert!(batch.left < count);
        pos = batch.at;
        count = batch.left;
    }
}

// History and text consume a checked Data list. Capsule::decode also
// enforces its stricter minimum-size rule before materializing any row.
pub(crate) fn decoded_frame(bytes: &[u8]) -> Result<FrameData, data::DecodeError> {
    let f = grbindings::ffi::gr_frame_open(bytes, true).unwrap();
    frame_body(bytes, f, true)
}
