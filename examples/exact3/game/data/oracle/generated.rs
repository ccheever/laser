// Seeded grammar and byte comparisons against the unmodified data crate.
use super::{k, r};
use r::{Data, DecodeError, Reader, Shape, Writer};
#[allow(dead_code)]
mod result {
    use super::{k as gd_ffi, DecodeError};
    include!("adapter/status.rs");
}

const COUNT: usize = 1_000_000;
struct Seed(u64);
impl Seed {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn schema(&mut self, w: &mut Writer, depth: u32) {
        let kind = if depth == 0 {
            self.word() % 12
        } else {
            self.word() % 17
        };
        w.u8(kind as u8);
        match kind {
            12..=14 => {
                if kind == 13 {
                    w.u32(self.word())
                }
                self.schema(w, depth - 1);
            }
            15 | 16 => {
                w.u64(self.0);
                let n = self.word() % 4;
                w.u32(n);
                for _ in 0..n {
                    w.u32(self.word() % 6);
                    if kind == 16 {
                        w.u32(1);
                        w.u32(self.word())
                    }
                    self.schema(w, depth - 1);
                }
            }
            _ => {}
        }
    }
}
fn compare(x: k::GDReader, err: Option<DecodeError>, pos: usize) {
    assert_eq!(x.pos as usize, pos);
    assert_eq!(result::status(x).err(), err);
    if let Some(error) = err {
        let what = match error {
            DecodeError::Invalid { what, .. } => what,
            _ => "",
        };
        let mut out = [0; 256];
        let n = k::gd_describe(
            &x,
            x.at.into(),
            x.ty.max(x.why.into()),
            what.as_bytes(),
            &mut out,
        )
        .unwrap();
        assert_eq!(&out[..n as usize], error.to_string().as_bytes());
    }
}
fn schema(src: &[u8]) {
    let mut nodes = [0; 2048];
    let mut reader = Reader::new(src);
    let expected = Shape::decode(&mut reader);
    let got = k::gd_shape_decode(src, &mut nodes).unwrap();
    compare(got, expected.as_ref().err().cloned(), reader.position());
    if let Ok(shape) = expected {
        assert_eq!(nodes[5], shape.least());
        assert_eq!(k::gd_measure(&mut nodes).unwrap(), shape.least());
        let mut bytes = [0; 4096];
        let n = k::gd_shape_encode(&nodes, 0, &mut bytes).unwrap();
        let mut w = Writer::new();
        shape.encode(&mut w);
        assert_eq!(&bytes[..n as usize], w.as_bytes());
    }
}
fn readers(src: &[u8], size: usize) {
    assert_eq!(k::gd_utf8(src).unwrap(), std::str::from_utf8(src).is_ok());
    for op in [0, 1, 2, 3, 4, 5, 6, 8] {
        let mut r = Reader::new(src);
        let v = match op {
            0 => r.take(size).map(|s| s.len()),
            1 => r.len(),
            2 => r.count(),
            3 => r.bytes().map(|s| s.len()),
            4 => r.str().map(str::len),
            5 => r.section().map(|s| s.rest().len()),
            6 => r.finish().map(|_| 0),
            _ => r.count().and_then(|n| r.take(n)).map(|s| s.len()),
        };
        // Ops 1-5 see a window of the input (its first `size` bytes) and
        // the count past it, as a caller with more than u32::MAX bytes
        // lends them; a span past the window is lent alone to op 7.
        let got = if op == 0 || op == 6 {
            k::gd_boundary(src, 0, op, size as u64).unwrap()
        } else {
            let cut = size.min(src.len());
            let mut got = k::gd_boundary(&src[..cut], 0, op, (src.len() - cut) as u64).unwrap();
            if got.code == 8 {
                let (at, n) = (got.pos as usize, got.written as usize);
                let whole = k::gd_boundary(&src[at..at + n], 0, 7, u64::from(op == 4)).unwrap();
                got = k::GDReader { pos: got.pos + whole.pos, ..whole };
            }
            got
        };
        compare(got, v.as_ref().err().cloned(), r.position());
        if let Ok(n) = v {
            assert_eq!(got.written as usize, n)
        }
    }
    for kind in 0..=12 {
        let mut r = Reader::new(src);
        let value = match kind {
            0 => r.bool().map(u64::from),
            1 | 5 => r.u8().map(u64::from),
            2 | 6 => r.u16().map(u64::from),
            3 | 7 | 9 => r.u32().map(u64::from),
            4 | 8 | 10 => r.u64(),
            11 => r.str().map(|s| s.len() as u64),
            _ => r.bytes().map(|s| s.len() as u64),
        };
        let got = k::gd_inspect(src, kind, 0).unwrap();
        compare(got, value.as_ref().err().cloned(), r.position());
        if let Ok(x) = value {
            assert_eq!(
                if kind < 11 {
                    got.ty
                } else {
                    u64::from(got.tag)
                },
                x
            )
        }
    }
    let mut r = Reader::new(src);
    let bytes = Vec::<u8>::decode(&mut r);
    let prefix = k::gd_byte_prefix(src, 0).unwrap();
    compare(prefix, bytes.as_ref().err().cloned(), r.position());
    if let Ok(data) = bytes {
        assert_eq!(prefix.written as usize, data.len())
    }
    for signed in [false, true] {
        let mut out = [0; 128];
        let got = k::gd_list(&mut out, src, signed).unwrap();
        let mut r = Reader::new(src);
        let decoded = if signed {
            Vec::<i8>::decode(&mut r).map(|a| a.into_iter().map(|x| x as u8).collect())
        } else {
            Vec::<u8>::decode(&mut r)
        }
        .and_then(|v| r.finish().map(|_| v));
        compare(got, decoded.as_ref().err().cloned(), r.position());
        if let Ok(v) = decoded {
            assert_eq!(&out[..got.tag as usize], v)
        }
    }
}
fn values<T: Data>(src: &[u8], other: &[u8]) {
    let s = T::shape();
    let mut w = Writer::new();
    s.encode(&mut w);
    let mut nodes = [0; 64];
    assert_eq!(
        k::gd_shape_decode(w.as_bytes(), &mut nodes).unwrap().code,
        0
    );
    let mut reader = Reader::new(src);
    let want = s.skip(&mut reader);
    let got = k::gd_skip_value(&nodes, src, 0, &mut [0; 195]).unwrap();
    compare(got, want.err(), reader.position());
    assert_eq!(got.steps, reader.steps());

    let mut out = [0; 512];
    let mut reader = Reader::new(src);
    let expected = T::decode(&mut reader);
    let got = k::gd_decode(&nodes, &nodes, &[], src, &[], &mut out, &mut [0; 8], 0, u32::MAX).unwrap();
    compare(got, expected.as_ref().err().cloned(), reader.position());
    if let Ok(x) = expected {
        assert_eq!(&out[..got.written as usize], r::encode(&x))
    }
    for mode in 0..=2 {
        let mut r = Reader::new(src);
        let mut dst = Writer::new();
        let mut placed = vec![];
        let want = if mode == 0 {
            s.convert(&s, &mut r, &[], &mut r::Bytes::Write(&mut dst), &mut placed)
        } else {
            s.locate(&mut r, &[], mode == 2, &mut placed)
        };
        let got = k::gd_convert(
            &nodes,
            &nodes,
            &[],
            src,
            &[],
            &[],
            &[],
            &mut out,
            &mut [0; 1],
            &mut [0; 256],
            mode,
            0,
        )
        .unwrap();
        compare(got, want.err(), r.position());
        assert_eq!(got.steps, r.steps());
        assert_eq!(&out[..got.written as usize], dst.as_bytes());
    }
    let mut left = [0; 2048];
    let mut right = [0; 2048];
    for diff in [false, true] {
        let (mut a, mut b) = (k::GDReader::default(), k::GDReader::default());
        let mut path = [0; 64];
        let depth = k::gd_view(
            &nodes,
            &[],
            src,
            other,
            &mut a,
            &mut b,
            &mut left,
            &mut right,
            &mut path,
            diff,
        )
        .unwrap();
        let (mut x, mut y) = (Reader::new(src), Reader::new(other));
        if diff {
            let mut trail = vec![];
            let want = s.first_difference(&mut x, &mut y, &mut trail);
            let mut error = if b.code != 0 { b } else { a };
            error.pos = a.pos;
            compare(error, want.as_ref().err().cloned(), x.position());
            assert_eq!(b.pos as usize, y.position());
            if let Ok(answer) = want {
                if let Some((l, r)) = answer {
                    assert_eq!(&path[..depth as usize], trail);
                    assert_eq!(&left[..a.written as usize], l.as_bytes());
                    assert_eq!(&right[..b.written as usize], r.as_bytes());
                } else {
                    assert_eq!(depth, u32::MAX)
                }
            }
        } else {
            let mut text = String::new();
            let want = s.render(&mut x, &mut text);
            compare(a, want.err(), x.position());
            assert_eq!(&left[..a.written as usize], text.as_bytes());
        }
    }
}

#[test]
fn generated_grammar() {
    let mut seed = Seed(0x46205921fcab537d);
    let record = r::Record {
        id: 3,
        name: "R",
        fields: vec![
            r::Field {
                tag: 7,
                name: "a",
                shape: Shape::Option(Box::new(Shape::U16)),
                default: None,
            },
            r::Field {
                tag: 8,
                name: "b",
                shape: Shape::U8,
                default: None,
            },
        ],
        retired: r::Retired::default(),
    };
    let mut bytes = Writer::new();
    Shape::Record(record.clone()).encode(&mut bytes);
    let mut words = [0; 32];
    assert_eq!(
        k::gd_shape_decode(bytes.as_bytes(), &mut words)
            .unwrap()
            .code,
        0
    );
    let mut passed = 0;
    for i in 0..COUNT {
        let mut w = Writer::new();
        if i % 1024 < 256 {
            w.u8((i % 256) as u8)
        } else if i % 1024 == 256 {
            for _ in 0..(63 + seed.word() % 4) {
                w.u8(14)
            }
            w.u8(1)
        } else {
            seed.schema(&mut w, 4)
        }
        let mut decl = w.into_bytes();
        if i % 5 == 0 {
            decl.truncate(seed.word() as usize % (decl.len() + 1))
        }
        if i % 7 == 0 && !decl.is_empty() {
            let ix = seed.word() as usize % decl.len();
            decl[ix] = seed.word() as u8;
        }
        let mut raw = [0u8; 64];
        for chunk in raw.chunks_mut(4) {
            chunk.copy_from_slice(&seed.word().to_le_bytes())
        }
        let n = seed.word() as usize % 65;
        if n >= 4 {
            let size = match i % 11 {
                0 => u32::MAX as usize,
                1 => 0,
                2 => n - 3,
                3 => n - 4,
                4 => 1,
                5..=8 => seed.word() as usize % (n - 3),
                _ => seed.word() as usize,
            };
            raw[..4].copy_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
        }
        if i % 7 == 0 {
            raw[0] = 1
        }
        if i % 13 == 0 {
            raw[0] = 0
        }
        let src = &raw[..n];
        let other = &raw[seed.word() as usize % 65..];
        let check = std::panic::catch_unwind(|| {
            schema(&decl);
            fields(&record, &words, src, i);
            strings(src, i);
            readers(src, if i % 9 == 0 { usize::MAX } else { i % 65 });
            match i % 8 {
                0 => values::<u64>(src, other),
                1 => values::<String>(src, other),
                2 => values::<Option<bool>>(src, other),
                3 => values::<Vec<Option<bool>>>(src, other),
                4 => values::<Vec<String>>(src, other),
                5 => values::<Option<[u16; 3]>>(src, other),
                6 => values::<Vec<u8>>(src, other),
                _ => values::<[bool; 2]>(src, other),
            }
        });
        if check.is_err() {
            panic!("case {i} schema={decl:02x?} src={src:02x?} other={other:02x?}")
        }
        passed += 1;
    }
    println!("generated grammar {passed}");
}

fn strings(src: &[u8], i: usize) {
    let mut t = String::new();
    let chars = [
        'a', 'b', '\0', '\n', '\u{1b}', '\r', '\u{301}', 'é', '界', '😀',
    ];
    for b in src {
        t.push(chars[*b as usize % chars.len()]);
    }
    let pattern = ["", "a", "ab", "é", "界", "\n", "😀", "\0"][i % 8];
    let mut out = [0; 2048];
    let got = k::gd_text(&mut out, 0, t.as_bytes()).unwrap();
    assert_eq!(&out[..got as usize], r::text(&[&t]).as_bytes());
    let off = k::gd_find(t.as_bytes(), pattern.as_bytes()).unwrap();
    assert_eq!(
        (off != u32::MAX).then_some(off as usize),
        r::find(&t, pattern)
    );
    let n = k::gd_replace(&mut out, t.as_bytes(), pattern.as_bytes(), b"xyz").unwrap();
    assert_eq!(
        &out[..n as usize],
        r::replace(&t, pattern, "xyz").as_bytes()
    );
    let n = k::gd_replacen(
        &mut out,
        t.as_bytes(),
        pattern.as_bytes(),
        b"xyz",
        (i % 7) as u64,
    )
    .unwrap();
    assert_eq!(
        &out[..n as usize],
        r::replacen(&t, pattern, "xyz", i % 7).as_bytes()
    );
    let result = k::gd_fixed_str(&mut out[..32], t.as_bytes()).unwrap();
    let expected = r::Str::<32>::new(&t);
    assert_eq!(
        result::status(result).err(),
        expected.as_ref().err().cloned()
    );
    if let Ok(s) = expected {
        assert_eq!(&out[..result.pos as usize], s.as_str().as_bytes())
    }
    let mut w = Writer::new();
    w.str(&t);
    let got = k::gd_inspect(w.as_bytes(), 11, 0).unwrap();
    assert_eq!((got.code, got.tag as usize), (0, t.len()));
    assert_eq!(k::gd_fnv1a(src).unwrap(), r::fnv1a(src));
    let mut hash = r::Hasher::new();
    hash.raw(src);
    assert_eq!(k::gd_digest(src).unwrap(), hash.finish());
}

fn fields(record: &r::Record, nodes: &[u64], src: &[u8], i: usize) {
    let mut ends = [0; 2];
    let got = k::gd_field_bytes(nodes, src, &mut ends, &mut [0; 195]).unwrap();
    let expected = r::LoadReport::field_bytes(record, src);
    assert_eq!(result::status(got).err(), expected.as_ref().err().cloned());
    if let Ok(bytes) = expected {
        let mut pos = 0;
        for (end, span) in ends.iter().zip(bytes) {
            assert_eq!(&src[pos..*end as usize], span);
            pos = *end as usize;
        }
        assert_eq!(got.pos as usize, pos);
    }
    let mut r = Reader::new(src);
    let mut w = Writer::new();
    let (step, mode) = if i % 2 == 0 {
        (r::renamed(1, 2), 1)
    } else {
        (r::dropped(1), 0)
    };
    let keep = step.rewrite(&mut r, &mut w).unwrap();
    let mut buf = [0; 64];
    let h = k::gd_header(&k::gd_migration(mode, 1, 2).unwrap(), src, &mut buf).unwrap();
    assert_eq!(
        (h.code, h.pos as usize, h.tag == 5),
        (0, r.position(), keep)
    );
    assert_eq!(&buf[..h.written as usize], w.as_bytes());
}
