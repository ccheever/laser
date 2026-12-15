use crate::{k, rows, Batch, Fault};
use exact_game_core::data::DecodeError;
#[cfg(test)]
use exact_game_core::{
    data::{Reader, Writer},
    Curve, Phase, Tick, Track,
};

fn decode_error(r: k::GDReader) -> DecodeError {
    let at = r.at as usize;
    match r.code {
        1 => DecodeError::End { at },
        5 => DecodeError::UnknownVariant {
            ty: r.ty,
            tag: r.tag,
        },
        2 => DecodeError::Invalid {
            at,
            what: static_reason(r.why),
        },
        _ => panic!("wire buffer rejected {r:?}"),
    }
}
pub fn encode(b: &Batch) -> Vec<u8> {
    let mut h = [b.history, b.rate as _, b.hz as _, b.first, 0];
    let mut dst = vec![
        0;
        u32::try_from(k::ga_wire_room(b.commands.len().try_into().unwrap(), true).unwrap())
            .expect("audio wire exceeds K slice") as usize
    ];
    let mut w: Vec<_> = b.commands.iter().flat_map(rows::row).collect();
    let r = k::ga_wire(&[], &mut dst, &mut w, &mut h, 1, 0, 0).unwrap();
    assert_eq!(r.code, 0);
    dst.truncate(r.pos as usize);
    dst
}
pub fn decode(bytes: &[u8]) -> Result<Batch, DecodeError> {
    let mut b = Batch::default();
    decode_into(bytes, &mut b)?;
    Ok(b)
}
pub fn decode_into(bytes: &[u8], b: &mut Batch) -> Result<(), DecodeError> {
    read(bytes, b, 0)
}
#[cfg(debug_assertions)]
pub fn decode_seeded(bytes: &[u8], seed: Fault) -> Result<Batch, DecodeError> {
    let mut b = Batch::default();
    read(bytes, &mut b, seed as u32 + 1)?;
    Ok(b)
}
fn read(bytes: &[u8], b: &mut Batch, seed: u32) -> Result<(), DecodeError> {
    let mut h = [
        b.history,
        b.rate as _,
        b.hz as _,
        b.first,
        b.commands.len().try_into().unwrap(),
    ];
    let mut w = vec![
        0;
        u32::try_from(k::ga_wire_room(bytes.len().try_into().unwrap(), false).unwrap())
            .expect("audio wire exceeds K slice") as usize
    ];
    let r = k::ga_wire(bytes, &mut [], &mut w, &mut h, 0, seed, 0).unwrap();
    b.commands.clear();
    (b.history, b.rate, b.hz, b.first) = (h[0], h[1] as _, h[2] as _, h[3]);
    b.commands.extend(
        w.chunks_exact(32)
            .take(h[4].try_into().unwrap())
            .map(rows::command),
    );
    if r.code != 0 {
        return Err(decode_error(r));
    }
    Ok(())
}
#[cfg(test)]
fn track(t: &Track<f32>, w: &mut Writer) {
    let mut dst = [0; 23];
    let r = k::ga_wire(&[], &mut dst, &mut rows::track_row(*t), &mut [], 1, 0, 1).unwrap();
    assert_eq!(r.code, 0);
    w.raw(&dst[..r.pos as usize]);
}
#[cfg(test)]
fn read_track(reader: &mut Reader, seed: Option<Fault>) -> Result<Track<f32>, DecodeError> {
    let mut buf = [0; 23];
    let mut n = 0;
    let mut copy = reader.clone();
    while n < 23 && !copy.is_empty() {
        buf[n] = copy.u8()?;
        n += 1
    }
    let mut w = [0; 6];
    let r = k::ga_wire(
        &buf[..n],
        &mut [],
        &mut w,
        &mut [],
        0,
        seed.map_or(0, |x| x as u32 + 1),
        1,
    )
    .unwrap();
    reader.take(r.pos as _)?;
    if r.code != 0 {
        return Err(decode_error(r));
    }
    Ok(rows::as_track(&w))
}

fn static_reason(code: u32) -> &'static str {
    let mut bytes = [0; 128];
    let n = k::ga_wire_reason(code, &mut bytes).unwrap();
    let text = STATIC_REASONS[code as usize];
    assert_eq!(text.as_bytes(), &bytes[..n as usize]);
    text
}
