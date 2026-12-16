#![allow(dead_code)]
use exact_game_core::{CHANCE_ID, Identity, LoadError, data};
use data::{Data, DecodeError, Reader, Shape, Writer};
use std::borrow::Cow;
mod lz;
struct Schema;
include!("parsed_impl.rs");

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |v, b| v.wrapping_mul(257).wrapping_add(u64::from(*b)))
}

fn observe(mode: u32) {
    let sealed = mode & 1 != 0;
    let encode = |w: &mut Writer, id: u64, storage: u8| {
        w.u64(id);
        w.u8(storage);
        if storage == CONTENT { w.u64(u64::MAX - mode as u64); }
        else { <u32 as Data>::shape().encode(w); }
    };
    let mut w = Writer::new();
    let version = 3 + mode % 3;
    w.u32(version);
    w.u64(17);
    w.u64(19);
    w.u32(60);
    w.u64(CHANCE_ID);
    <bool as Data>::shape().encode(&mut w);
    let col = if mode >= 2 { COMPACT } else { PACKED };
    let res = if mode % 3 == 1 { COMPACT } else { PACKED };
    w.len(2);
    encode(&mut w, 91, col);
    encode(&mut w, 4, PACKED);
    w.len(2);
    encode(&mut w, 4, res);
    encode(&mut w, 28, if sealed { CONTENT } else { PACKED });
    w.u64(11 + u64::from(mode));
    w.u64(u64::MAX);
    w.bytes(&[1]);
    if sealed { w.bytes(&[0]); }
    w.bytes(&[0, 1, 2]);
    for (storage, seed) in [(col, 7u8), (res, 29u8)] {
        let b: Vec<_> = (0..544).map(|i| seed + (i % 5) as u8).collect();
        if storage == COMPACT { w.bytes(&lz::compress(&b).unwrap()); }
        else { w.bytes(&b); }
        if seed == 7 { w.bytes(&[9,8,7]); }
        else if sealed { w.bytes(&[]); }
        else { w.bytes(&[1,2,3,4,0]); }
    }
    w.bytes(&[3,4]);
    w.bytes(&[5]);
    w.bytes(&[]);
    w.u64(123456);
    w.len(2);
    w.str("h\u{e9}");
    w.bytes(&[0,1,2,3,4]);
    w.str("");
    w.bytes(&[]);
    let bytes = [MAGIC.as_slice(), w.as_bytes()].concat();
    eprintln!("{}", bytes.len());
    for b in &bytes { eprintln!("{b}"); }
    let p = Parsed::read(&bytes).unwrap();
    let mut words = vec![p.version as u64, p.identity.logic, p.identity.content, p.hz as u64,
                         p.tick, p.seed, p.digest, p.columns.len() as u64, p.resources.len() as u64,
                         p.capabilities.len() as u64, hash(p.args), hash(p.content_args),
                         hash(p.allocator), hash(p.input), hash(p.messages), hash(p.cues)];
    for (rows, values) in [(&p.columns, &p.column_rows), (&p.resources, &p.resource_values)] {
        for (row, value) in rows.iter().zip(values) {
            let storage = if row.digest.is_some() { CONTENT } else if row.compact { COMPACT } else { PACKED };
            let mut shape = Writer::new();
            if let Some(s) = &row.shape { s.encode(&mut shape); }
            words.extend([row.id, u64::from(storage), row.digest.unwrap_or(0), hash(shape.as_bytes()),
                          value.len() as u64, hash(value), u64::from(matches!(value, Cow::Owned(_)))]);
        }
    }
    for (name, value) in p.capabilities {
        words.extend([name.len() as u64, hash(name.as_bytes()), value.len() as u64, hash(value)]);
    }
    assert_eq!(words.len(), 52);
    for word in words { println!("{word}"); }
}

fn main() {
    for mode in 0..6 { observe(mode); }
}
