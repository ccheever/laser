// Stock Rust's Data for Links (the derive, Links in forged.rs) and for
// the debug WorldMatrix, against which K's codec (tree/codec.lsrk) is
// replayed:
//   h  each shape's wire form and its per-node names and type names;
//   a  each about: form, Rust name, and each field's Items depth;
//   c  decodes of whole, cut and corrupted bytes, with the reader's position;
//   p  decodes of Links saved with other fields (Reader::evolving), with
//      reordered, missing, unknown, repeated and retired fields;
//   w  WorldMatrix encodes.
// Every refusal is written with its code, offset, text, tag and type.

fn codec_hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn codec_walk(s: &data::Shape, label: &str, names: &mut data::Writer, types: &mut data::Writer) {
    names.str(label);
    match s {
        data::Shape::Record(r) => {
            types.str(r.name);
            for f in &r.fields {
                codec_walk(&f.shape, f.name, names, types);
            }
        }
        data::Shape::Option(c) | data::Shape::Seq(c, _) | data::Shape::Array(c, _) => {
            types.str("");
            codec_walk(c, "", names, types);
        }
        _ => types.str(""),
    }
}

fn codec_shape_line(which: u32, s: data::Shape) {
    let (mut wire, mut names, mut types) = (data::Writer::new(), data::Writer::new(), data::Writer::new());
    s.encode(&mut wire);
    codec_walk(&s, "", &mut names, &mut types);
    println!("h {which} {} {} {}", codec_hex(wire.as_bytes()), codec_hex(names.as_bytes()), codec_hex(types.as_bytes()));
}

fn codec_about_line(which: u32, about: data::About) {
    let data::About::Record(name, fields) = about else { panic!("a record's about") };
    assert!(std::ptr::eq(fields.marked, &data::DESCRIBED));
    let form = match fields.form {
        data::Form::Named => 0,
        data::Form::Positional => 1,
        data::Form::Unit => 2,
    };
    let mut line = format!("a {which} {form} {} {}", codec_hex(name.as_bytes()), fields.fields.len());
    for told in fields.fields {
        // K's rows carry neither; the stock abouts have none.
        assert!(told.unit.is_empty() && told.default.is_none());
        let (mut depth, mut a) = (0, (told.about)());
        while let data::About::Items(next) = a {
            depth += 1;
            a = next();
        }
        assert!(matches!(a, data::About::Plain));
        line += &format!(" {depth}");
    }
    println!("{line}");
}

/// A refusal as K reports it: code, offset, text, tag and type.
fn codec_refusal(e: &data::DecodeError) -> (u32, u64, &'static str, u32, u64) {
    use data::DecodeError as D;
    match *e {
        D::End { at } => (1, at as u64, "", 0, 0),
        D::Invalid { at, what } => (2, at as u64, what, 0, 0),
        D::UnknownField { ty, tag } => (3, 0, "", tag, ty),
        D::MissingField { ty, tag } => (4, 0, "", tag, ty),
        D::UnknownVariant { ty, tag } => (5, 0, "", tag, ty),
        D::TooLong { capacity, len } => (6, capacity as u64, "", len as u32, 0),
        D::Reshaped { ty } => (7, 0, "", 0, ty),
        _ => panic!("a refusal K does not report: {e:?}"),
    }
}

fn codec_result(result: Result<(u32, Vec<u64>), data::DecodeError>, read: usize) -> String {
    match result {
        Ok((some, got)) => {
            let words: Vec<String> = got.iter().map(|w| w.to_string()).collect();
            format!("0 0 - 0 0 {read} {some} {}", words.join(" "))
        }
        Err(e) => {
            let (code, at, what, tag, ty) = codec_refusal(&e);
            format!("{code} {at} {} {tag} {ty} {read} 0", codec_hex(what.as_bytes()))
        }
    }
}

fn codec_links(r: &mut data::Reader) -> Result<(u32, Vec<u64>), data::DecodeError> {
    let l = <Links as data::Data>::decode(r)?;
    let row = [l.parent, l.prev, l.next, l.first, l.last];
    let some = row.iter().enumerate().fold(0, |m, (i, e)| m | (e.is_some() as u32) << i);
    Ok((some, row.iter().map(|e| word(*e)).collect()))
}

#[cfg(debug_assertions)]
fn codec_matrix(r: &mut data::Reader) -> Result<(u32, Vec<u64>), data::DecodeError> {
    let m = <WorldMatrix as data::Data>::decode(r)?;
    Ok((0, m.0.iter().flatten().map(|v| v.to_bits() as u64).collect()))
}

/// The whole input, every proper prefix, and every byte changed by each mask.
fn codec_variants(bytes: &[u8], masks: &[u8]) -> Vec<Vec<u8>> {
    let mut all = vec![bytes.to_vec()];
    all.extend((0..bytes.len()).map(|n| bytes[..n].to_vec()));
    for &m in masks {
        for i in 0..bytes.len() {
            let mut b = bytes.to_vec();
            b[i] ^= m;
            all.push(b);
        }
    }
    all
}

fn codec_in_place(which: u32, group: usize, bytes: &[u8], masks: &[u8], decode: fn(&mut data::Reader) -> Result<(u32, Vec<u64>), data::DecodeError>) {
    for input in codec_variants(bytes, masks) {
        let mut r = data::Reader::new(&input);
        let result = decode(&mut r);
        println!("c {which} {group} {} {}", codec_hex(&input), codec_result(result, r.position()));
    }
}

fn codec_vectors() {
    use data::Data;
    codec_shape_line(0, Links::shape());
    codec_about_line(0, Links::about());
    #[cfg(debug_assertions)]
    {
        codec_shape_line(1, WorldMatrix::shape());
        codec_about_line(1, WorldMatrix::about());
    }
    let all_ones = Entity { index: u32::MAX, generation: u32::MAX };
    let rows: Vec<[Option<Entity>; 5]> = (0..16u32)
        .map(|k| {
            let mask = [0, 31, 1, 2, 4, 8, 16, 5, 10, 21, 30, 15, 17, 24, 6, 31][k as usize];
            std::array::from_fn(|i| {
                let e = match (k + i as u32) % 4 {
                    0 => all_ones,
                    1 => Entity { index: 0, generation: 0 },
                    2 => Entity { index: 7 * k + i as u32, generation: u32::MAX - k },
                    _ => Entity { index: 0x8000_0000 | k, generation: 3 * i as u32 },
                };
                (mask >> i & 1 != 0).then_some(e)
            })
        })
        .collect();
    let encode = |row: &[Option<Entity>; 5]| {
        let [parent, prev, next, first, last] = *row;
        data::encode(&Links { parent, prev, next, first, last })
    };
    for (group, row) in rows.iter().enumerate() {
        codec_in_place(0, group, &encode(row), &[0x01, 0xff], codec_links);
    }
    #[cfg(debug_assertions)]
    {
        let odd = [0.0, -0.0, 1.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::MIN_POSITIVE, -7.25e9];
        let quiet = f32::from_bits(0x7fc0_0001);
        let loud = f32::from_bits(0xffa0_0000);
        let matrices = [
            WorldMatrix([[0.0; 4]; 4]),
            WorldMatrix(std::array::from_fn(|i| std::array::from_fn(|j| odd[(i * 5 + j * 3) % 8]))),
            WorldMatrix(std::array::from_fn(|i| std::array::from_fn(|j| [quiet, loud, -0.0, 1e-45][(i + j) % 4]))),
            WorldMatrix(std::array::from_fn(|i| std::array::from_fn(|j| (i * 4 + j) as f32 - 7.5))),
        ];
        for (group, m) in matrices.iter().enumerate() {
            let bytes = data::encode(m);
            let bits: Vec<String> = m.0.iter().flatten().map(|v| v.to_bits().to_string()).collect();
            println!("w {} {}", bits.join(" "), codec_hex(&bytes));
            codec_in_place(1, 16 + group, &bytes, &[0x80], codec_matrix);
        }
    }
    codec_planned(&rows);
}

/// Links saved with other fields: each plan as Reader::evolving gives it,
/// and the saved bytes of a row in that plan's order. A retired field is
/// written by its own shape's value.
fn codec_planned(rows: &[[Option<Entity>; 5]]) {
    use data::{Data, Shape, WireField};
    let links = data::fnv1a(b"exact.links");
    let retired: [(Shape, Vec<u8>); 5] = [
        (u8::shape(), data::encode(&0xa7u8)),
        (String::shape(), data::encode(&String::from("old"))),
        (<Option<u32>>::shape(), data::encode(&Some(5u32))),
        (Entity::shape(), data::encode(&Entity { index: 9, generation: 2 })),
        (<Vec<u16>>::shape(), data::encode(&vec![1u16, 2, 0xfffe])),
    ];
    // u32::MAX (as K reads it) marks a retired field: the index of its shape follows.
    let plans: Vec<Vec<(u32, usize)>> = vec![
        vec![(4, 0), (3, 0), (2, 0), (1, 0), (0, 0)],
        vec![(1, 0), (2, 0), (3, 0), (4, 0), (0, 0)],
        vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
        vec![(0, 0), (1, 0), (2, 0), (3, 0)],
        vec![(4, 0), (2, 0), (0, 0)],
        vec![],
        vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (7, 0)],
        vec![(5, 0), (0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
        vec![(0, 0), (0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
        vec![(u32::MAX, 0), (0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
        vec![(0, 0), (u32::MAX, 1), (1, 0), (2, 0), (3, 0), (4, 0)],
        vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (u32::MAX, 2)],
        vec![(u32::MAX, 3), (4, 0), (3, 0), (u32::MAX, 4), (2, 0), (1, 0), (0, 0)],
        vec![(u32::MAX, 4), (u32::MAX, 0)],
    ];
    for (group, plan) in plans.iter().enumerate() {
        let fields: Vec<WireField> = plan
            .iter()
            .map(|&(tag, i)| match tag {
                u32::MAX => WireField { tag: 0, skip: Some(retired[i].0.clone()) },
                _ => WireField { tag, skip: None },
            })
            .collect();
        let mut wire = data::Wire::default();
        wire.record_fields(links, &fields).expect("one plan for Links");
        let tags: Vec<String> = plan.iter().map(|p| p.0.to_string()).collect();
        let mut skips = data::Writer::new();
        for f in &fields {
            if let Some(s) = &f.skip {
                s.encode(&mut skips);
            }
        }
        let head = format!("{} {}", if tags.is_empty() { "-".into() } else { tags.join(",") }, codec_hex(skips.as_bytes()));
        for row in &rows[group % 4 * 4..group % 4 * 4 + 2] {
            let mut bytes = Vec::new();
            for &(tag, i) in plan {
                bytes.extend(match tag {
                    u32::MAX => retired[i].1.clone(),
                    t if t < 5 => data::encode(&row[t as usize]),
                    _ => data::encode(&row[0]),
                });
            }
            for input in codec_variants(&bytes, &[0xff]) {
                let mut r = data::Reader::evolving(&input, &wire);
                let result = codec_links(&mut r);
                println!("p {group} {head} {} {}", codec_hex(&input), codec_result(result, r.position()));
            }
        }
    }
}
