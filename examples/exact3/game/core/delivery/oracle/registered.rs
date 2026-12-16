// Link the original Cargo library. Exercise the K ABI independently of
// the generated delivery derive and of the integrated reader hooks.
#![allow(dead_code, unused_imports)]
use data::{DecodeError, Reader};
use exact_game_core::{data, Cue, CueKey, Data, Entity, Message, Tick};
mod registered {
    include!(env!("GC_REGISTERED"));
}
use registered::*;

include!("adapter/declaration.rs");
include!("custom.rs");

fn status(code: u32, at: u32, why: u32) -> Result<(), DecodeError> {
    let at = at as usize;
    match code {
        0 => Ok(()),
        1 => Err(DecodeError::End { at }),
        2 => Err(DecodeError::Invalid {
            at,
            what: match why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                _ => panic!("{code} at {at} why {why}"),
            },
        }),
        _ => panic!("{code} at {at} why {why}"),
    }
}

fn key(r: &GcDecoded) -> CueKey {
    CueKey {
        tick: Tick(r.bits),
        kind: r.kind,
        source: (r.present != 0).then_some(Entity {
            index: r.index,
            generation: r.generation,
        }),
        n: r.n,
    }
}

fn check<T: Data + std::fmt::Debug + PartialEq>(
    tag: u32,
    input: &[u8],
    start: usize,
    r: &GcDecoded,
    project: impl FnOnce() -> T,
) {
    let mut reader = Reader::new(input);
    reader.take(start).unwrap();
    let mut skip = Reader::new(input);
    skip.take(start).unwrap();
    let skipped = T::skip(&mut skip);
    let row = gc_registered_skip(tag, input, start as u32).unwrap();
    assert_eq!(row.pos as usize, skip.position(), "skip {tag} {input:?}");
    assert_eq!(
        status(row.code, row.at, row.why),
        skipped,
        "skip {tag} {input:?}"
    );
    assert_eq!(
        skipped,
        status(r.code, r.at, r.why),
        "decode vs skip {tag} {input:?}"
    );
    let want = T::decode(&mut reader);
    assert_eq!(r.pos as usize, reader.position(), "position {input:?}");
    assert_eq!(
        status(r.code, r.at, r.why).map(|_| project()),
        want,
        "{input:?}"
    );
}

fn leaf(tag: u32, bytes: &[u8]) -> bool {
    let r = gc_registered_read(tag, bytes, 0, true).unwrap();
    macro_rules! compare {
        ($ty:ty, $to:expr) => {
            assert_eq!(
                status(r.code, r.at, r.why).map(|_| r.bits),
                data::decode::<$ty>(bytes).map($to),
                "{tag} {bytes:?}"
            )
        };
    }
    match tag {
        0 => compare!(bool, |v| v as u64),
        1 => compare!(u8, u64::from),
        2 => compare!(u16, u64::from),
        3 => compare!(u32, u64::from),
        4 => compare!(u64, |v| v),
        5 => compare!(i8, |v| v as u8 as u64),
        6 => compare!(i16, |v| v as u16 as u64),
        7 => compare!(i32, |v| v as u32 as u64),
        8 => compare!(i64, |v| v as u64),
        9 => compare!(f32, |v| v.to_bits() as u64),
        10 => compare!(f64, f64::to_bits),
        11 => assert_eq!(
            status(r.code, r.at, r.why)
                .map(|_| bytes[r.topic as usize..(r.topic + r.text) as usize].to_vec()),
            data::decode::<String>(bytes).map(String::into_bytes)
        ),
        _ => unreachable!(),
    }
    r.code == 0
}

fn main() {
    custom();
    for (tag, shape) in (12..).zip([Message::shape(), CueKey::shape(), Cue::shape()]) {
        assert_eq!(delivery_shape(tag), shape);
        let mut writer = data::Writer::new();
        shape.encode(&mut writer);
        println!("shape {:?}", writer.as_bytes());
    }
    for bits in [
        0u32,
        1,
        1 << 31,
        0x7f800000,
        0xff800000,
        0x7fc01234,
        0xff800001,
    ] {
        assert!(leaf(9, &bits.to_le_bytes()));
    }
    for bits in [
        0u64,
        1,
        1 << 63,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000001234,
        0xfff0000000000001,
    ] {
        assert!(leaf(10, &bits.to_le_bytes()));
    }
    let mut state = 0x76ec_ba28_792b_243du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut totals = [[0u32; 2]; 15];
    for i in 0..1_000_000 {
        let x = next();
        let tag = 12 + (x % 3) as u32;
        let tick = Tick(next());
        let kind = next();
        let e = Entity {
            index: next() as u32,
            generation: next() as u32,
        };
        let present = x & 8 != 0;
        let k = CueKey {
            tick,
            kind,
            source: present.then_some(e),
            n: next() as u32,
        };
        let payload = next().to_le_bytes()[..(x >> 17) as usize % 9].to_vec();
        let topic = ["", "a", "\0é", "🚲"][(x >> 7) as usize % 4];
        let want = match tag {
            12 => data::encode(&Message {
                tick,
                topic: topic.into(),
                payload: payload.clone(),
            }),
            13 => data::encode(&k),
            _ => data::encode(&Cue {
                key: k,
                payload: payload.clone(),
            }),
        };
        let mut dst = [0xaa; 64];
        let write = |b: &mut [u8]| {
            gc_registered_write(
                tag,
                tick.0,
                kind,
                present,
                e.index,
                e.generation,
                k.n,
                topic.as_bytes(),
                &payload,
                b,
            )
            .unwrap() as usize
        };
        assert_eq!(write(&mut dst[..want.len() - 1]), want.len());
        assert_eq!(dst, [0xaa; 64]);
        assert_eq!(write(&mut dst[..want.len()]), want.len());
        assert_eq!(&dst[..want.len()], &want, "encode {i} tag {tag}");
        let start = (x >> 5) as usize % 4;
        let mut input = vec![31; start];
        input.extend_from_slice(&want);
        match (x >> 9) % 4 {
            0 => input.truncate(start + next() as usize % want.len()),
            1 => input[start + next() as usize % want.len()] ^= 0xff,
            2 => input.push(7),
            _ => {}
        }
        let r = gc_registered_read(tag, &input, start as u32, false).unwrap();
        let body = || input[r.payload as usize..(r.payload + r.length) as usize].to_vec();
        match tag {
            12 => check(tag, &input, start, &r, || Message {
                tick: Tick(r.bits),
                payload: body(),
                topic: String::from_utf8(
                    input[r.topic as usize..(r.topic + r.text) as usize].to_vec(),
                )
                .unwrap(),
            }),
            13 => check(tag, &input, start, &r, || key(&r)),
            _ => check(tag, &input, start, &r, || Cue {
                key: key(&r),
                payload: body(),
            }),
        }
        totals[tag as usize][(r.code == 0) as usize] += 1;
        let t = (i % 12) as u32;
        let mut b = next().to_le_bytes().to_vec();
        if x & 16 == 0 {
            b.truncate([1, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8, 8][t as usize]);
            if t == 0 {
                b[0] &= 1;
            }
            if t == 11 {
                b = data::encode(&topic.to_owned());
            }
        } else {
            b.truncate((x >> 12) as usize % 9);
        }
        totals[t as usize][leaf(t, &b) as usize] += 1;
    }
    println!("totals {totals:?}");
}
