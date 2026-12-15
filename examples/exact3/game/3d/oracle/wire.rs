// Compile unchanged against stock and the adapter. Capture every cursor,
// refusal, canonical rewrite and published field in the same row.
use exact_game_3d::{list, Override};
use exact_game_core::data::{self as d, Data, DecodeError, Reader, Wire};
fn add(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}
fn case(out: &mut Vec<u8>, src: &[u8]) {
    let mut r = Reader::new(src);
    let mut s = Reader::new(src);
    let res = Override::decode(&mut r);
    assert_eq!(Override::skip(&mut s), res.clone().map(drop));
    assert_eq!(r.position(), s.position());
    let code = match res {
        Ok(_) => 0,
        Err(DecodeError::End { at }) => {
            assert_eq!(at, src.len());
            1
        }
        Err(DecodeError::Invalid { at, what: "a bool" }) => {
            assert_eq!(at + 1, r.position());
            2
        }
        Err(other) => panic!("{other:?}"),
    };
    add(out, src.len() as u32);
    add(out, code);
    add(out, r.position() as u32);
    let mut buf = [0xa5; 64];
    buf[..src.len()].copy_from_slice(src);
    out.extend(buf);
    let v = res.unwrap_or_default();
    let mut mask = 0u32;
    let mut words = Vec::new();
    let mut opt = |tag: usize, values: Option<&[f32]>, count| {
        if values.is_some() {
            mask |= 1 << tag;
        }
        for i in 0..count {
            add(&mut words, values.map_or(0, |a| a[i].to_bits()));
        }
    };
    opt(0, v.base.as_ref().map(|xs| xs.as_slice()), 4);
    for (i, x) in [
        v.metallic,
        v.roughness,
        v.clearcoat,
        v.translucency,
        v.pattern_scale,
        v.pattern_strength,
    ]
    .into_iter()
    .enumerate()
    {
        opt(i + 1, x.as_ref().map(std::slice::from_ref), 1);
    }
    opt(7, v.emissive.as_ref().map(|xs| xs.as_slice()), 3);
    add(out, mask);
    out.extend(words);
    let mut canonical = d::encode(&v);
    canonical.resize(60, 0xa5);
    out.extend(canonical);
    assert_eq!(out.len() % 192, 0);
}

fn main() {
    let mut metadata = Vec::new();
    let mut name = |id: u64, n: u32, s: &str| {
        metadata.extend(id.to_le_bytes());
        add(&mut metadata, n);
        add(&mut metadata, s.len() as u32);
        let mut buf = [0u8; 32];
        buf[..s.len()].copy_from_slice(s.as_bytes());
        metadata.extend(buf);
    };
    name(list().id.0, list().looks.len() as u32, list().name);
    for entry in list().looks {
        name(entry.id, 0, entry.name);
    }
    let d::Shape::Record(record) = Override::shape() else {
        panic!()
    };
    for (i, field) in record.fields.iter().enumerate() {
        assert_eq!(field.tag, i as u32);
        assert!(field.default.is_none());
        let d::Shape::Option(ref ty) = field.shape else {
            panic!()
        };
        let n = match &**ty {
            d::Shape::Array(t, n) if **t == d::Shape::F32 => *n,
            d::Shape::F32 => 1,
            _ => panic!(),
        };
        name(field.tag as u64, n, field.name);
    }
    name(record.id, record.fields.len() as u32, record.name);
    assert!(record.retired.0.is_empty());
    let d::About::Record(label, fields) = Override::about() else {
        panic!()
    };
    assert_eq!(label, record.name);
    assert_eq!(fields.fields.len(), record.fields.len());
    assert!(matches!(fields.form, d::Form::Named));
    for field in fields.fields {
        assert!(field.default.is_none() && field.unit.is_empty());
        assert!(matches!((field.about)(), d::About::Items(_)));
    }
    std::fs::write("metadata.bin", metadata).unwrap();
    let mut cases = Vec::new();
    for mask in 0u32..256 {
        let mut raw = Vec::new();
        let mut flags = Vec::new();
        let mut parts = Vec::new();
        let mut seed = 0x733f9901u32 ^ mask;
        for (tag, n) in [4, 1, 1, 1, 1, 1, 1, 3].into_iter().enumerate() {
            let begin = raw.len();
            flags.push(begin);
            let present = mask >> tag & 1;
            raw.push(present as u8);
            if present != 0 {
                for i in 0..n {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let x = match (mask, tag, i) {
                        (255, 0, 0) => 0xffc01234,
                        (255, 7, 1) => 0x80000000,
                        _ => seed,
                    };
                    add(&mut raw, x);
                }
            }
            parts.push(raw[begin..].to_vec());
        }
        case(&mut cases, &raw);
        if mask == 255 {
            for n in 0..raw.len() {
                case(&mut cases, &raw[..n]);
            }
            for i in flags {
                let mut bad = raw.clone();
                bad[i] = 2;
                case(&mut cases, &bad);
            }
            raw.push(0x42);
            case(&mut cases, &raw);
        }
        let mut w = Wire::default();
        let ty = record.id;
        w.record(ty, &[7, 6, 5, 4, 3, 2, 1, 0]);
        let reversed: Vec<_> = parts.into_iter().rev().flatten().collect();
        let mut r = Reader::evolving(&reversed, &w);
        let v = Override::decode(&mut r).unwrap();
        assert_eq!(r.position(), reversed.len());
        assert_eq!(
            d::encode(&v),
            d::encode(&Override::decode(&mut Reader::new(&raw)).unwrap())
        );
        let mut s = Reader::evolving(&reversed, &w);
        Override::skip(&mut s).unwrap();
        assert!(s.is_empty());
    }
    for (tags, expected) in [
        (
            &[0, 1, 2, 3, 4, 5, 6][..],
            DecodeError::MissingField {
                ty: record.id,
                tag: 7,
            },
        ),
        (
            &[99][..],
            DecodeError::UnknownField {
                ty: record.id,
                tag: 99,
            },
        ),
    ] {
        let mut w = Wire::default();
        w.record(record.id, tags);
        assert_eq!(
            Override::decode(&mut Reader::evolving(&[0; 8], &w)).unwrap_err(),
            expected
        );
        assert_eq!(
            Override::skip(&mut Reader::evolving(&[0; 8], &w)).unwrap_err(),
            expected
        );
    }
    std::fs::write("wire.bin", cases).unwrap();
}
