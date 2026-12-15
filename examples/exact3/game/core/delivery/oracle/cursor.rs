// Differential on one primitive request at an arbitrary offset. Check
// cursor position after failure too, since a custom decoder can recover.
use super::{adapter, data, gc, Data, DecodeError, Random, Seq, Str};

fn stock(r: &mut data::Reader, op: u32, n: u64) -> Result<u64, DecodeError> {
    Ok(match op {
        0 => r.bool()? as u64,
        1 => r.u8()? as u64,
        2 => r.u16()? as u64,
        3 => r.u32()? as u64,
        4 => r.u64()?,
        5 => r.i8()? as u8 as u64,
        6 => r.i16()? as u16 as u64,
        7 => r.i32()? as u32 as u64,
        8 => r.i64()? as u64,
        9 => r.f32()?.to_bits() as u64,
        10 => r.f64()?.to_bits(),
        11 => r.take(n as usize)?.len() as u64,
        12 => r.len()? as u64,
        13 => r.count()? as u64,
        14 => r.bytes()?.len() as u64,
        15 => r.str()?.len() as u64,
        16 => r.section()?.rest().len() as u64,
        17 => { r.finish()?; 0 },
        18 => Seq::<(), 3>::decode(r)?.len() as u64,
        19 => Str::<3>::decode(r)?.as_str().len() as u64,
        _ => unreachable!(),
    })
}

pub fn compare(g: &mut Random, i: usize) -> bool {
    let op = g.n(20) as u32;
    let pos = g.n(16);
    let len = g.n(17);
    let mut bytes = g.bytes(pos + len);
    if op == 0 && len > 0 && i % 2 == 0 {
        bytes[pos] &= 1;
    }
    if op >= 12 && len >= 4 && i % 3 != 0 {
        let count = g.n(len - 3) as u32;
        bytes[pos..pos+4].copy_from_slice(&count.to_le_bytes());
        if i % 2 == 0 {
            bytes[pos+4..].fill(b'b');
        }
    }
    let arg = match op {
        18 | 19 => 3,
        11 if i % 4 == 0 => u64::MAX,
        _ => g.n(17) as u64,
    };
    let mut reader = data::Reader::new(&bytes);
    reader.take(pos).unwrap();
    let expected = stock(&mut reader, op, arg);
    for read in [gc::gc_message_read, gc::gc_cue_read] {
        let field = read(&bytes, pos as u32, op, arg).unwrap();
        let got = adapter::checked(field).map(|r| r.ty);
        assert_eq!((&got, field.pos as usize), (&expected, reader.position()),
                   "cursor {i} op={op} arg={arg} pos={pos} bytes={bytes:?}");
    }
    expected.is_ok()
}
