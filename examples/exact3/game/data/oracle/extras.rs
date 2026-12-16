use super::*;
pub fn cases() {
    use refusal::Argument::*;
    for (id, code, arguments) in [
        (10, "E0010", vec![Float(33), Float(45)]),
        (11, "E0011", vec![Float64(33), Float64(45)]),
        (12, "E0012", vec![Unsigned(33)]),
        (1201, "E1201", vec![Unsigned(33)]),
        (1202, "E1202", vec![Unsigned(33)]),
        (1203, "E1203", vec![Text("é")]),
        (1204, "E1204", vec![Owned("é".into())]),
        (1205, "E1205", vec![]),
    ] {
        let mut w = Writer::new();
        w.u32(id);
        w.u64(33);
        w.u64(45);
        w.str("é");
        refusal::Refusal { code, arguments }
            .write(|b| {
                w.raw(b);
                Ok::<_, ()>(())
            })
            .unwrap();
        emit("refusal", w);
    }
    for text in ["", "é", "éét", "😀", "😀😀"] {
        let mut w = Writer::new();
        w.str(text);
        let x = Str::<4>::new(text);
        match x {
            Ok(s) => {
                outcome(&mut w, None, s.as_str().len());
                w.raw(s.as_str().as_bytes());
            }
            Err(e) => outcome(&mut w, Some(e), 0),
        }
        emit("fixed", w);
    }
    for row in [b"".as_slice(), b"x", b"\xff\0hello\0"] {
        for step in [renamed(41, 42), dropped(41)] {
            let mut r = Reader::new(row);
            let mut dst = Writer::new();
            let keep = step.rewrite(&mut r, &mut dst).unwrap();
            let mut w = Writer::new();
            w.u64(step.source());
            w.u64(step.destination().unwrap_or(0));
            w.bytes(row);
            w.bool(keep);
            w.len(r.position());
            w.bytes(dst.as_bytes());
            emit("rewrite", w);
        }
    }
    let mut w = Writer::new();
    w.raw(&DESCRIBED);
    for i in 0..=DESCRIBED.len() {
        let mut changed = DESCRIBED;
        if i < changed.len() {
            changed[i] ^= 1;
        }
        let mut row = Writer::new();
        row.raw(&changed);
        row.bool(changed == DESCRIBED);
        emit("marker", row);
    }
    w.bool(matches!(About::plain(), About::Plain));
    w.bool(<u8 as SavedField>::INLINE);
    w.bool(<Shared<u8> as SavedField>::INLINE);
    emit("metadata", w);
    for seed in [0, 1, 7, 128, 1024] {
        let mut held = OrderedMap::new();
        for i in (0..seed).rev() {
            held.insert(i, i * 2);
        }
        let arrivals = [1, 1, 2, 2, 2, 3, 3, 5, 5];
        let mut w = Writer::new();
        w.u32(seed);
        w.len(arrivals.len());
        let mut spare = OrderedMap::new();
        spare.merge_at(
            &held,
            arrivals.len(),
            arrivals.iter().zip(0u32..),
            |key, v, before, after, equal| {
                w.u32(*key);
                w.u32(v);
                w.u32(before.map_or(u32::MAX, |x| *x.0));
                w.u32(after.map_or(u32::MAX, |x| *x.0));
                w.bool(equal);
                v
            },
        );
        w.len(spare.len());
        for (k, v) in spare.iter() {
            w.u32(*k);
            w.u32(*v);
        }
        emit("merge", w);
    }
}

fn rec(fields: &[(u32, Shape)]) -> Shape {
    Shape::Record(Record {
        id: 99,
        name: "",
        retired: Retired::default(),
        fields: fields
            .iter()
            .map(|(tag, s)| Field {
                tag: *tag,
                shape: s.clone(),
                name: "",
                default: None,
            })
            .collect(),
    })
}

pub fn diagnostics() {
    use DecodeError::*;
    for e in [
        End { at: 411 },
        Invalid {
            at: 99,
            what: "a bool",
        },
        UnknownField {
            ty: u64::MAX,
            tag: 32,
        },
        MissingField { ty: 3, tag: 10 },
        UnknownVariant {
            ty: 11,
            tag: u32::MAX,
        },
        TooLong {
            capacity: 7,
            len: 42,
        },
        Reshaped { ty: 90 },
    ] {
        let mut w = Writer::new();
        outcome(&mut w, Some(e.clone()), 0);
        w.str(if let Invalid { what, .. } = e {
            what
        } else {
            ""
        });
        w.str(&e.to_string());
        emit("error", w)
    }
    let mut wire = Wire::default();
    let mut w = Writer::new();
    for (ty, rows) in [
        (4, vec![]),
        (8, vec![(9, 0), (2, 1)]),
        (8, vec![(9, 0), (2, 1)]),
        (4, vec![(0, 0)]),
        (8, vec![(9, 0), (2, 2)]),
        (8, vec![(2, 1), (9, 0)]),
    ] {
        w.bool(wire.is_empty());
        w.u64(ty);
        w.len(rows.len());
        let fields: Vec<_> = rows
            .iter()
            .map(|&(tag, k)| {
                w.u32(tag);
                w.u32(k);
                WireField {
                    tag,
                    skip: match k {
                        0 => None,
                        1 => Some(Shape::U8),
                        _ => Some(Shape::Bool),
                    },
                }
            })
            .collect();
        outcome(&mut w, wire.record_fields(ty, &fields).err(), 0);
        let saved = Reader::evolving(&[], &wire).saved_fields(ty).unwrap();
        w.len(saved.len());
        for f in saved.iter() {
            w.u32(f.tag);
            w.u32(u32::from(f.skip.is_some()));
        }
    }
    emit("wire", w);
    let s = rec(&[
        (6, Shape::U16),
        (5, Shape::Bool),
        (1, Shape::Str(Cap::NONE)),
    ]);
    let Shape::Record(r) = &s else { unreachable!() };
    let data = [1, 2, 0, 2, 0, 0, 0, 33, 44, 55];
    for n in 0..=data.len() {
        let mut w = Writer::new();
        w.bytes(&shape_bytes(&s));
        w.bytes(&data[..n]);
        let fields = LoadReport::field_bytes(r, &data[..n]);
        outcome(&mut w, fields.as_ref().err().cloned(), 0);
        for f in fields.unwrap_or_default() {
            w.bytes(&f);
        }
        emit("spans", w);
    }
    // A failed field followed by one that fails differently: the first
    // refusal must stand. Truncated count, bad presence byte, unknown
    // variant.
    let one = Shape::Enum(exact_game_data::Enum {
        id: 43,
        name: "",
        variants: vec![Variant {
            tag: 1,
            name: "",
            fields: vec![],
            retired: Retired::default(),
            planned: Planned(true),
        }],
    });
    for (first, data) in [
        (Shape::Seq(Box::new(Shape::U8), Cap::NONE), &[5u8][..]),
        (Shape::Option(Box::new(Shape::U8)), &[2, 5][..]),
        (one, &[9, 0, 0, 0, 5][..]),
    ] {
        let s = rec(&[(1, first), (2, Shape::Bool)]);
        let Shape::Record(r) = &s else { unreachable!() };
        let mut w = Writer::new();
        w.bytes(&shape_bytes(&s));
        w.bytes(data);
        let fields = LoadReport::field_bytes(r, data);
        outcome(&mut w, fields.as_ref().err().cloned(), 0);
        for f in fields.unwrap_or_default() {
            w.bytes(&f);
        }
        emit("spans", w);
    }
}

pub fn conversion(
    a: &Shape,
    b: &Shape,
    src: &[u8],
    holes: &[Hole],
    mode: u32,
    cap: u32,
    fault: CodecFault,
) {
    let mut w = Writer::new();
    conversion_into(&mut w, (a, b), a, b, src, holes, mode, cap, fault);
    emit("convert", w)
}
// A declaration held in memory may repeat a tag, which no saved schema
// can carry. Its bytes are written with placeholder tags and a list of
// (node, tag) patches that the replay applies after decoding.
fn dup_conversion(enc: &Shape, s: &Shape, patches: &[(u32, u32)], src: &[u8], holes: &[Hole], mode: u32) {
    let mut w = Writer::new();
    w.len(patches.len());
    for (node, tag) in patches {
        w.u32(*node);
        w.u32(*tag);
    }
    conversion_into(&mut w, (enc, enc), s, s, src, holes, mode, u32::MAX, CodecFault::None);
    emit("dupconvert", w)
}
#[allow(clippy::too_many_arguments)]
fn conversion_into(
    w: &mut Writer,
    enc: (&Shape, &Shape),
    a: &Shape,
    b: &Shape,
    src: &[u8],
    holes: &[Hole],
    mode: u32,
    cap: u32,
    fault: CodecFault,
) {
    w.bytes(&shape_bytes(enc.0));
    w.bytes(&shape_bytes(enc.1));
    w.bytes(src);
    w.section(|w| defaults(w, b, None));
    w.u32(mode);
    w.u32(cap);
    w.u32(fault as u32);
    w.len(holes.len());
    for (path, id) in holes {
        w.u32(*id);
        w.len(path.len());
        for step in *path {
            w.u32(*step);
        }
    }
    // Retired tags of the current shape, keyed by current node as the
    // overlay passes them.
    let mut pairs = Vec::new();
    retired_pairs(b, &mut pairs, &mut 0);
    w.u32(pairs.len() as u32);
    for (node, tag) in pairs {
        w.u64(node);
        w.u32(tag);
    }
    let mut r = Reader::new(src);
    r.set_fault(fault);
    let mut placed = Vec::new();
    let mut out = Writer::new();
    let v = if mode == 0 {
        a.convert(b, &mut r, holes, &mut Bytes::Write(&mut out), &mut placed)
    } else {
        a.locate(&mut r, holes, mode == 2, &mut placed)
    };
    outcome(w, v.err(), r.position());
    w.u64(r.steps());
    w.bytes(out.as_bytes());
    w.len(placed.len());
    for p in placed {
        w.u32(p.hole);
        w.u32(p.met);
        w.len(p.at);
        w.len(p.end);
        w.bytes(&shape_bytes(p.shape));
    }
}
pub fn conversions() {
    use CodecFault::None as good;
    use Shape::*;
    let a = rec(&[(7, U16), (4, U8), (3, Bool)]);
    let b = rec(&[(3, Bool), (7, U16), (4, U8)]);
    let h: &[Hole] = &[(&[3], 33), (&[7], 77)];
    for mode in [0, 1, 2] {
        let data: &[u8] = if mode == 2 { &[3, 5, 6, 1] } else { &[6] };
        conversion(&a, &a, data, h, mode, u32::MAX, good);
        conversion(&a, &a, &[3, 5, 6, 1], &[], mode, u32::MAX, good);
        conversion(&a, &a, data, &[(&[], 0)], mode, u32::MAX, good);
    }
    conversion(&a, &b, &[6], h, 0, u32::MAX, good);
    conversion(&a, &b, &[3, 5, 6, 1], &[], 0, u32::MAX, good);
    conversion(&a, &b, &[3, 5, 6, 1], &[(&[8], 1)], 0, u32::MAX, good);
    let mut c = rec(&[(7, U16), (0, U8), (4, U8), (3, Bool)]);
    conversion(&a, &c, &[3, 5, 6, 1], &[], 0, u32::MAX, good);
    if let Record(r) = &mut c {
        r.fields[1].default = Some(|w| w.u8(255));
    }
    conversion(&a, &c, &[3, 5, 6, 1], &[], 0, u32::MAX, good);
    conversion(&a, &rec(&[]), &[], &[], 0, u32::MAX, good);
    conversion(&U8, &U32, &[7], &[], 0, u32::MAX, good);
    let opt = Option(Box::new(U8));
    for val in [0, 1, 2] {
        conversion(&opt, &opt, &[val], &[(&[0], 2)], 0, u32::MAX, good);
    }
    let array = Array(Box::new(opt), 2);
    conversion(&array, &array, &[1, 0], &[(&[0, 0], 4)], 0, u32::MAX, good);
    for cap in [2, u32::MAX] {
        let s = Seq(Box::new(U8), Cap(cap));
        for fault in [good, CodecFault::CountInBytes, CodecFault::CountUnbounded] {
            conversion(&s, &s, &[3, 0, 0, 0, 1, 9], &[(&[1], 2)], 0, cap, fault);
        }
        conversion(&s, &s, &[3, 0, 0, 0], &[], 0, cap, good);
        let z = Seq(Box::new(rec(&[])), Cap(cap));
        for count in [1u32, 2, 5, u32::MAX] {
            conversion(&z, &z, &count.to_le_bytes(), &[], 0, cap, good);
        }
    }
    // Retired saved fields are skipped by their saved shape, in order and
    // reordered; a dropped field that is not retired is refused; a tag
    // retired on another declaration of the same id does not count.
    let retire = |s: &Shape, tags: &[u32]| {
        let mut s = s.clone();
        if let Record(r) = &mut s {
            r.retired = Retired(tags.to_vec());
        }
        s
    };
    let kept = rec(&[(7, U16), (3, Bool)]);
    for tags in [&[4u32][..], &[], &[5]] {
        conversion(&a, &retire(&kept, tags), &[3, 5, 6, 1], &[], 0, u32::MAX, good);
        conversion(&a, &retire(&kept, tags), &[3, 5, 6, 1], &[(&[3], 9)], 0, u32::MAX, good);
    }
    // Classification refuses a dropped field before any field is read,
    // so truncated input after it still reports the dropped tag.
    conversion(&a, &retire(&kept, &[]), &[3, 5], &[], 0, u32::MAX, good);
    // Duplicate tags in a declaration held in memory, in every mode, and
    // a refusal after them.
    let dup = rec(&[(3, U8), (3, U8), (4, Bool)]);
    let placeholder = rec(&[(3, U8), (9, U8), (4, Bool)]);
    for mode in [0, 1, 2] {
        for data in [&[1u8, 2, 1][..], &[1, 2, 7]] {
            for holes in [&[(&[3][..], 5)][..], &[]] {
                dup_conversion(&placeholder, &dup, &[(2, 3)], data, holes, mode);
            }
        }
    }
    // Reordered with an added field that has no default: the parts
    // written before the refusal stay written.
    let added = rec(&[(3, Bool), (0, U8), (7, U16), (4, U8)]);
    conversion(&a, &added, &[3, 5, 6, 1], &[(&[3], 8)], 0, u32::MAX, good);
    let turned = rec(&[(3, Bool), (7, U16)]);
    conversion(&a, &retire(&turned, &[4]), &[3, 5, 6, 1], &[(&[7], 5)], 0, u32::MAX, good);
    let nested = rec(&[(1, a.clone()), (2, retire(&kept, &[4]))]);
    let other = rec(&[(1, retire(&kept, &[4])), (2, a.clone())]);
    let now = rec(&[(1, kept.clone()), (2, retire(&kept, &[4]))]);
    for old in [&nested, &other] {
        conversion(old, &now, &[3, 5, 6, 1, 4, 0, 1], &[], 0, u32::MAX, good);
    }
    // Enums: a known variant, an unknown one, and a variant whose current
    // declaration reorders its payload.
    let en = |fields: &[(u32, Shape)]| {
        Enum(exact_game_data::Enum {
            id: 41,
            name: "",
            variants: vec![
                Variant { tag: 1, name: "", fields: vec![], retired: Retired::default(), planned: Planned(true) },
                Variant {
                    tag: 2,
                    name: "",
                    fields: fields
                        .iter()
                        .map(|(tag, s)| Field { tag: *tag, name: "", shape: s.clone(), default: None })
                        .collect(),
                    retired: Retired::default(),
                    planned: Planned(true),
                },
            ],
        })
    };
    let e1 = en(&[(4, U8), (6, U16)]);
    let e2 = en(&[(6, U16), (4, U8)]);
    for src in [&[1u8, 0, 0, 0][..], &[2, 0, 0, 0, 9, 1, 2], &[9, 0, 0, 0], &[2, 0, 0]] {
        conversion(&e1, &e1, src, &[], 0, u32::MAX, good);
        conversion(&e1, &e2, src, &[], 0, u32::MAX, good);
        conversion(&e1, &e1, src, &[(&[2, 6], 3)], 1, u32::MAX, good);
    }
    // A saved variant the current enum dropped is refused by the
    // current declaration; the variant it kept converts.
    let mut kept = e1.clone();
    if let Enum(e) = &mut kept {
        e.variants.remove(0);
    }
    for src in [&[1u8, 0, 0, 0][..], &[2, 0, 0, 0, 9, 1, 2]] {
        conversion(&e1, &kept, src, &[], 0, u32::MAX, good);
    }
    // Holes under zero-width items take the counted fast path.
    let z = Seq(Box::new(rec(&[])), Cap::NONE);
    for mode in [0, 1, 2] {
        conversion(&z, &z, &[5, 0, 0, 0], &[(&[3], 7)], mode, u32::MAX, good);
        conversion(&z, &z, &[5, 0, 0, 0], &[(&[1], 6), (&[4], 7)], mode, u32::MAX, good);
        conversion(&z, &z, &[2, 0, 0, 0], &[(&[3], 7)], mode, u32::MAX, good);
    }
    // More holes than a sequence holds: a hole at a place the value lacks.
    let s = Seq(Box::new(U8), Cap::NONE);
    conversion(&s, &s, &[1, 0, 0, 0, 9], &[(&[0], 1), (&[1], 2)], 0, u32::MAX, good);
    conversion(&s, &s, &[2, 0, 0, 0, 9, 8], &[(&[0], 1), (&[1], 2)], 0, u32::MAX, good);
    // E10: the saved variant has a field the current one lacks. Rust has
    // written the tag when it refuses the field.
    let one = |fields: Vec<Field>| {
        Enum(exact_game_data::Enum {
            id: 23,
            name: "",
            variants: vec![Variant { tag: 5, name: "", fields, retired: Retired::default(), planned: Planned(true) }],
        })
    };
    let saved = one(vec![Field { tag: 6, name: "", shape: Bool, default: None }]);
    for src in [&[5u8, 0, 0, 0, 1][..], &[5, 0, 0, 0], &[5, 0, 0]] {
        conversion(&saved, &one(vec![]), src, &[], 0, u32::MAX, good);
    }
    // M9: Some(record 1 { 7: U16, 3: Bool }) into the reordered record; a
    // bad bool at 3 keeps the Option's byte and drops the record's part.
    let pair = rec(&[(7, U16), (3, Bool)]);
    let turned = rec(&[(3, Bool), (7, U16)]);
    for src in [&[1u8, 5, 6, 2][..], &[1, 5, 6, 1], &[1, 5, 6]] {
        conversion(&Option(Box::new(pair.clone())), &Option(Box::new(turned.clone())), src, &[], 0, u32::MAX, good);
    }
}

pub fn describe(s: &Shape, w: &mut Writer, name: &str) {
    w.str(name);
    match s {
        Shape::Seq(x, _) | Shape::Array(x, _) | Shape::Option(x) => describe(x, w, ""),
        Shape::Record(r) => {
            for f in &r.fields {
                describe(&f.shape, w, f.name)
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                w.str(v.name);
                for f in &v.fields {
                    describe(&f.shape, w, f.name)
                }
            }
        }
        _ => {}
    }
}
fn view(s: &Shape, a: &[u8], b: &[u8]) {
    view_in("view", s, a, b)
}
// Float diagnostics form their own family, so the control selection
// does not shift when cases are added to views().
fn view_in(family: &str, s: &Shape, a: &[u8], b: &[u8]) {
    let mut w = Writer::new();
    w.bytes(&shape_bytes(s));
    w.section(|w| describe(s, w, ""));
    w.bytes(a);
    w.bytes(b);
    let mut r = Reader::new(a);
    let mut text = String::new();
    let result = s.render(&mut r, &mut text);
    outcome(&mut w, result.err(), r.position());
    w.str(&text);
    let (mut l, mut r) = (Reader::new(a), Reader::new(b));
    let mut path = Vec::new();
    let diff = s.first_difference(&mut l, &mut r, &mut path);
    outcome(&mut w, diff.as_ref().err().cloned(), l.position());
    w.len(r.position());
    w.len(path.len());
    for tag in &path {
        w.u32(*tag);
    }
    w.str(&s.path_names(&path));
    w.bool(matches!(diff, Ok(Some(_))));
    if let Ok(Some((a, b))) = diff {
        w.str(&a);
        w.str(&b);
    }
    emit(family, w)
}
pub fn views() {
    for s in [
        Shape::U8,
        Shape::U16,
        Shape::U32,
        Shape::U64,
        Shape::I8,
        Shape::I16,
        Shape::I32,
        Shape::I64,
    ] {
        view(&s, &[255; 8], &[0; 8]);
        view(&s, &[0; 8], &[0; 8]);
    }
    view(&Shape::Bool, &[0], &[1]);
    view(&Shape::Bool, &[2], &[1]);
    for (a, b) in [("start", "end"), ("a\n\t\0\\\"", "a"), ("", "")] {
        view(
            &Shape::Str(Cap::NONE),
            &encode(&a.to_owned()),
            &encode(&b.to_owned()),
        );
    }
    let mut cur = rec(&[
        (
            2,
            Shape::Option(Box::new(Shape::Seq(Box::new(Shape::I8), Cap::NONE))),
        ),
        (7, Shape::Bool),
    ]);
    if let Shape::Record(r) = &mut cur {
        r.fields[0].name = "items";
    }
    let a = [1, 2, 0, 0, 0, 3, 255, 0];
    for b in [
        &a[..],
        &[0, 1],
        &[1, 0, 0, 0, 0, 1],
        &[1, 2, 0, 0, 0, 3, 4, 0],
        &[1, 2, 0, 0, 0, 3, 255, 1],
        &[1, 2],
    ] {
        view(&cur, &a, b)
    }
    let en = Shape::Enum(Enum {
        id: 5,
        name: "",
        variants: vec![
            Variant {
                tag: 1,
                name: "Unit",
                fields: vec![],
                retired: Retired::default(),
                planned: Planned(true),
            },
            Variant {
                tag: 2,
                name: "Pair",
                fields: vec![Field {
                    tag: 0,
                    name: "",
                    shape: Shape::Array(Box::new(Shape::I8), 2),
                    default: None,
                }],
                retired: Retired::default(),
                planned: Planned(true),
            },
        ],
    });
    for b in [
        [1, 0, 0, 0, 0, 0],
        [2, 0, 0, 0, 3, 55],
        [2, 0, 0, 0, 3, 5],
        [3, 0, 0, 0, 3, 55],
    ] {
        view(&en, &[2, 0, 0, 0, 3, 5], &b)
    }
    view(&Shape::Array(Box::new(rec(&[])), 100), &[], &[]);
    // A failed leaf followed by a field that fails differently: the
    // first refusal and its position must stand.
    for (first, a) in [
        (Shape::Str(Cap::NONE), &[1u8, 0, 0, 0, 255, 5][..]),
        (Shape::U32, &[5][..]),
    ] {
        view(&rec(&[(1, first), (2, Shape::Bool)]), a, &[0, 0, 0, 0, 0]);
    }
    // The hollow budget is the input length, charged across containers:
    // at it and just past it, alone and summed over two lists.
    let empty = Shape::Seq(Box::new(rec(&[])), Cap::NONE);
    for count in [4u32, 5] {
        view(&empty, &count.to_le_bytes(), &count.to_le_bytes());
    }
    let two = rec(&[(1, empty.clone()), (2, empty.clone())]);
    for (x, y) in [(4u32, 4u32), (5, 3), (5, 4)] {
        let mut a = x.to_le_bytes().to_vec();
        a.extend(y.to_le_bytes());
        view(&two, &a, &a);
    }
    // A Seq count is checked against the bytes first, so arrays meet
    // the budget: at it, past it, and summed over two arrays.
    let none = rec(&[]);
    for n in [4u32, 5] {
        view(&Shape::Array(Box::new(none.clone()), n), &[9; 4], &[9; 4]);
    }
    let pair = rec(&[
        (1, Shape::Array(Box::new(none.clone()), 3)),
        (2, Shape::Array(Box::new(none), 3)),
    ]);
    for len in [4usize, 6] {
        view(&pair, &vec![9; len], &vec![9; len]);
    }
    // Caller-supplied paths may step past a leaf or into repeated items.
    let named = |fields: &[(u32, &'static str, Shape)]| {
        let mut s = rec(&fields.iter().map(|(t, _, s)| (*t, s.clone())).collect::<Vec<_>>());
        if let Shape::Record(r) = &mut s {
            for (f, (_, n, _)) in r.fields.iter_mut().zip(fields) {
                f.name = n;
            }
        }
        s
    };
    let inner = named(&[(5, "b", Shape::Bool)]);
    let tree = named(&[
        (1, "a", Shape::U8),
        (2, "c", inner.clone()),
        (3, "s", Shape::Seq(Box::new(inner.clone()), Cap::NONE)),
        (4, "o", Shape::Option(Box::new(Shape::Array(Box::new(inner), 2)))),
        (6, "", Shape::Str(Cap::NONE)),
    ]);
    for path in [
        &[][..],
        &[1],
        &[1, 5],
        &[1, 5, 5],
        &[2, 5],
        &[2, 5, 5],
        &[3, 0, 5],
        &[3, 5],
        &[4, 1, 5],
        &[6, 5],
        &[6],
        &[9, 5],
    ] {
        path_row(&tree, path);
    }
    // E09: a miss inside a variant's payload uses the payload up, so the
    // next step names a variant again.
    let leaf = |tag, name| Field { tag, name, shape: Shape::Bool, default: None };
    let choice = Shape::Enum(Enum {
        id: 23,
        name: "Choice",
        variants: vec![
            Variant { tag: 5, name: "V", fields: vec![leaf(6, "a")], retired: Retired::default(), planned: Planned(true) },
            Variant { tag: 7, name: "", fields: vec![leaf(1, "")], retired: Retired::default(), planned: Planned(true) },
        ],
    });
    let holder = Shape::Option(Box::new(Shape::Seq(Box::new(choice.clone()), Cap::NONE)));
    for path in [&[5, 999, 5][..], &[5, 6, 5], &[5, 6], &[5, 999], &[5, 5, 6], &[999, 5, 6], &[7, 1, 7, 9], &[7, 7]] {
        path_row(&choice, path);
    }
    for path in [&[0, 5, 999, 5][..], &[3, 5, 6, 1]] {
        path_row(&holder, path);
    }
}

fn path_row(s: &Shape, path: &[u32]) {
    let mut w = Writer::new();
    w.bytes(&shape_bytes(s));
    w.section(|w| describe(s, w, ""));
    w.len(path.len());
    for t in path {
        w.u32(*t);
    }
    w.str(&s.path_names(path));
    emit("pathname", w);
}

pub fn migrations() {
    let step = migrate::<u8, u16>(|x| (x != 0).then_some(x as u16 + 256));
    for bytes in [&[][..], &[0], &[1, 2], &[255]] {
        let mut r = Reader::new(bytes);
        let mut dst = Writer::new();
        let result = step.rewrite(&mut r, &mut dst);
        let mut w = Writer::new();
        w.bytes(bytes);
        w.bool(step.is_typed());
        w.u64(step.source());
        w.u64(step.destination().unwrap());
        outcome(&mut w, result.clone().err(), r.position());
        w.bool(result.unwrap_or(false));
        w.bytes(dst.as_bytes());
        emit("typed", w);
    }
    let mut report = LoadReport::default();
    let mut w = Writer::new();
    for (id, flags) in [(7, 0), (5, 7), (7, 3), (5, 4)] {
        w.u64(id);
        w.u32(flags);
        w.len(report.record(id, flags & 1 != 0, flags & 2 != 0, flags & 4 != 0));
        w.len(report.records.len());
        for r in &report.records {
            for n in [
                r.id,
                r.visited,
                r.migrated,
                r.changed,
                r.defaulted,
                r.removed,
            ] {
                w.u64(n);
            }
        }
    }
    emit("records", w);
    for (old, supplied, now) in [
        (vec![9], vec![3], vec![9, 2, 3]),
        (vec![], vec![2, 3], vec![2, 3]),
        (vec![3], vec![], vec![3]),
    ] {
        let mut w = Writer::new();
        let mut shape = |tags: Vec<u32>| {
            w.len(tags.len());
            let mut fields = vec![];
            for t in tags {
                w.u32(t);
                fields.push((t, Shape::U8));
            }
            let Shape::Record(r) = rec(&fields) else {
                unreachable!()
            };
            r
        };
        let (a, b, c) = (shape(old), shape(supplied), shape(now));
        let mut report = LoadReport::default();
        w.bool(report.defaults(99, &a, &b, &c));
        w.len(report.fields.len());
        for x in report.fields {
            w.u32(x.tag);
            w.u64(x.changed);
            w.u64(x.defaulted);
        }
        emit("defaults", w);
    }
}

static TEST_FIELDS: &[Slot] = &[
    Slot {
        tag: 7,
        name: "x",
        shape: u8::shape,
        skip: skip::<u8>,
        default: None,
    },
    Slot {
        tag: 2,
        name: "z",
        shape: u8::shape,
        skip: skip::<u8>,
        default: Some(|w| w.u8(88)),
    },
];
pub fn plans() {
    for tags in [
        &[7u32][..],
        &[2, 7],
        &[7, 9],
        &[2],
        &[7, 2],
        &[9, 7],
        &[77],
        &[],
    ] {
        for fault in [
            CodecFault::None,
            CodecFault::RawDefault,
            CodecFault::SavedOrder,
            CodecFault::NoFinish,
        ] {
            let data = [1u8, 2, 3, 4, 5];
            let mut wire = Wire::default();
            let fields: Vec<_> = tags
                .iter()
                .map(|&tag| WireField {
                    tag,
                    skip: (tag == 9).then_some(Shape::U16),
                })
                .collect();
            wire.record_fields(31, &fields).unwrap();
            let mut r = Reader::evolving(&data, &wire);
            r.set_fault(fault);
            let mut cursor = Cursor::default();
            let v: Result<(u8, u8), DecodeError> = (|| {
                cursor.plan(&mut r, 31, TEST_FIELDS)?;
                let a = cursor.field(&mut r)?;
                let b = cursor.or_default(&mut r)?;
                cursor.finish(&mut r);
                Ok((a, b))
            })();
            let mut w = Writer::new();
            w.u32(fault as u32);
            w.raw(&data);
            w.len(tags.len());
            for &tag in tags {
                w.u32(tag)
            }
            outcome(&mut w, v.clone().err(), r.position());
            if let Ok((a, b)) = v {
                w.u8(a);
                w.u8(b);
            }
            emit("plans", w);
        }
    }
}

pub fn boundaries() {
    for op in [0, 1, 2, 3, 4, 5, 6, 8] {
        for data in [
            &[][..],
            &[1],
            &[0, 0, 0, 0],
            &[1, 0, 0, 0, 255],
            &[2, 0, 0, 0, 1],
            &[2, 0, 0, 0, 0xc3, 0xa9],
            &[255, 255, 255, 255],
            &[2, 0, 0, 0, 5, 0, 4],
        ] {
            let mut r = Reader::new(data);
            let v: Result<u64, _> = match op {
                0 => r.take(2).map(|x| x.len() as u64),
                1 => r.len().map(|n| n as u64),
                2 => r.count().map(|n| n as u64),
                3 => r.bytes().map(|s| s.len() as u64),
                4 => r.str().map(|s| s.len() as u64),
                5 => r.section().map(|c| c.rest().len() as u64),
                6 => r.finish().map(|_| 0),
                _ => r.count().and_then(|n| r.take(n)).map(|s| s.len() as u64),
            };
            let mut w = Writer::new();
            w.u32(op);
            w.bytes(data);
            outcome(&mut w, v.clone().err(), r.position());
            w.u64(v.unwrap_or(0));
            emit("boundary", w);
        }
    }
}

pub fn lists() {
    for data in [
        &[][..],
        &[0, 0, 0, 0],
        &[1, 0, 0, 0, 0],
        &[2, 0, 0, 0, 1],
        &[3, 0, 0, 0, 0, 0, 1],
    ] {
        let mut r = Reader::new(data);
        let value = Vec::<()>::decode(&mut r);
        let mut w = Writer::new();
        w.bytes(data);
        outcome(&mut w, value.err(), r.position());
        emit("grown", w);
    }
}

pub fn debug_cases() {
    use Shape::*;
    for a in [
        "á😀",
        "\u{301}",
        "\u{7f}\u{1}\u{a0}\u{200d}",
        "x\u{301}y",
        "\u{10ffff}",
        "\\\"'\t\r\n\0",
    ] {
        view_in(
            "debugview",
            &Str(Cap::NONE),
            &encode(&a.to_owned()),
            &encode(&"hello".to_owned()),
        );
    }
    for bits in [
        0,
        1,
        0x7fffff,
        0x800000,
        0x7f7fffff,
        0x80000000u32,
        0x7fc01234,
        0xff800000,
        1e-5f32.to_bits(),
        1e-4f32.to_bits(),
        1e15f32.to_bits(),
        1e16f32.to_bits(),
        1.25f32.to_bits(),
    ] {
        view_in("debugview", &F32, &bits.to_le_bytes(), &1f32.to_le_bytes());
    }
    for bits in [
        0,
        1,
        0xfffffffffffff,
        0x10000000000000,
        0x7fefffffffffffff,
        0x8000000000000000u64,
        0xfff8000000000001,
        0xfff0000000000000,
        1e-5f64.to_bits(),
        1e-4f64.to_bits(),
        1e15f64.to_bits(),
        1e16f64.to_bits(),
        (-0.125f64).to_bits(),
    ] {
        view_in("debugview", &F64, &bits.to_le_bytes(), &1f64.to_le_bytes());
    }
}

pub fn evolution() {
    let variant = |planned: bool, tags: &[u32]| {
        Shape::Enum(Enum {
            id: 34,
            name: "",
            variants: vec![Variant {
                tag: 7,
                name: "V",
                fields: tags
                    .iter()
                    .map(|&tag| Field {
                        tag,
                        name: "",
                        shape: Shape::U8,
                        default: None,
                    })
                    .collect(),
                retired: Retired::default(),
                planned: Planned(planned),
            }],
        })
    };
    for planned in [false, true] {
        let a = variant(true, &[1, 2]);
        for b in [
            variant(planned, &[1, 2]),
            variant(planned, &[2, 1]),
            variant(planned, &[2]),
        ] {
            let mut wire = Wire::default();
            let result = a.evolved(&b, 0, &mut wire);
            let mut w = Writer::new();
            w.bool(planned);
            w.bytes(&shape_bytes(&a));
            w.bytes(&shape_bytes(&b));
            outcome(&mut w, result.err(), 0);
            w.bool(!wire.is_empty());
            emit("evolve", w)
        }
    }
}

pub fn containers() {
    let mut seq = Seq::<u32, 2>::new();
    let mut w = Writer::new();
    for op in [0, 1, 1, 1, 0, 1, 2, 0] {
        w.u32(op);
        let mut ret = None;
        let err = match op {
            0 => {
                ret = seq.pop();
                None
            }
            1 => seq.push(12).err(),
            _ => {
                seq.clear();
                None
            }
        };
        outcome(&mut w, err, seq.len());
        w.u32(ret.unwrap_or(u32::MAX));
        w.bytes(&encode(&seq));
    }
    emit("seq", w);
    for bytes in [
        &[][..],
        &[2, 0, 0, 0],
        &[1, 0, 0, 0, 1],
        &[3, 0, 0, 0, 1, 2, 3],
        &[2, 0, 0, 0, 1, 0],
    ] {
        let mut r = Reader::new(bytes);
        let result = Seq::<bool, 2>::skip(&mut r);
        let mut w = Writer::new();
        w.bytes(bytes);
        outcome(&mut w, result.err(), r.position());
        emit("seqskip", w);
    }
    for storage in 0..5 {
        let about = match storage {
            0 => u8::about(),
            1 => Str::<13>::about(),
            2 => Seq::<bool, 7>::about(),
            3 => Option::<u16>::about(),
            _ => Shared::<Str<6>>::about(),
        };
        let (tag, cap) = match about {
            About::Plain => (0, u32::MAX),
            About::Capped(n, _) => (2, n),
            About::Items(_) => (3, u32::MAX),
            _ => unreachable!(),
        };
        let mut w = Writer::new();
        w.u32(storage);
        w.u32(tag);
        w.u32(cap);
        emit("about", w)
    }
}
pub fn chunks() {
    use refusal::{Argument::*, Refusal};
    let body = Refusal {
        code: "E0007",
        arguments: vec![
            Signed(-7),
            Unsigned(77),
            Float(1),
            Float64(2),
            Text("é"),
            Owned("abc".into()),
            Nested(Box::new(Refusal {
                code: "E1000",
                arguments: vec![Formats(vec![0, 255])],
            })),
        ],
    };
    for stop in 0..=22 {
        let mut w = Writer::new();
        w.u32(stop);
        let mut index = 0;
        let result = body.write(|chunk| {
            w.bytes(chunk);
            if index == stop {
                return Err(());
            }
            index += 1;
            Ok(())
        });
        w.bool(result.is_ok());
        w.u32(index);
        emit("chunks", w)
    }
}

pub fn messages() {
    use refusal::*;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    // (id, min bits, max bits): the clamp messages print both bounds.
    let cases: [(u32, u64, u64); 9] = [
        (10, 1f32.to_bits() as u64, (-1f32).to_bits() as u64),
        (11, f64::NAN.to_bits(), 1f64.to_bits()),
        (1201, 42, 0),
        (1202, 42, 0),
        (1203, 0, 0),
        (1204, 0, 0),
        (1205, 0, 0),
        (10, 2.5f32.to_bits() as u64, 1.5f32.to_bits() as u64),
        (11, 1e-7f64.to_bits(), (-2.5e20f64).to_bits()),
    ];
    for (id, a, b) in cases {
        let err = std::panic::catch_unwind(|| match id {
            10 => {
                clamp_f32(0., f32::from_bits(a as u32), f32::from_bits(b as u32));
            }
            11 => {
                clamp_f64(0., f64::from_bits(a), f64::from_bits(b));
            }
            1201 => column_mismatch(a as u32),
            1202 => column_missing(a as u32),
            1203 => fallback_captured("é"),
            1204 => fallback_populated("é"),
            _ => mixed_page(),
        })
        .unwrap_err();
        let msg = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied())
            .unwrap();
        let mut w = Writer::new();
        w.u32(id);
        w.u64(a);
        w.u64(b);
        w.str(msg);
        emit("messages", w)
    }
    std::panic::set_hook(hook);
}

// Generated schema evolution: a random saved shape and a current shape
// derived from it by retiring, dropping, adding, reordering, renaming and
// reshaping. Retired tags travel beside the shapes, in the overlay's
// preorder, because shape bytes do not hold them. For a successful
// evolution each saved record or variant lists the plan Rust kept.
struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn fields(&mut self, depth: u32) -> Vec<Field> {
        let mut tags = vec![1u32, 2, 3, 4, 5];
        let n = self.below(4) as usize;
        (0..n)
            .map(|_| {
                let tag = tags.remove(self.below(tags.len() as u64) as usize);
                Field { tag, name: "", shape: self.shape(depth + 1), default: None }
            })
            .collect()
    }
    fn shape(&mut self, depth: u32) -> Shape {
        let pick = if depth >= 3 { self.below(3) } else { self.below(9) };
        match pick {
            0 => Shape::U8,
            1 => Shape::U16,
            2 => Shape::Str(Cap::NONE),
            3 => Shape::Option(Box::new(self.shape(depth + 1))),
            4 => Shape::Seq(Box::new(self.shape(depth + 1)), Cap::NONE),
            5 => Shape::Array(Box::new(self.shape(depth + 1)), 1 + self.below(2) as u32),
            6 | 7 => Shape::Record(Record {
                id: 1 + self.below(3),
                name: "",
                fields: self.fields(depth),
                retired: Retired::default(),
            }),
            _ => Shape::Enum(Enum {
                id: 8 + self.below(2),
                name: "",
                variants: {
                    let mut tags = vec![1u32, 2, 3];
                    let n = 1 + self.below(2) as usize;
                    (0..n)
                        .map(|_| {
                            let tag = tags.remove(self.below(tags.len() as u64) as usize);
                            Variant {
                                tag,
                                name: "",
                                fields: self.fields(depth),
                                retired: Retired::default(),
                                planned: Planned(self.below(2) == 0),
                            }
                        })
                        .collect()
                },
            }),
        }
    }
    fn evolve_fields(&mut self, fields: &[Field], depth: u32) -> (Vec<Field>, Vec<u32>) {
        let mut now = Vec::new();
        let mut retired = Vec::new();
        for f in fields {
            match self.below(8) {
                0 => retired.push(f.tag),
                1 => {}
                _ => now.push(Field { shape: self.evolve(&f.shape, depth + 1), ..f.clone() }),
            }
        }
        if self.below(4) == 0 && now.len() > 1 {
            now.swap(0, 1);
        }
        if self.below(4) == 0 {
            let tag = 1 + self.below(6) as u32;
            if !now.iter().any(|f| f.tag == tag) {
                now.push(Field { tag, name: "", shape: Shape::U8, default: None });
            }
        }
        if self.below(4) == 0 {
            retired.push(1 + self.below(6) as u32);
        }
        (now, retired)
    }
    fn evolve(&mut self, s: &Shape, depth: u32) -> Shape {
        if self.below(16) == 0 {
            return self.shape(depth);
        }
        match s {
            Shape::Option(x) => Shape::Option(Box::new(self.evolve(x, depth + 1))),
            Shape::Seq(x, c) => Shape::Seq(Box::new(self.evolve(x, depth + 1)), *c),
            Shape::Array(x, n) => {
                let n = if self.below(8) == 0 { n + 1 } else { *n };
                Shape::Array(Box::new(self.evolve(x, depth + 1)), n)
            }
            Shape::Record(r) => {
                let (fields, retired) = self.evolve_fields(&r.fields, depth);
                let id = if self.below(16) == 0 { r.id + 1 } else { r.id };
                Shape::Record(Record { id, name: "", fields, retired: Retired(retired) })
            }
            Shape::Enum(e) => {
                let mut variants = Vec::new();
                for v in &e.variants {
                    if self.below(10) == 0 {
                        continue;
                    }
                    let (fields, retired) = self.evolve_fields(&v.fields, depth);
                    variants.push(Variant {
                        tag: v.tag,
                        name: "",
                        fields,
                        retired: Retired(retired),
                        planned: Planned(self.below(3) != 0),
                    });
                }
                if self.below(6) == 0 && !variants.iter().any(|v| v.tag == 7) {
                    variants.push(Variant {
                        tag: 7,
                        name: "",
                        fields: vec![],
                        retired: Retired::default(),
                        planned: Planned(true),
                    });
                }
                Shape::Enum(Enum { id: e.id, name: "", variants })
            }
            other => other.clone(),
        }
    }
}

// The overlay's node layout: eight words per node in preorder, a variant
// node before its fields. Retired tags are keyed by their current node.
pub fn retired_pairs(s: &Shape, out: &mut Vec<(u64, u32)>, next: &mut u64) {
    let at = 8 * *next;
    *next += 1;
    match s {
        Shape::Option(x) | Shape::Seq(x, _) | Shape::Array(x, _) => retired_pairs(x, out, next),
        Shape::Record(r) => {
            out.extend(r.retired.0.iter().map(|&t| (at, t)));
            for f in &r.fields {
                retired_pairs(&f.shape, out, next);
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                let at = 8 * *next;
                *next += 1;
                out.extend(v.retired.0.iter().map(|&t| (at, t)));
                for f in &v.fields {
                    retired_pairs(&f.shape, out, next);
                }
            }
        }
        _ => {}
    }
}

fn planned_flags(s: &Shape, out: &mut Vec<u8>) {
    match s {
        Shape::Option(x) | Shape::Seq(x, _) | Shape::Array(x, _) => planned_flags(x, out),
        Shape::Record(r) => {
            for f in &r.fields {
                planned_flags(&f.shape, out);
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                out.push(v.planned.0 as u8);
                for f in &v.fields {
                    planned_flags(&f.shape, out);
                }
            }
        }
        _ => {}
    }
}

fn saved_plans(s: &Shape, wire: &Wire, w: &mut Writer) {
    let plan = |ty: u64, w: &mut Writer| {
        w.u64(ty);
        match Reader::evolving(&[], wire).saved_fields(ty) {
            None => w.bool(false),
            Some(fields) => {
                w.bool(true);
                w.u32(fields.len() as u32);
                for f in fields.iter() {
                    w.u32(f.tag);
                    w.bool(f.skip.is_some());
                }
            }
        }
    };
    match s {
        Shape::Option(x) | Shape::Seq(x, _) | Shape::Array(x, _) => saved_plans(x, wire, w),
        Shape::Record(r) => {
            plan(r.id, w);
            for f in &r.fields {
                saved_plans(&f.shape, wire, w);
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                plan(variant_id(e.id, v.tag), w);
                for f in &v.fields {
                    saved_plans(&f.shape, wire, w);
                }
            }
        }
        _ => {}
    }
}

fn count_plans(s: &Shape) -> u32 {
    match s {
        Shape::Option(x) | Shape::Seq(x, _) | Shape::Array(x, _) => count_plans(x),
        Shape::Record(r) => 1 + r.fields.iter().map(|f| count_plans(&f.shape)).sum::<u32>(),
        Shape::Enum(e) => e
            .variants
            .iter()
            .map(|v| 1 + v.fields.iter().map(|f| count_plans(&f.shape)).sum::<u32>())
            .sum(),
        _ => 0,
    }
}

pub fn generated_evolution() {
    let mut g = Gen(0x5eed_e701_7e00_0001);
    let mut emitted = 0;
    while emitted < 512 {
        let mut old = g.shape(0);
        if g.below(2) == 0 {
            old = Shape::Record(Record {
                id: 1,
                name: "",
                fields: g.fields(0),
                retired: Retired::default(),
            });
        }
        let now = g.evolve(&old, 0);
        let (a, b) = (shape_bytes(&old), shape_bytes(&now));
        if a.len() > 400 || b.len() > 400 {
            continue;
        }
        let mut pairs = Vec::new();
        retired_pairs(&now, &mut pairs, &mut 0);
        let mut planned = Vec::new();
        planned_flags(&now, &mut planned);
        let mut wire = Wire::default();
        let ty = g.below(3);
        let result = old.evolved(&now, ty, &mut wire);
        let mut w = Writer::new();
        w.bytes(&a);
        w.bytes(&b);
        w.u64(ty);
        w.u32(pairs.len() as u32);
        for (owner, tag) in pairs {
            w.u64(owner);
            w.u32(tag);
        }
        w.bytes(&planned);
        let ok = result.is_ok();
        outcome(&mut w, result.err(), 0);
        if ok {
            w.u32(count_plans(&old));
            saved_plans(&old, &wire, &mut w);
        }
        emit("evolution", w);
        emitted += 1;
    }
}

// Word, length-prefixed and string writes through both Sip widths, with
// the stream held at every offset 0..8 before the word.
pub fn sip_words() {
    let noise = hash::noise(64);
    for n in 0..64usize {
        let lo = 0x2545f4914f6cdd1du64.wrapping_mul(n as u64 + 1);
        let hi = lo.rotate_left(29) ^ n as u64;
        let lead = &noise[..n % 9];
        let body = &noise[n % 9..n % 9 + n % 17];
        let mut wide = Sip::<2, 4>::keyed(lo, hi);
        wide.raw(lead);
        wide.u64(lo);
        wide.bytes(body);
        wide.u64(hi);
        let mut narrow = Hasher::new();
        narrow.raw(lead);
        narrow.u64(hi);
        narrow.str(std::str::from_utf8(&body.iter().map(|b| b & 0x7f).collect::<Vec<_>>()).unwrap());
        narrow.u64(lo);
        let mut w = Writer::new();
        w.u64(lo);
        w.u64(hi);
        w.bytes(lead);
        w.bytes(body);
        w.u64(wide.finish());
        w.u64(narrow.finish());
        emit("sipword", w);
    }
}
