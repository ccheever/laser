// Mutate every structural byte and combine competing faults. Each expected
// status comes from the unmodified reader, including which refusal wins.
fn refusal_grid(kind: u8, base: Vec<u8>, prefix: usize) {
    use exact_game_asset::{animation::AnimatedModel, model::ModelRecord};
    assert!(base.len() <= 4096);
    let mut mutations = vec![];
    for i in 0..prefix.min(base.len()) {
        for value in [0, 1, 2, 255] {
            if base[i] != value {
                mutations.push((i, value, i, value));
            }
        }
        if i > 5 {
            mutations.push((4, 255, i, 255));
        }
        if i > 9 {
            mutations.push((8, 0, i, 255));
        }
    }
    for page in mutations.chunks(64) {
        let mut packet = vec![kind, page.len() as u8];
        for &(i, x, j, y) in page {
            let mut bytes = base.clone();
            bytes[i] = x;
            bytes[j] = y;
            let b = &bytes[..];
            let status = match kind {
                1 => code(record::picture(b)),
                2 => code(record::sound(b)),
                3 => code(Catalogue::read(b)),
                4 => code(ModelRecord::read(b)),
                5 => code(AnimatedModel::read(b)),
                _ => unreachable!(),
            };
            packet.extend((i as u32).to_le_bytes());
            packet.push(x);
            packet.extend((j as u32).to_le_bytes());
            packet.extend([y, status]);
        }
        packet.extend_from_slice(&base);
        send("refusals", &packet);
    }
}
fn limits() {
    refusal_grid(1, hostile::grid(), 28);
    refusal_grid(1, hostile::named(), 100);
    refusal_grid(1, hostile::paletted(), 80);
    refusal_grid(2, hostile::stereo(), 16);
    refusal_grid(3, hostile::catalogue(), 512);
    refusal_grid(4, models::triangle(), 512);
    refusal_grid(5, models::animated_triangle(), 4096);
    for stride in [0u32, 1, 2, 4, 6, 13, 24, 32, 64, u32::MAX] {
        for base in [0u32, 16, 28, u32::MAX] {
            let max = u64::from((u32::MAX - base) / stride.max(1));
            for n in [
                0u64,
                1,
                max.saturating_sub(1),
                max,
                max + 1,
                u32::MAX as u64 + 1,
                u64::MAX,
            ] {
                let mut row = n.to_le_bytes().to_vec();
                row.extend(stride.to_le_bytes());
                row.extend(base.to_le_bytes());
                let size = n
                    .checked_mul(stride as u64)
                    .and_then(|n| n.checked_add(base as u64))
                    .and_then(|n| u32::try_from(n).ok());
                row.push(if stride == 0 {
                    4
                } else if size.is_none() {
                    6
                } else {
                    0
                });
                row.extend(size.unwrap_or_default().to_le_bytes());
                send("limit", &row);
            }
        }
    }
}

// Audit boundaries. Mutate valid records so only the intended check decides.
fn audit_edges() {
    use exact_game_asset::{
        animation::AnimatedModel, model::ModelRecord, model_picture::EncodingSet,
    };
    let entry = Entry {
        handle: 1,
        digest: 0,
        group: 0,
        bytes: 1,
        kind: Kind::Picture,
        place: Place::Own,
        sampling: Sampling::Nearest,
        border: 0,
        layer: u32::MAX,
        origin: [0, 0],
        size: [16384, 16384],
        cells: Cells::Grid([1, 1]),
        keepers: 8,
    };
    let mut wire = catalogue::write(1, [0; 2], &[entry], &[]);
    for (width, height) in [
        (16384, 16383),
        (16384, 16384),
        (16384, 16385),
        (1, 1 << 28),
        (1, (1 << 28) + 1),
    ] {
        models::word(&mut wire, 76, width);
        models::word(&mut wire, 80, height);
        check_bytes(3, &wire);
    }
    models::word(&mut wire, 80, 1);
    for keep in [0, 1, 7, 8, 9, 255] {
        wire[61] = keep;
        check_bytes(3, &wire);
    }

    let colours: Vec<_> = (0u32..256).flat_map(u32::to_le_bytes).collect();
    let mut indexed = record::write_picture(
        [256, 1],
        Sampling::Nearest,
        0,
        record::Cut::Grid { cols: 1, rows: 1 },
        &colours,
    );
    for count in [256, 257, 0, 255] {
        models::word(&mut indexed, 28, count);
        check_bytes(1, &indexed);
    }
    let mut multi = multi_fixture();
    let trailer = multi.windows(5).position(|w| w == b"EXCV1").unwrap();
    let at = trailer + 12;
    multi.copy_within(at..at + 24, at + 24);
    let selected = Catalogue::select_encoding(&multi, EncodingSet::ALL);
    let answer = code(selected);
    assert_eq!(answer, 12);
    send(
        "variants",
        &[
            &[15, answer][..],
            &(multi.len() as u32).to_le_bytes(),
            &multi,
        ]
        .concat(),
    );

    for address in [0, 1, 2, 3, 4, 7, 10, 11, 12] {
        let mut b = models::triangle();
        models::word(&mut b, 260, address);
        let r = ModelRecord::read(&b);
        assert_eq!(r.is_ok(), matches!(address, 0 | 1 | 2 | 4 | 10));
        send("model", &[&[code(r)][..], &b].concat());
    }
    let mut anim = models::animated_triangle();
    models::word(&mut anim, 24, 3);
    models::word(&mut anim, 540, 0);
    anim.splice(544..544, [0; 60]);
    for i in 0..3 {
        models::word(&mut anim, 548 + i * 20, 1.0f32.to_bits());
    }
    for (a, b) in [
        (1.0f32, 0.0f32),
        (0.9999, 0.0),
        (0.9999001, 0.0),
        (0.75, 0.0),
        (0.5, 0.5),
        (0.5, 0.5000999),
        (0.5, 0.5001),
        (0.5, 0.75),
    ] {
        models::word(&mut anim, 548, a.to_bits());
        models::word(&mut anim, 552, b.to_bits());
        let r = AnimatedModel::read(&anim);
        assert_eq!(r.is_ok(), ((a + b) - 1.0).abs() <= 0.0001);
        send("motion", &[&[code(r)][..], &anim].concat());
    }
}

fn second_audit() {
    use exact_game_asset::{animation::*, model::ModelRecord};
    check_bytes(1, b"EXAR\x01\x02");
    check_bytes(1, &[b"EXAR\x01\x02".as_slice(), &[0; 21]].concat());
    check_bytes(2, b"EXAR\x02\x02");
    check_bytes(2, &[b"EXAR\x02\x02".as_slice(), &[0; 9]].concat());
    let e = Entry {
        handle: 1,
        digest: 0,
        group: 0,
        bytes: 8_000_000,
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
    let mut cat = catalogue::write(0, [0; 2], &[e], &[]);
    for (parts, materials) in [(256, 65535), (257, 1), (1, 65536), (0, 1), (1, 0), (1, 1)] {
        models::word(&mut cat, 84, parts);
        models::word(&mut cat, 88, materials);
        assert_eq!(
            Catalogue::read(&cat).is_ok(),
            (1..=256).contains(&parts) && (1..=65535).contains(&materials)
        );
        check_bytes(3, &cat);
    }
    let mut b = models::triangle();
    models::word(&mut b, 252, 1);
    for occ in [-0.5f32, -f32::MIN_POSITIVE, -0., 0., 1., 1.0000001] {
        models::word(&mut b, 300, occ.to_bits());
        let r = ModelRecord::read(&b);
        assert_eq!(r.is_ok(), (0.0..=1.0).contains(&occ));
        send("model", &[&[code(r)][..], &b].concat());
    }
    let anim = models::animated_triangle();
    let m = AnimatedModel::read(&anim).unwrap();
    let key = CurveKey {
        tick: 0,
        interpolation: 1,
        value: [0.; 4],
        out: [0.; 4],
        into: [0.; 4],
    };
    let mut b = write(
        &models::triangle(),
        Motion {
            nodes: &[m.node(0).unwrap()],
            joints: &[m.joint(0).unwrap()],
            clips: &[Animation {
                name: "a",
                length: 1,
                curves: &[vec![key], vec![], vec![]],
            }],
            bindings: &[m.binding(0).unwrap()],
            weights: &[],
        },
    )
    .unwrap();
    let base = b.len() - 5 - 56;
    for (interp, tangent) in [(1, 1f32), (1, 0.), (0, 1.), (0, 0.), (2, 1.), (3, 0.)] {
        models::word(&mut b, base + 4, interp);
        models::word(&mut b, base + 24, tangent.to_bits());
        let r = AnimatedModel::read(&b);
        assert_eq!(r.is_ok(), interp == 2 || (interp < 2 && tangent == 0.));
        send("motion", &[&[code(r)][..], &b].concat());
    }
}

// Facts lookups on decoded tables, sorted and not. Decoding keeps the rows'
// order (resolve refuses an unsorted table later), so a lookup on such a table
// answers by the exact probe order of Rust's binary search.
fn fact_probes() {
    use exact_game_asset::{Fact, Facts, Picture, Sound};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut seed = 0x5eed_u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed >> 11
    };
    let one = |f: Fact| exact_game_core::data::encode(&Facts::new(vec![f]));
    let empty = exact_game_core::data::encode(&Facts::new(vec![]));
    let stride = one(Fact::default()).len() - empty.len();
    for case in 0..96u64 {
        let n = (case % 12) as usize;
        let rows: Vec<Fact> = (0..n)
            .map(|_| {
                let zero = next() % 2 == 0;
                let handle = 16 * (1 + next() % 7);
                let asked = [0, 1, 2, 4, 7, 8, 9, 15, 255][(next() % 9) as usize];
                let mut v = || if zero && next() % 4 != 0 { 0 } else { next() as u32 };
                Fact { handle, asked, frames: v(), width: v(), height: v(), ticks: v() }
            })
            .collect();
        let mut sorted = rows.clone();
        if case % 3 == 0 {
            sorted.sort_by_key(|f| f.handle);
        }
        // The header of an n-row table, then each row as a one-row table holds it.
        let mut wire = exact_game_core::data::encode(&Facts::new(sorted.clone()));
        wire.truncate(wire.len() - n * stride);
        for f in &sorted {
            wire.extend_from_slice(&one(*f)[empty.len()..]);
        }
        let facts: Facts = exact_game_core::data::decode(&wire).unwrap();
        assert_eq!(facts.rows(), &sorted[..]);
        // What resolve answers: 0, or 800 or 801 and the handle it names.
        let reg = exact_game_asset::register(exact_game_core::Registration::new());
        let resolved = format!("{:?}", exact_game_asset::resolve(facts.clone(), &reg).map(|_| ()));
        let refused = ["E0800", "E0801"].iter().position(|c| resolved.contains(c)).map_or(0, |i| i + 1);
        let named: u64 = resolved.split("Unsigned(").nth(1).map_or(0, |t| t.split(')').next().unwrap().parse().unwrap());
        let mut packet = vec![n as u8, refused as u8];
        packet.extend(named.to_le_bytes());
        for f in &sorted {
            for w in [f.handle, f.asked.into(), f.frames.into(), f.width.into(), f.height.into(), f.ticks.into()] {
                packet.extend(w.to_le_bytes());
            }
        }
        for id in (0..9).map(|i| i * 16 + 8 * (case % 4 / 3)) {
            for bit in [1u8, 2, 4] {
                let got = catch_unwind(AssertUnwindSafe(|| match bit {
                    1 => [facts.frames(Picture(id)), 0],
                    2 => facts.size(Picture(id)),
                    _ => [facts.ticks(Sound(id)), 0],
                }));
                packet.extend(id.to_le_bytes());
                packet.extend([bit, got.is_err() as u8]);
                let [a, b] = got.unwrap_or([0, 0]);
                packet.extend(a.to_le_bytes());
                packet.extend(b.to_le_bytes());
            }
        }
        send("probe", &packet);
    }
    std::panic::set_hook(hook);
}

// Bundle encode and decode on families and records the Rust tests do not
// combine: an encoding named twice, a model-picture row whose encoding
// differs from its family's, and record sections at their smallest.
fn bundle_edges() {
    use exact_game_asset::{
        model_picture::Encoding, AssetBundle, AssetFamily, Cells, Entry, Kind, Place,
    };
    let hash = |b: &[u8]| {
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(b);
        h.finish()
    };
    let rec = b"a small record".to_vec();
    let mp = |enc: Encoding, digest: u64, bytes: u32| Entry {
        handle: 1,
        digest,
        group: 1,
        bytes,
        kind: Kind::ModelPicture,
        place: Place::Unplaced,
        sampling: Sampling::Linear,
        border: 1,
        layer: 0,
        origin: [0, 0],
        size: [256, 256],
        cells: Cells::Grid([9, 1]),
        keepers: enc as u32,
    };
    let pic = Entry {
        handle: 2,
        digest: hash(&rec),
        group: 1,
        bytes: rec.len() as u32,
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [1, 1],
        cells: Cells::Grid([1, 1]),
        keepers: 0,
    };
    let empty_cat = catalogue::write(0, [0, 0], &[], &[]);
    let pic_cat = catalogue::write(1, [1, 0], &[pic], &[]);
    let encs = [Encoding::Rgba8, Encoding::Astc4x4, Encoding::Astc8x8, Encoding::Bc7];
    let mut cats = vec![empty_cat.clone(), pic_cat.clone()];
    for e in encs {
        let bytes = (16 + e.chain_bytes(256)) as u32;
        cats.push(catalogue::write(0, [0, 0], &[mp(e, hash(&rec), bytes)], &[]));
    }
    let records = [vec![], vec![(hash(&rec), rec.clone())], vec![(hash(b""), vec![])],
        vec![(hash(b""), vec![]), (hash(&rec), rec.clone())]];
    let mut cases = vec![];
    for (i, fam) in [
        vec![(0, 0)], vec![(0, 0), (0, 0)], vec![(1, 0), (2, 1)], vec![(3, 0)], vec![(3, 1)], vec![(4, 2)],
        vec![(5, 3)], vec![(5, 0)], vec![(2, 1)], vec![(2, 0)], vec![(1, 0), (1, 1)], vec![(0, 3), (0, 3)],
        vec![(1, 2), (0, 2)], vec![(0, 0), (1, 1), (0, 2), (0, 3)],
    ]
    .into_iter()
    .enumerate()
    {
        for r in &records[..if i % 2 == 0 { 4 } else { 2 }] {
            let families: Vec<AssetFamily> = fam
                .iter()
                .map(|&(c, e)| AssetFamily { encoding: encs[e], catalogue: cats[c].clone() })
                .collect();
            cases.push(AssetBundle { families, records: r.clone() });
        }
    }
    for b in &cases {
        let out = b.encode();
        let mut packet = vec![1, code(out.clone()), b.families.len() as u8, b.records.len() as u8];
        for f in &b.families {
            packet.push(f.encoding as u8);
            packet.extend((f.catalogue.len() as u32).to_le_bytes());
            packet.extend(&f.catalogue);
        }
        for (d, r) in &b.records {
            packet.extend(d.to_le_bytes());
            packet.extend((r.len() as u32).to_le_bytes());
            packet.extend(r);
        }
        packet.extend(out.unwrap_or_default());
        send("bundles", &packet);
    }
    // The same layouts written directly, so that the decoder meets them too.
    for b in &cases {
        let mut wire = exact_game_asset::ASSET_BUNDLE_MAGIC.to_vec();
        wire.push(b.families.len() as u8);
        for f in &b.families {
            wire.push(f.encoding as u8);
            wire.extend((f.catalogue.len() as u32).to_le_bytes());
            wire.extend(&f.catalogue);
        }
        let mut recs = b.records.clone();
        recs.sort_by_key(|x| x.0);
        for extra in [0usize, 1] {
            let mut w = wire.clone();
            w.extend((recs.len() as u32 + extra as u32).to_le_bytes());
            for (d, r) in &recs {
                w.extend(d.to_le_bytes());
                w.extend((r.len() as u32).to_le_bytes());
                w.extend(r);
            }
            // One more declared record than there are 12-byte headers left.
            if extra == 1 {
                w.extend([0; 11]);
            }
            send("bundles", &[&[0, code(AssetBundle::decode(&w))][..], &w].concat());
        }
    }
}

// Model arrivals with picture dependencies: each material slot naming a
// colour (sRGB) or a data picture, a picture whose record differs from its
// row, and two pictures whose take order follows their rows.
fn model_arrivals() {
    use exact_game_asset::{
        model::{write, ModelRecord},
        model_picture::{write_encoded, Encoding},
        Arrival, Cells, Entry, Kind, Place, Shelf, START,
    };
    let hash = |b: &[u8]| {
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(b);
        h.finish()
    };
    let triangle = models::triangle();
    let r = ModelRecord::read(&triangle).unwrap();
    let mips = |srgb: bool, enc: Encoding| write_encoded(256, srgb, enc, &vec![7u8; enc.chain_bytes(256)]).unwrap();
    let row = |handle: u64, bytes: &[u8], srgb: bool, enc: Encoding| Entry {
        handle,
        digest: hash(bytes),
        group: 99,
        bytes: bytes.len() as u32,
        kind: Kind::ModelPicture,
        place: Place::Unplaced,
        sampling: Sampling::Linear,
        border: srgb as u32,
        layer: 0,
        origin: [0; 2],
        size: [256; 2],
        cells: Cells::Grid([9, 1]),
        keepers: enc as u32,
    };
    // (slots naming picture 0 and picture 1, row sRGB flags, record sRGB
    // flags, row and record encodings of picture 0, picture handles)
    let mut cases = vec![];
    for slot in 0..5usize {
        for srgb in [false, true] {
            cases.push((vec![(slot, 0usize)], [srgb, false], [srgb, false], Encoding::Astc8x8, Encoding::Astc8x8, [10u64, 11]));
        }
    }
    // Equal chain lengths: only the encoding differs.
    cases.push((vec![(0, 0)], [true, false], [true, false], Encoding::Bc7, Encoding::Astc4x4, [10, 11]));
    cases.push((vec![(0, 0)], [true, false], [false, false], Encoding::Astc8x8, Encoding::Astc8x8, [10, 11]));
    cases.push((vec![(1, 0)], [false, false], [true, false], Encoding::Astc8x8, Encoding::Astc8x8, [10, 11]));
    for handles in [[10, 11], [11, 10]] {
        cases.push((vec![(0, 0), (1, 1)], [true, false], [true, false], Encoding::Astc8x8, Encoding::Astc8x8, handles));
        cases.push((vec![(3, 0), (4, 1)], [true, false], [true, false], Encoding::Astc8x8, Encoding::Astc8x8, handles));
    }
    for (slots, row_srgb, rec_srgb, row_enc, rec_enc, handles) in cases {
        let used = slots.iter().map(|s| s.1).max().unwrap() + 1;
        let mut material = r.material(0).unwrap();
        for (slot, pic) in &slots {
            material.pictures[*slot] = [*pic as u32, 0];
        }
        let model = write(r.vertices(), &[0, 1, 2], &[r.part(0).unwrap()], &[material], &[r.node(0).unwrap()], &handles[..used]).unwrap();
        let n = ModelRecord::read(&model).unwrap().counts();
        let mrow = Entry {
            handle: 1,
            digest: hash(&model),
            group: START,
            bytes: model.len() as u32,
            kind: Kind::Model,
            place: Place::Unplaced,
            sampling: Sampling::Nearest,
            border: 0,
            layer: 0,
            origin: [0; 2],
            size: [n[0], n[1]],
            cells: Cells::Grid([n[2], n[3]]),
            keepers: 0,
        };
        let records: Vec<Vec<u8>> = (0..used).map(|i| mips(rec_srgb[i], if i == 0 { rec_enc } else { Encoding::Astc8x8 })).collect();
        let mut entries = vec![mrow];
        for i in 0..used {
            entries.push(row(handles[i], &records[i], row_srgb[i], if i == 0 { row_enc } else { Encoding::Astc8x8 }));
        }
        entries.sort_by_key(|e| e.handle);
        let cat = catalogue::write(256, [0; 2], &entries, &[]);
        // Pictures are delivered only where the model admits and the case is
        // about them; the slot cases are decided when the model arrives.
        let deliver = if slots.len() == 2 || row_srgb != rec_srgb || row_enc != rec_enc { used } else { 0 };
        for animated in [false, true] {
            if deliver > 0 && animated {
                continue;
            }
            let mut a = Arrival::models(&Shelf::default(), cat.clone(), START, 256).unwrap();
            let mut packet = (cat.len() as u32).to_le_bytes().to_vec();
            packet.extend(&cat);
            packet.extend(START.to_le_bytes());
            let deliveries: Vec<&Vec<u8>> = std::iter::once(&model).chain(records.iter().take(deliver)).collect();
            packet.push(deliveries.len() as u8);
            for bytes in deliveries {
                let got = if animated { a.animated_record(hash(bytes), bytes.clone()) } else { a.record(hash(bytes), bytes.clone()) };
                packet.push(animated as u8);
                packet.extend((bytes.len() as u32).to_le_bytes());
                packet.extend(bytes);
                packet.push(got.map_or_else(|(e, _)| code::<()>(Err(e)), |_| 0));
                packet.extend(got.err().map_or(0, |(_, h)| h).to_le_bytes());
            }
            let mut taken = vec![];
            while let Some((e, _)) = a.take_record() {
                taken.push(e.handle);
            }
            packet.push(taken.len() as u8);
            for h in taken {
                packet.extend(h.to_le_bytes());
            }
            send("models", &packet);
        }
    }
}

// Round 3: edges the exhaustive kmutate run of record.lsrk left alive.
fn third_audit() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    // Lengths around the six-byte prefix, with each prefix fault.
    for tag in 1u8..=2 {
        for len in 0..=30 {
            for fault in 0..4 {
                let mut b = vec![0u8; len];
                let head = [b'E', b'X', b'A', b'R', tag, 2];
                let n = len.min(6);
                b[..n].copy_from_slice(&head[..n]);
                match fault {
                    1 if len > 0 => b[0] = b'X',
                    2 if len > 4 => b[4] = 9,
                    3 if len > 5 => b[5] = 1,
                    _ => (),
                }
                check_bytes(tag, &b);
            }
        }
    }
    // Picture headers: sizes, grid borders, palette lengths, rectangles.
    let header = |w: u32, h: u32, form: u8, border: u8, indexed: u8, a: u32, rows: u32| {
        let mut b = vec![b'E', b'X', b'A', b'R', 1, 2, 0, indexed];
        b.extend(w.to_le_bytes());
        b.extend(h.to_le_bytes());
        b.extend([form, border, 0, 0]);
        b.extend(a.to_le_bytes());
        b.extend(rows.to_le_bytes());
        b
    };
    let body = |b: &mut Vec<u8>, n: u64| b.extend((0..n).map(|i| (i % 251) as u8));
    for (w, h) in [(3, 357913941), (32768, 32768), (1, 1073741823), (1, 1073741824), (65536, 16384), (1 << 31, 1 << 31)] {
        for indexed in [0, 1] {
            let mut b = header(w, h, 0, 0, indexed, 1, 1);
            if indexed == 1 {
                b.extend(1u32.to_le_bytes());
                b.extend([1, 2, 3, 4]);
            }
            check_bytes(1, &b);
        }
    }
    for border in 0u8..=3 {
        for cell in 1u32..=8 {
            for (a, rows) in [(2, 1), (1, 2), (2, 2)] {
                let (w, h) = (cell * a, cell * rows);
                let mut b = header(w, h, 0, border, 0, a, rows);
                body(&mut b, u64::from(w * h * 4));
                check_bytes(1, &b);
            }
        }
    }
    for len in 28..=40 {
        let mut b = header(1, 1, 0, 0, 1, 1, 1);
        b.extend(1u32.to_le_bytes());
        b.extend([9, 8, 7, 6, 0]);
        b.resize(len, 0);
        check_bytes(1, &b);
    }
    for count in [0u32, 1, 2, 256, 257] {
        let mut b = header(2, 1, 0, 0, 1, 1, 1);
        b.extend(count.to_le_bytes());
        body(&mut b, u64::from(count.min(300)) * 4);
        b.extend([0, 1]);
        check_bytes(1, &b);
    }
    // One named rectangle near each edge of a 6x5 picture.
    for (x, y, rw, rh) in [
        (0, 0, 6, 5), (1, 0, 5, 5), (1, 0, 6, 5), (0, 1, 6, 4), (0, 1, 6, 5), (5, 4, 1, 1), (6, 0, 1, 1),
        (0, 5, 1, 1), (0, 0, 0, 1), (0, 0, 1, 0), (u32::MAX, 0, 2, 1), (0, u32::MAX, 1, 2), (2, 2, u32::MAX, 1),
    ] {
        let mut b = header(6, 5, 1, 0, 0, 1, 0);
        b.extend(7u64.to_le_bytes());
        for v in [x, y, rw, rh, 0, 0] {
            b.extend(v.to_le_bytes());
        }
        body(&mut b, 6 * 5 * 4);
        check_bytes(1, &b);
    }
    // Sound headers: channels, packing, counts and lengths.
    for channels in 0u8..=3 {
        for packed in 0u8..=2 {
            for (rate, n, extra) in [(48000u32, 4u32, 0i32), (0, 4, 0), (1, 0, 0), (1, 3, 0), (1, 4, 2), (1, 4, -2), (1, 1, 0)] {
                let mut b = vec![b'E', b'X', b'A', b'R', 2, 2, channels, packed];
                b.extend(rate.to_le_bytes());
                b.extend(n.to_le_bytes());
                let len = (n as i32 * 2 + extra).max(0) as u64;
                body(&mut b, len);
                check_bytes(2, &b);
            }
        }
    }
    // The sound writers: what each writes, or that it panics.
    for channels in 0u8..=3 {
        for rate in [0u32, 1, 48000] {
            for samples in [&[][..], &[7i16][..], &[1, -2][..], &[3, -4, 5][..], &[i16::MIN, i16::MAX, 0, -1][..]] {
                for packed in [false, true] {
                    let out = catch_unwind(AssertUnwindSafe(|| match packed {
                        false => record::write_sound(rate, channels, samples),
                        true => record::write_packed_sound(rate, channels, samples),
                    }));
                    let mut row = rate.to_le_bytes().to_vec();
                    row.extend([channels, packed as u8, out.is_err() as u8, samples.len() as u8]);
                    row.extend(samples.iter().flat_map(|v| v.to_le_bytes()));
                    row.extend(out.unwrap_or_default());
                    send("soundwrite", &row);
                }
            }
        }
    }
}
