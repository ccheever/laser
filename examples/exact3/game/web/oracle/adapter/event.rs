//! Project the K event into the core dependency's public input vocabulary.
use crate::k;
use exact_game_core::{
    data::{self, DecodeError, Named},
    Inbound, InputEvent, InputKind, Player, Pointer, PointerPhase, Ray, Tick,
};

pub fn error(code: u32, at: usize, tag: u32) -> DecodeError {
    let unknown = |name: &str| DecodeError::UnknownVariant {
        ty: data::fnv1a(name.as_bytes()),
        tag,
    };
    let what = match code {
        1 => return DecodeError::End { at },
        2 => "a length within the bytes",
        3 => "UTF-8",
        4 => "a bool",
        5 => return unknown(<exact_game_core::ContactSlot as Named>::NAME),
        6 => return unknown(<PointerPhase as Named>::NAME),
        7 => return unknown(<InputKind as Named>::NAME),
        8 => "the end of the value",
        9 => "a count within the bytes",
        _ => unreachable!(),
    };
    DecodeError::Invalid { at, what }
}

pub fn decode(bytes: &[u8]) -> Result<k::WebEvent, DecodeError> {
    let e = k::gw_event(bytes, cfg!(exact_game_two_contacts)).unwrap();
    if e.error != 0 {
        return Err(error(e.error, e.at as usize, e.a as u32));
    }
    Ok(e)
}

pub fn project(e: k::WebEvent, bytes: &[u8]) -> InputEvent {
    let name =
        || String::from_utf8(bytes[e.name as usize..][..e.length as usize].to_vec()).unwrap();
    let data = || bytes[e.data as usize..][..e.size as usize].to_vec();
    let pointer = || {
        let r = e.point;
        Pointer {
            position: [r.x as i32, r.y as i32],
            view_size: [r.width, r.height],
            view: r.view,
            phase: [
                PointerPhase::Down,
                PointerPhase::Move,
                PointerPhase::Up,
                PointerPhase::Cancel,
            ][r.phase as usize],
            ray: (r.ray != 0).then_some(Ray {
                origin: [r.ox as i32, r.oy as i32, r.oz as i32],
                direction: [r.dx as i32, r.dy as i32, r.dz as i32],
            }),
        }
    };
    let kind = match e.tag {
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
        7 => InputKind::Contact(
            [
                exact_game_core::ContactSlot::First,
                exact_game_core::ContactSlot::Second,
            ][e.a as usize],
            pointer(),
        ),
        _ => unreachable!(),
    };
    InputEvent {
        at: Tick(e.tick),
        player: Player(e.player as u8),
        kind,
    }
}
