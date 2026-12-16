use exact_game_asset::{
    catalogue, resolve, Arrival, AssetBundle, AssetFamily, Cells, Entry, Fact, Facts, Kind,
    Picture, Place, Rectangle, Sampling, Shelf, Sound, Target, KEPT, START,
};
use exact_game_core::{
    data::{encode, Hasher},
    Registration,
};
fn hash(b: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(b);
    h.finish()
}
fn state() {
    for owners in [0, 1, 2, 8] {
        let pixels = (0..16).map(|i| i * 7).collect::<Vec<_>>();
        let bytes = record::write_picture(
            [2; 2],
            Sampling::Nearest,
            0,
            record::Cut::Grid { cols: 2, rows: 1 },
            &pixels,
        );
        send("paint", &[&pixels[..], &bytes].concat());
        let digest = hash(&bytes);
        let entry = Entry {
            handle: 42,
            digest,
            group: START,
            bytes: bytes.len() as _,
            kind: Kind::Picture,
            place: if owners == 0 {
                Place::Nearest
            } else {
                Place::Own
            },
            sampling: Sampling::Nearest,
            border: 0,
            layer: if owners == 0 { 0 } else { u32::MAX },
            origin: [0; 2],
            size: [2; 2],
            cells: Cells::Grid([2, 1]),
            keepers: owners,
        };
        let cat = catalogue::write(2, [(owners == 0) as u32, 0], &[entry], &[]);
        let shelf = Shelf::default();
        let mut a = Arrival::begin(&shelf, cat.clone(), 1).unwrap();
        let mut row = vec![owners as u8];
        row.extend(a.missing().unwrap().to_le_bytes());
        row.extend(a.wanted().next().unwrap().to_le_bytes());
        for _ in 0..owners {
            shelf.keep(42, [2; 2]);
        }
        row.push(a.step(&mut |_, _, _| panic!()).unwrap() as u8);
        let (err, id) = a.record(digest, vec![]).unwrap_err();
        row.push(code::<()>(Err(err)));
        row.extend(id.to_le_bytes());
        a.record(digest, bytes.clone()).unwrap();
        let (err, id) = a.step(&mut |_, _, _| panic!()).unwrap_err();
        row.push(code::<()>(Err(err)));
        row.extend(id.to_le_bytes());
        let bound = 8 * owners.max(1);
        a.bound(bound);
        row.extend(bound.to_le_bytes());
        row.extend(a.visits.to_le_bytes());
        for _ in 0..2 {
            let done = a
                .step(&mut |t, r, b| {
                    row.push(match t {
                        Target::Own(n) => KEPT.iter().position(|x| *x == n).unwrap() as u8,
                        Target::Array(Sampling::Nearest, 0) => 255,
                        _ => unreachable!(),
                    });
                    for x in r {
                        row.extend(x.to_le_bytes())
                    }
                    row.extend(b);
                })
                .unwrap();
            row.extend([
                done as u8,
                shelf.ready() as u8,
                a.is_complete() as u8,
                shelf.find(42, 0).is_some() as u8,
                shelf.placed(42, 0).is_some() as u8,
            ]);
            row.extend(a.rows.to_le_bytes());
        }
        send("delivery", &[&row[..], &cat, &bytes].concat());
        if owners == 0 {
            let bundle = AssetBundle {
                families: vec![AssetFamily {
                    encoding: Encoding::Rgba8,
                    catalogue: cat,
                }],
                records: vec![(digest, bytes)],
            };
            let mut wire = bundle.encode().unwrap();
            for end in 0..=wire.len() {
                let b = &wire[..end];
                send("bundle", &[&[code(AssetBundle::decode(b))][..], b].concat());
            }
            for (at, val) in [
                (0, 0),
                (8, 0),
                (8, 2),
                (9, 4),
                (10, 255),
                (14, 0),
                (50, 0),
                (66, 1),
                (106, 0),
                (106, 255),
                (118, 255),
            ] {
                let mut altered = wire.clone();
                altered[at] = val;
                send(
                    "bundle",
                    &[&[code(AssetBundle::decode(&altered))][..], &altered].concat(),
                );
            }
            let mut duplicate = wire.clone();
            duplicate[106] = 2;
            duplicate.extend_from_slice(&wire[110..]);
            send(
                "bundle",
                &[&[code(AssetBundle::decode(&duplicate))][..], &duplicate].concat(),
            );
            let mut extra = wire.clone();
            extra.push(0);
            send(
                "bundle",
                &[&[code(AssetBundle::decode(&extra))][..], &extra].concat(),
            );
            *wire.last_mut().unwrap() ^= 1;
            send(
                "bundle",
                &[&[code(AssetBundle::decode(&wire))][..], &wire].concat(),
            );
        }
    }
    for (animated, bytes) in [
        (false, models::triangle()),
        (true, models::animated_triangle()),
    ] {
        let digest = hash(&bytes);
        let e = Entry {
            handle: 1,
            digest,
            group: START,
            bytes: bytes.len() as _,
            kind: Kind::Model,
            place: Place::Unplaced,
            sampling: Sampling::Nearest,
            border: 0,
            layer: 0,
            origin: [0; 2],
            size: [3, 3],
            cells: Cells::Grid([1, 1]),
            keepers: 0,
        };
        let cat = catalogue::write(1, [0, 0], &[e], &[]);
        let mut a = Arrival::models(&Shelf::default(), cat.clone(), START, 256).unwrap();
        assert!(a.take_record().is_none());
        if animated {
            a.animated_record(digest, bytes.clone())
        } else {
            a.record(digest, bytes.clone())
        }
        .unwrap();
        let (taken, buf) = a.take_record().unwrap();
        send(
            "transfer",
            &[
                &[animated as u8, a.is_complete() as u8][..],
                &taken.handle.to_le_bytes(),
                &a.visits.to_le_bytes(),
                &hash(&buf).to_le_bytes(),
                &cat,
                &bytes,
            ]
            .concat(),
        );
    }
}
fn tables() {
    let p = Picture::named("art/keeper.png");
    let s = Sound::named("sfx/thud.wav");
    let k = Fact {
        handle: p.0,
        asked: 1,
        frames: 8,
        ..Fact::default()
    };
    let t = Fact {
        handle: s.0,
        asked: 4,
        ticks: 9,
        ..Fact::default()
    };
    for rows in [
        vec![t, k],
        vec![k, t],
        vec![k, k],
        vec![Fact { width: 3, ..k }],
        vec![],
    ] {
        let len = rows.len();
        let mut row = vec![len as u8];
        for r in &rows {
            row.extend(encode(r))
        }
        let f = Facts::new(rows);
        let wire = encode(&f);
        let status = match resolve(f, &Registration::new()) {
            Ok(f) => {
                if len == 2 {
                    row.extend(f.frames(p).to_le_bytes());
                    row.extend(f.ticks(s).to_le_bytes());
                }
                0
            }
            Err(e) if format!("{e:?}").contains("E0800") => 800,
            Err(e) if format!("{e:?}").contains("E0801") => 801,
            Err(_) => unreachable!(),
        };
        send(
            "facts",
            &[&(status as u32).to_le_bytes()[..], &row, &wire].concat(),
        );
    }
    let source = include_str!(concat!(env!("RUST_TREE"), "/game/asset/tests/handles.rs"));
    for (i, line) in source.lines().enumerate().filter(|(_, line)| {
        line.contains(" = ")
            && line.contains("\"")
            && line.contains(": ")
            && line.trim_end().ends_with(';')
            && !line.contains("const ")
    }) {
        let name = line
            .trim()
            .trim_start_matches("pub ")
            .split(':')
            .next()
            .unwrap();
        let path = line.split('"').nth(1).unwrap();
        let kind = if line.contains("Picture") { 1 } else { 2 };
        let bits = if line.contains("frames") {
            3
        } else if line.contains("ticks") {
            4
        } else {
            0
        };
        let encoded = if kind == 1 {
            encode(&Picture::named(path))
        } else {
            encode(&Sound::named(path))
        };
        send(
            "decl",
            &[
                &[
                    kind,
                    line.contains("code ") as u8,
                    bits,
                    (i + 1) as u8,
                    name.len() as u8,
                ][..],
                &encoded,
                name.as_bytes(),
                path.as_bytes(),
            ]
            .concat(),
        );
    }
    for path in ["art/sign.png#board", "a#b#c", "é#音"] {
        let r = Rectangle::named(path);
        send(
            "rectangle",
            &[&r.frame().to_le_bytes()[..], &encode(&r), path.as_bytes()].concat(),
        );
    }
    use Refused::*;
    for e in [
        Short,
        Magic,
        Kind,
        Version,
        Field,
        Empty,
        Overflow,
        Length,
        Grid,
        Rect,
        Samples,
        Order,
        Place,
        Palette,
        Index,
        Digest,
        Unlike,
        Absent,
        Bound,
        UnsupportedEncoding,
    ] {
        send(
            "errors",
            &[&[e as u8][..], e.code().as_bytes(), e.fix().as_bytes()].concat(),
        );
    }
}
fn composition() {
    use exact_game_asset::{
        animation::AnimatedModel,
        skeleton::{compose, Matrix},
    };
    use exact_game_core::math::{Pose, Vec3};
    let m = models::animated_triangle();
    let model = AnimatedModel::read(&m).unwrap();
    for x in [
        -3.,
        0.,
        5.5,
        f32::from_bits(0x33800000),
        f32::from_bits(0x3f800001),
    ] {
        let mut p = Pose::IDENTITY;
        p.translation = Vec3::new(x, 2., 3.);
        p.scale = Vec3::new(4., 2., -1.);
        let mut world = [Matrix::IDENTITY];
        let mut palette = world;
        compose(model, &[p], &mut world, &mut palette).unwrap();
        let v = world[0].point(Vec3::new(2., 3., 4.));
        let floats = [x, v.x, v.y, v.z]
            .into_iter()
            .chain(world[0].0.into_iter().flatten())
            .chain(palette[0].0.into_iter().flatten());
        let bits = floats.flat_map(f32::to_le_bytes).collect::<Vec<_>>();
        send("compose", &[&bits[..], &m[424..536]].concat());
    }
    send("writer", &m);
}
fn schema<T: exact_game_core::data::SavedField>(kind: u8, value: T) {
    use exact_game_core::data::{Shape, Writer};
    let shape = T::shape();
    let mut w = Writer::new();
    shape.encode(&mut w);
    let Shape::Record(r) = shape else {
        unreachable!()
    };
    let mut row = vec![
        kind,
        T::INLINE as u8,
        w.as_bytes().len() as u8,
        r.fields.len() as u8,
    ];
    row.extend(w.as_bytes());
    for f in r.fields {
        row.push(f.name.len() as u8);
        row.extend(f.name.as_bytes());
    }
    let full=encode(&value);
    row.extend(&full);
    send("schema", &row);
    use exact_game_core::data::{Reader,DecodeError};
    let emit=|b:&[u8]| {
        let mut r=Reader::new(b);
        let (code,at)=match T::decode(&mut r){
            Ok(_)=>(0,0),
            Err(DecodeError::End{at})=>(1,at),
            Err(DecodeError::Invalid{at,..})=>(2,at),
            _=>unreachable!()
        };
        let mut s=Reader::new(b);
        assert_eq!(T::skip(&mut s).is_ok(),code==0);
        assert_eq!(r.position(),s.position());
        send("cursor",&[&[kind,code,r.position() as u8,at as u8][..],b].concat());
    };
    for end in 0..=full.len(){emit(&full[..end])}
    emit(&[full.as_slice(),&[7,8,9]].concat());
    if kind==8 {emit(&u32::MAX.to_le_bytes());emit(&[0;4]);}
}
fn schemas() {
    use exact_game_asset::Model;
    schema(1, Picture(123));
    schema(2, Sound(234));
    schema(3, Rectangle::named("a#b"));
    schema(5, Model(321));
    schema(7, Fact::default());
    schema(8, Facts::new(vec![Fact::default(); 2]));
    send("registration", &exact_game_asset::list().id.0.to_le_bytes());
}

include!(concat!(env!("S"), "/motion_counts.rs"));
fn examples() {
    let cases = hostile::cases();
    let mut wire = hostile::verdicts().to_le_bytes().to_vec();
    wire.extend((cases.len() as u32).to_le_bytes());
    for c in cases {
        wire.push(c.what as u8);
        wire.push(c.name.len() as u8);
        wire.extend((c.bytes.len() as u32).to_le_bytes());
        wire.extend(c.name.as_bytes());
        wire.extend(c.bytes);
    }
    send("verdicts", &wire);
    let geo = models::triangle();
    let motion = models::animated_triangle();
    let mut v = models::verdicts().to_le_bytes().to_vec();
    v.extend(&geo);
    v.extend(&motion);
    for (p, x) in [
        (8u32, u32::MAX),
        (148, 3),
        (164, 4),
        (172, 2),
        (176, 1),
        (196, 0),
        (40, f32::NAN.to_bits()),
        (60, 0),
        (256, 0),
        (248, 3),
        (312, 0),
    ] {
        v.extend(p.to_le_bytes());
        v.extend(x.to_le_bytes());
    }
    send("model_verdicts", &v);
    let indexed: Vec<_> = include_str!(concat!(
        env!("RUST_TREE"),
        "/game/clips/tests/fixtures/indexed.hex"
    ))
    .split_whitespace()
    .flat_map(|line| {
        (0..line.len())
            .step_by(2)
            .map(move |i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
    })
    .collect();
    let at = 40
        + u32::from_le_bytes(indexed[8..12].try_into().unwrap()) as usize
        + 64 * 56 * 2
        + 24
        + 8
        + 4;
    let mut cases = motion_counts::refusals().to_le_bytes().to_vec();
    cases.extend(&indexed);
    for count in [0x10000000u32, 0x20000002, u32::MAX] {
        let mut variant = indexed.clone();
        models::word(&mut variant, at, count);
        cases.extend(&variant);
    }
    send("motion_counts", &cases);
}
include!(concat!(env!("S"), "/harvest.rs"));
fn projections() {
    use exact_game_asset::model_picture::{self, EncodingSet, Mips};
    actual_arrival::emit();
    actual_kept::emit();
    let multi = multi_fixture();
    for mask in 0..16 {
        let mut set = EncodingSet::EMPTY;
        for enc in Encoding::PRIORITY {
            if mask & enc.bit() != 0 {
                set = set.with(enc);
            }
        }
        let selected = Catalogue::select_encoding(&multi, set);
        let status = code(selected.as_ref().map_err(|e| *e));
        send(
            "variants",
            &[
                &[mask, status][..],
                &(multi.len() as u32).to_le_bytes(),
                &multi,
                &selected.unwrap_or_default(),
            ]
            .concat(),
        );
    }
    for enc in Encoding::PRIORITY {
        for size in CLASSES {
            for srgb in [false, true] {
                let record =
                    model_picture::write_encoded(size, srgb, enc, &vec![0; enc.chain_bytes(size)])
                        .unwrap();
                let m = Mips::read(&record).unwrap();
                let mut row = record[..16].to_vec();
                row.extend(size.to_le_bytes());
                row.extend(m.levels().to_le_bytes());
                for i in 0..m.levels() {
                    let (side, bytes) = m.level(i).unwrap();
                    row.extend(side.to_le_bytes());
                    row.extend(
                        ((bytes.as_ptr() as usize - record.as_ptr() as usize) as u32).to_le_bytes(),
                    );
                    row.extend((bytes.len() as u32).to_le_bytes());
                }
                send("levels", &row);
            }
        }
    }
}

fn seeded() {
    use hostile::What;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for case in hostile::cases() {
        let Some(seed) = case.seed else { continue };
        let read = std::panic::catch_unwind(|| match case.what {
            What::Picture => record::picture_seeded(&case.bytes, seed).and_then(hostile::rows),
            What::Sound => record::sound_seeded(&case.bytes, seed).map(drop),
            What::Catalogue => Catalogue::read_seeded(&case.bytes, seed).map(drop),
        });
        let status = read.map(code).unwrap_or(21);
        send(
            "seeded",
            &[&[case.what as u8, seed as u8 + 1, status][..], &case.bytes].concat(),
        );
    }
    std::panic::set_hook(hook);
}

fn encodings() {
    use exact_game_asset::model_picture::{EncodingSet, Mips};
    for tag in 0..=255u8 {
        let got = Encoding::from_byte(tag);
        send("encoding", &[tag, got.map_or(255, |e| e as u8)]);
    }
    for mask in 0..16 {
        let mut set = EncodingSet::EMPTY;
        for (i, e) in Encoding::PRIORITY.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                set = set.with(e);
            }
        }
        for (i, e) in Encoding::PRIORITY.into_iter().enumerate() {
            send(
                "mask",
                &[
                    mask,
                    i as u8,
                    e as u8,
                    set.bits(),
                    set.contains(e) as u8,
                    set.union(EncodingSet::of(e)).bits(),
                ],
            );
        }
    }
    let wire = b"EXAR\x06\x02\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00";
    for end in 0..=wire.len() {
        let value = &wire[..end];
        send(
            "bad_mips",
            &[&[code(Mips::read(value))][..], value].concat(),
        );
    }
    for index in 0..wire.len() {
        let mut bad = *wire;
        bad[index] = 255;
        send("bad_mips", &[&[code(Mips::read(&bad))][..], &bad].concat());
    }
}

fn row_edges() {
    for wire in [hostile::paletted(), plain_picture(5, 3, 0)] {
        row_edges_of(wire);
    }
}
// A picture whose rows are differences: no palette, every byte distinct.
fn plain_picture(w: u32, h: u32, border: u8) -> Vec<u8> {
    let mut b = b"EXAR\x01\x02\x00\x00".to_vec();
    b.extend(w.to_le_bytes());
    b.extend(h.to_le_bytes());
    b.extend([0, border, 0, 0]);
    b.extend(1u32.to_le_bytes());
    b.extend(1u32.to_le_bytes());
    b.extend((0..w * h * 4).map(|i| (i * 37 + 11) as u8));
    b
}
fn row_edges_of(wire: Vec<u8>) {
    let view = record::picture(&wire).unwrap();
    let pitch = view.width as usize * 4;
    for y in [0, 1, view.height - 1, view.height, u32::MAX] {
        for prior in [None, Some(pitch - 1), Some(pitch), Some(pitch + 1)] {
            for len in [pitch - 1, pitch, pitch + 1] {
                let mut row = vec![0x5a; len];
                let above = prior.map(|n| vec![1; n]);
                let status = code(view.row_into(y, above.as_deref(), &mut row));
                send(
                    "row",
                    &[
                        &[status][..],
                        &y.to_le_bytes(),
                        &(prior.unwrap_or_default() as u32).to_le_bytes(),
                        &(len as u32).to_le_bytes(),
                        &row,
                        &wire,
                    ]
                    .concat(),
                );
            }
        }
    }
}

// Round 4. Catalogue rectangles inside a placed entry whose origin is not
// zero: [3, code, catalogue], read as the wire group reads one. Then the
// data visits a picture arrival counts, with and without a palette:
// [visits, digest, catalogue length, catalogue, record].
fn inside_and_visits() {
    let rect = |name: u64, x: u32, y: u32, w: u32, h: u32| exact_game_asset::Rect { name, x, y, w, h, pivot: [0, 0] };
    let placed = |origin: [u32; 2], first: u32, count: u32| Entry {
        handle: 1 + origin[0] as u64,
        digest: 9,
        group: START,
        bytes: 1,
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin,
        size: [4, 4],
        cells: Cells::Rects { first, count },
        keepers: 0,
    };
    for (origin, r) in [
        ([4, 0], rect(1, 4, 0, 4, 4)),
        ([4, 2], rect(1, 5, 3, 3, 3)),
        ([4, 4], rect(1, 4, 4, 4, 4)),
        ([2, 0], rect(1, 3, 0, 3, 4)),
        ([4, 0], rect(1, 5, 0, 4, 4)),
        ([4, 0], rect(1, 3, 0, 1, 1)),
        ([0, 4], rect(1, 0, 5, 4, 4)),
    ] {
        // The writer refuses what the reader would: write the rectangle at
        // the entry's origin, then set its words.
        let mut cat = catalogue::write(16, [1, 0], &[placed(origin, 0, 1)], &[rect(1, origin[0], origin[1], 4, 4)]);
        let at = cat.len() - 32;
        assert_eq!(&cat[at..at + 8], &1u64.to_le_bytes());
        for (i, v) in [r.x, r.y, r.w, r.h].into_iter().enumerate() {
            cat[at + 8 + i * 4..at + 12 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        send("inside", &[&[3, code(exact_game_asset::Catalogue::read(&cat))][..], &cat].concat());
    }
    let rich: Vec<u8> = (0u32..17 * 16).flat_map(|i| i.wrapping_mul(2654435761).to_le_bytes()).collect();
    let coded: Vec<u8> = (0u8..16).collect();
    for (size, bytes) in [
        ([2, 2], record::write_picture([2, 2], Sampling::Nearest, 0, record::Cut::Grid { cols: 1, rows: 1 }, &coded)),
        ([17, 16], record::write_picture([17, 16], Sampling::Nearest, 0, record::Cut::Grid { cols: 1, rows: 1 }, &rich)),
        ([3, 2], plain_picture(3, 2, 0)),
    ] {
        let digest = hash(&bytes);
        let e = Entry {
            handle: 42,
            digest,
            group: START,
            bytes: bytes.len() as _,
            kind: Kind::Picture,
            place: Place::Nearest,
            sampling: Sampling::Nearest,
            border: 0,
            layer: 0,
            origin: [0; 2],
            size,
            cells: Cells::Grid([1, 1]),
            keepers: 0,
        };
        let cat = catalogue::write(32, [1, 0], &[e], &[]);
        let mut a = Arrival::begin(&Shelf::default(), cat.clone(), 1).unwrap();
        a.record(digest, bytes.clone()).unwrap();
        let mut row = a.visits.to_le_bytes().to_vec();
        row.extend(digest.to_le_bytes());
        row.extend((cat.len() as u32).to_le_bytes());
        row.extend(&cat);
        row.extend(&bytes);
        send("visits", &row);
    }
    // A sound shorter than its header states exists only under LengthUnchecked:
    // [tag, code, empty, frames, wire], tag 0 a normal read.
    for (channels, n, body) in [(1u8, 1u32, 0usize), (2, 2, 0), (1, 1, 2), (2, 4, 2), (1, 3, 4)] {
        let mut b = b"EXAR\x02\x02".to_vec();
        b.extend([channels, 0]);
        b.extend(22050u32.to_le_bytes());
        b.extend(n.to_le_bytes());
        b.extend(vec![7; body]);
        for (tag, s) in [(0u8, None), (record::ReadSeed::LengthUnchecked as u8 + 1, Some(record::ReadSeed::LengthUnchecked))] {
            let r = match s {
                None => record::sound(&b),
                Some(s) => record::sound_seeded(&b, s),
            };
            let (empty, frames) = r.as_ref().map_or((2, 0), |r| (r.is_empty() as u8, r.frames()));
            send("emptysound", &[&[tag, code(r), empty][..], &frames.to_le_bytes(), &b].concat());
        }
    }
}
