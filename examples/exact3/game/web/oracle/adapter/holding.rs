//! Lend field values to the K holding writer. Ranges index a temporary
//! pool of text and binary arguments. No encoding is performed here.
use crate::k;
use exact_game_core::{InputEvent, InputKind, Pointer};

fn point(p: &Pointer) -> k::WebPoint {
    let mut r = k::WebPoint {
        x: p.position[0] as u32,
        y: p.position[1] as u32,
        width: p.view_size[0],
        height: p.view_size[1],
        view: p.view,
        phase: p.phase as u32,
        ..Default::default()
    };
    if let Some(ray) = p.ray {
        r.ray = 1;
        [r.ox, r.oy, r.oz] = ray.origin.map(|v| v as u32);
        [r.dx, r.dy, r.dz] = ray.direction.map(|v| v as u32);
    }
    r
}
fn lend(event: &InputEvent, pool: &mut Vec<u8>) -> k::WebEvent {
    use InputKind::*;
    let mut row = k::WebEvent {
        tick: event.at.0,
        player: event.player.0.into(),
        ..Default::default()
    };
    let (tag, name, bytes): (u32, &str, &[u8]) = match &event.kind {
        Pressed(s) => (0, s, &[]),
        Released(s) => (1, s, &[]),
        Axis(s, [x, y]) => {
            row.a = x.to_bits().into();
            row.b = y.to_bits().into();
            (2, s, &[])
        }
        Pointer(p) => {
            row.point = point(p);
            (3, "", &[])
        }
        Arguments(v) => (4, "", v),
        Message(m) => (5, &m.topic, &m.payload),
        Content { resource, digest } => {
            row.a = *resource;
            row.b = *digest;
            (6, "", &[])
        }
        #[cfg(exact_game_two_contacts)]
        Contact(slot, p) => {
            row.a = *slot as u64;
            row.point = point(p);
            (7, "", &[])
        }
    };
    row.tag = tag;
    row.name = pool.len() as u32;
    row.length = name.len() as u32;
    pool.extend_from_slice(name.as_bytes());
    row.data = pool.len() as u32;
    row.size = bytes.len() as u32;
    pool.extend_from_slice(bytes);
    row
}

pub fn snapshot(events: &[InputEvent]) -> Result<Vec<u8>, k::LaserError> {
    let mut pool = vec![];
    let rows: Vec<_> = events.iter().map(|e| lend(e, &mut pool)).collect();
    let mut dst = vec![0; 4 + pool.len() + 66 * events.len()];
    let used = k::gw_snapshot(&rows, &pool, &mut dst)?;
    assert_ne!(used, u32::MAX);
    dst.truncate(used as usize);
    Ok(dst)
}
