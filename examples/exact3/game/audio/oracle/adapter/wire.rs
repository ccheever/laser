use crate::{k, rows, Batch, Fault};
use exact_game_core::data::DecodeError;
#[cfg(test)]
use exact_game_core::{
    data::{Reader, Writer},
    Curve, Phase, Tick, Track,
};

// K requests each input window or range of commands with 64-bit offsets.
// The sizes are cost choices: K reads a command only when it fits, so any
// window gives the same answer. Reading uses K's smallest window so every
// comparison with Rust crosses window ends. The batch grows as K reads.
const WINDOW: u32 = 100;
const STEP: u32 = 4;
const WRITE_STEP: u32 = 256;
const ST: usize = 24;

fn decode_error(st: &[u64; ST]) -> DecodeError {
    let at = st[10] as usize;
    match st[9] {
        1 => DecodeError::End { at },
        5 => DecodeError::UnknownVariant {
            ty: st[12],
            tag: st[13] as u32,
        },
        2 => DecodeError::Invalid {
            at,
            what: static_reason(st[11] as u32),
        },
        _ => panic!("wire stream rejected {st:?}"),
    }
}
fn head(b: &Batch) -> [u64; 4] {
    [b.history, b.rate as _, b.hz as _, b.first]
}
pub fn encode(b: &Batch) -> Vec<u8> {
    let mut st = [0; ST];
    let total = b.commands.len() as u64;
    assert!(k::ga_wire_begin(&mut st, &head(b), total, 1, 0, WINDOW, WRITE_STEP).unwrap());
    let (mut out, mut dst, mut w) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        match st[0] {
            0 | 1 => {}
            2 => return out,
            4 => panic!("a length fits in 32 bits: TryFromIntError(())"),
            _ => panic!("wire stream rejected {st:?}"),
        }
        let start = st[1] as usize;
        w.clear();
        w.extend(b.commands[start..][..st[2] as usize].iter().flat_map(rows::row));
        dst.resize(st[3] as usize, 0);
        let n = k::ga_wire_write(&mut dst, &mut st, &mut w).unwrap();
        assert_ne!(n, u32::MAX);
        out.extend_from_slice(&dst[..n as usize]);
    }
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
    let mut st = [0; ST];
    let total = bytes.len() as u64;
    assert!(k::ga_wire_begin(&mut st, &head(b), total, 0, seed, WINDOW, STEP).unwrap());
    let mut w = vec![0; st[3] as usize];
    b.commands.clear();
    while st[0] < 2 {
        let start = st[1] as usize;
        let made = k::ga_wire_read(&bytes[start..][..st[2] as usize], &mut st, &mut w).unwrap();
        assert_ne!(made, u32::MAX);
        b.commands.extend(w.chunks_exact(32).take(made as usize).map(rows::command));
    }
    b.commands.truncate(st[4] as usize);
    if st[0] != 2 {
        return Err(decode_error(&st));
    }
    (b.history, b.rate, b.hz, b.first) = (st[5], st[6] as _, st[7] as _, st[8]);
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
        let mut st = [0; ST];
        st[9..14].copy_from_slice(&[r.code as _, r.at as _, r.why as _, r.ty, r.tag as _]);
        return Err(decode_error(&st));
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
