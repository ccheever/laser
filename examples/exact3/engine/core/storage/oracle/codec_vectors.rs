use super::{save, word, CoreFault};
use exact_core::codec::*;

fn value(buf: &mut Vec<u8>, v: FieldValue<'_>) {
    let (kind, bytes) = match v {
        FieldValue::Null => (6, vec![]),
        FieldValue::Bool(b) => (1, vec![b as u8]),
        FieldValue::U32(x) => (2, x.to_le_bytes().to_vec()),
        FieldValue::I64(x) => (3, x.to_le_bytes().to_vec()),
        FieldValue::Bytes(x) => (4, x.to_vec()),
        FieldValue::Utf8(x) => (5, x.as_bytes().to_vec()),
    };
    buf.push(kind);
    buf.extend((bytes.len() as u32).to_le_bytes());
    buf.extend(bytes);
}
fn header(buf: &mut Vec<u8>, desc: &TypeDesc, data: &[u8], expected: &[u8], flags: u32) {
    for n in [
        desc.fields.len() as u32,
        data.len() as u32,
        expected.len() as u32,
        flags,
    ] {
        buf.extend(n.to_le_bytes());
    }
    buf.extend(desc.tag.to_le_bytes());
    buf.extend(desc.version.to_le_bytes());
    for f in desc.fields {
        buf.extend(f.id.to_le_bytes());
        buf.extend([f.wire_kind as u8, 0]);
        buf.extend(u32::from(f.offset).to_le_bytes());
        buf.extend(f.max_len.to_le_bytes());
    }
    buf.extend(data);
    buf.extend(expected);
}
fn check(buf: &mut Vec<u8>, desc: &TypeDesc, values: &[FieldValue<'_>]) {
    let mut codec = BinaryCodec::default();
    let mut mut_input = vec![];
    for &v in values {
        value(&mut mut_input, v);
    }
    match codec.encode(desc, values) {
        Ok(data) => {
            header(buf, desc, &mut_input, &data, 1);
            let mut decode = |candidate: &[u8]| {
                let before = codec.fields_decoded();
                let mut expected = vec![];
                let accepted = match codec.decode(desc, candidate) {
                    Ok(fields) => {
                        assert_eq!(codec.fields_decoded() - before, fields.len() as u64);
                        assert_eq!(
                            BinaryCodec::validate(desc, candidate)
                                .unwrap()
                                .fields()
                                .collect::<Vec<_>>(),
                            fields
                        );
                        for v in fields {
                            value(&mut expected, v);
                        }
                        true
                    }
                    Err(CoreFault::MalformedRecord) => {
                        assert_eq!(before, codec.fields_decoded());
                        false
                    }
                    Err(e) => panic!("{e:?}"),
                };
                header(buf, desc, candidate, &expected, 2 + accepted as u32);
            };
            decode(&data);
            if desc.tag == 4 {
                let mut bad = data.clone();
                *bad.last_mut().unwrap() = 2;
                decode(&bad);
            }
            let mut trailing = data.clone();
            trailing.push(0);
            trailing[8] += 1;
            decode(&trailing);
            for len in 0..data.len() {
                decode(&data[..len]);
            }
            for i in 0..data.len() {
                let mut corrupted = data.clone();
                corrupted[i] ^= 1;
                decode(&corrupted);
                corrupted[i] = 0xff;
                decode(&corrupted);
            }
            if desc.tag == 7 {
                for (i, c) in [(2, 2), (14, 0xff), (16, 1), (28, 224), (44, 0xff)] {
                    let mut bad = data.clone();
                    bad[i] = c;
                    decode(&bad);
                }
            }
        }
        Err(CoreFault::MalformedRecord) => header(buf, desc, &mut_input, &[], 0),
        Err(e) => panic!("{e:?}"),
    }
}
fn f(id: u16, wire_kind: WireKind, offset: u16, max_len: u32) -> FieldDesc {
    FieldDesc {
        id,
        wire_kind,
        offset,
        max_len,
    }
}
fn desc(tag: u16, version: u16, fields: Vec<FieldDesc>) -> TypeDesc {
    TypeDesc {
        tag,
        version,
        fields: fields.leak(),
    }
}
fn table(n: u64, name: &str) {
    let mut b = vec![];
    word(&mut b, n);
    for seed in [0x710e_13fa, 0xc40b_39eb] {
        let d = TableDesc {
            tag: 38,
            key_size: 8,
            row_size: 128,
            row_align: 128,
        };
        let mut t = ByteTable::new(d, seed).unwrap();
        let mut index = KeyedIndex::new(seed);
        word(&mut b, seed);
        for i in 0..n {
            let key = (i << 40).to_le_bytes();
            t.insert(&key, &[i as u8; 128]).unwrap();
            index.insert(&key, i as usize).unwrap();
            word(&mut b, index.operations());
        }
        for i in (0..n).step_by(3) {
            let key = (i << 40).to_le_bytes();
            word(&mut b, index.erase(&key).unwrap() as u64);
            word(&mut b, index.operations());
            t.erase(&key).unwrap();
            t.encode_delta(&key, &mut b).unwrap();
        }
        for i in 0..n {
            let key = (i << 40).to_le_bytes();
            let found = index.lookup(&key);
            word(&mut b, found.map_or(u64::MAX, |x| x as u64));
            word(&mut b, index.operations());
            if let Some(row) = t.lookup(&key) {
                b.extend(row);
            } else {
                t.insert(&key, &[9; 128]).unwrap();
            }
            assert_eq!(t.lookup(&key).unwrap().as_ptr().align_offset(128), 0);
            t.update(&key, &[42; 128]).unwrap();
            let mut copy = [0; 128];
            t.copy(&key, &mut copy).unwrap();
            b.extend(copy);
            t.encode_delta(&key, &mut b).unwrap();
        }
        assert_eq!(
            t.insert(&[0; 8], &[0; 128]),
            Err(CoreFault::MalformedRecord)
        );
        assert_eq!(t.update(&[0; 8], &[]), Err(CoreFault::MalformedRecord));
        assert!(ByteTable::new(TableDesc { row_align: 3, ..d }, seed).is_err());
    }
    save(name, &b);
}
fn key_cases() {
    let mut b = Vec::new();
    let mut index = KeyedIndex::new(89);
    let mut snap = index.clone();
    let cases: &[&[u8]] = &[b"abca", b"abcb", b"", b"0123456789abcdefZ", &[0; 31]];
    for (op, slot) in [
        (0, 0),
        (0, 1),
        (0, 2),
        (0, 3),
        (0, 4),
        (0, 2),
        (1, 2),
        (1, 4),
        (3, 0),
        (2, 1),
        (2, 0),
        (2, 1),
        (2, 4),
        (4, 1),
        (4, 0),
        (0, 0),
        (1, 1),
        (2, 2),
        (4, 2),
        (2, 3),
        (2, 0),
        (4, 4),
        (4, 3),
        (0, 4),
        (1, 4),
    ] {
        let key = cases[slot];
        let value = b.len();
        let got = match op {
            0 => match index.insert(key, value) {
                Ok(()) => Some(0),
                Err(CoreFault::MalformedRecord) => Some(14),
                Err(e) => panic!("{e:?}"),
            },
            1 => index.lookup(key),
            2 => index.erase(key),
            3 => {
                snap = index.clone();
                None
            }
            _ => snap.lookup(key),
        };
        b.push(op);
        b.push(key.len() as u8);
        b.extend(key);
        word(&mut b, value as u64);
        word(&mut b, got.map_or(u64::MAX, |v| v as u64));
        word(
            &mut b,
            if op == 4 {
                snap.operations()
            } else {
                index.operations()
            },
        );
    }
    save("index", &b);
}
pub fn generate() {
    key_cases();
    use FieldValue as V;
    use WireKind::*;
    let mut b = vec![];
    let d = desc(7, 1, vec![f(2, U32, 0, 4), f(5, Utf8, 4, 40)]);
    check(&mut b, &d, &[V::U32(19), V::Utf8("café")]);
    let unaligned = desc(7, 1, vec![f(2, U32, 1, 4), f(5, Utf8, 5, 40)]);
    let mut codec = BinaryCodec::default();
    let mut bad = codec.encode(&d, &[V::U32(1), V::Utf8("a")]).unwrap();
    bad[16] = 1;
    bad[28] = 5;
    bad[8] += 1;
    bad.insert(40, 0);
    assert_eq!(
        codec.decode(&unaligned, &bad),
        Err(CoreFault::MalformedRecord)
    );
    header(&mut b, &unaligned, &bad, &[], 2);
    check(&mut b, &desc(8, 1, vec![f(1, I64, 4, 8)]), &[V::I64(-1)]);
    check(
        &mut b,
        &desc(8, 1, vec![f(1, U32, 0, 4), f(2, Bytes, 3, 8)]),
        &[V::U32(8), V::Bytes(&[0, 1])],
    );
    check(&mut b, &d, &[V::U32(0), V::Utf8(&"x".repeat(41))]);
    check(&mut b, &d, &[V::U32(1)]);
    check(&mut b, &d, &[V::Bool(true), V::Utf8("ok")]);
    check(
        &mut b,
        &desc(4, 3, vec![f(1, Bool, 0, 1)]),
        &[V::Bool(true)],
    );
    check(&mut b, &desc(4, 3, vec![f(1, U32, 1, 4)]), &[V::U32(2)]);
    check(
        &mut b,
        &desc(
            88,
            5,
            vec![f(1, Bool, 0, 1), f(2, I64, 8, 8), f(3, Bytes, 16, 6)],
        ),
        &[V::Bool(false), V::I64(i64::MIN), V::Bytes(&[0xff, 0, 18])],
    );
    check(&mut b, &desc(0, 0, vec![]), &[]);
    check(
        &mut b,
        &desc(65535, 65535, vec![f(0, Null, 0, 0), f(7, Bytes, 0, 0)]),
        &[V::Null, V::Bytes(&[])],
    );
    for (id, offset) in [(2, 1), (1, 4), (0, 4)] {
        check(
            &mut b,
            &desc(0, 0, vec![f(1, U32, 0, 4), f(id, U32, offset, 4)]),
            &[V::U32(1), V::U32(2)],
        );
    }
    let mut x = 0x5caefee1u32;
    for _ in 0..32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes = BinaryCodec::default()
            .encode(&d, &[V::U32(x), V::Utf8("a")])
            .unwrap();
        let i = x as usize % bytes.len();
        bytes[i] ^= (x >> 16) as u8;
        let mut decoded = vec![];
        let valid = BinaryCodec::default()
            .decode(&d, &bytes)
            .map(|v| {
                for field in v {
                    value(&mut decoded, field)
                }
            })
            .is_ok();
        header(&mut b, &d, &bytes, &decoded, 2 + valid as u32);
    }
    save("wire", &b);
    table(48, "table");
    table(2048, "full_table");
}
