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

// A shelf's find with each seed, past a grid's last frame and at both of
// the tall sheet's u32 overflows: [cols, frame u32, seed tag, array,
// code (0 none, 1 found, 3 multiply panic, 4 add panic), rect words], then
// the catalogue.
fn shelf_frames() {
    use exact_game_asset::{
        catalogue, record::{Cut, ReadSeed, Sampling}, Arrival, Cells, Entry, Kind, Place, Shelf, NAMED, START,
    };
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for cols in [1u32, 2] {
        let px: Vec<u8> = (0..16 * 16 * 4).map(|i| (i * 5) as u8).collect();
        let rec = record::write_picture([16, 16], Sampling::Nearest, 0, Cut::Grid { cols, rows: 2 }, &px);
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(&rec);
        let entry = Entry {
            handle: 9,
            digest: h.finish(),
            group: START,
            bytes: rec.len() as u32,
            kind: Kind::Picture,
            place: Place::Nearest,
            sampling: Sampling::Nearest,
            border: 0,
            layer: 0,
            origin: [0, 0],
            size: [16, 16],
            cells: Cells::Grid([cols, 2]),
            keepers: 0,
        };
        let cat = catalogue::write(16, [1, 0], &[entry], &[]);
        for seed in [None, Some(ReadSeed::FrameUnchecked), Some(ReadSeed::RectsUnchecked)] {
            let shelf = Shelf::default();
            if let Some(s) = seed {
                shelf.seed(s);
            }
            let mut a = Arrival::begin(&shelf, cat.clone(), u32::MAX).unwrap();
            a.record(entry.digest, rec.clone()).unwrap();
            while a.step(&mut |_, _, _| ()) == Ok(false) {}
            let tag = seed.map_or(0, |s| s as u8 + 1);
            for frame in [0, 3, 4, 7, 1 << 28, (1 << 29) - 1, 1 << 29, u32::MAX - 1, u32::MAX, NAMED | 1] {
                for array in [false, true] {
                    let r = catch_unwind(AssertUnwindSafe(|| match array {
                        false => shelf.find(9, frame).map(|f| f.rect),
                        true => shelf.placed(9, frame).map(|(_, _, [x, y, w, h])| exact_game_asset::Rect { name: 0, x, y, w, h, pivot: [0, 0] }),
                    }));
                    let (code, rect) = match &r {
                        Ok(None) => (0u8, [0u32; 8]),
                        Ok(Some(r)) => (1, [r.name as u32, (r.name >> 32) as u32, r.x, r.y, r.w, r.h, r.pivot[0] as u32, r.pivot[1] as u32]),
                        Err(p) => {
                            let text = p.downcast_ref::<&str>().copied().unwrap_or("");
                            (if text.contains("add") { 4 } else { 3 }, [0; 8])
                        }
                    };
                    let mut row = vec![cols as u8];
                    row.extend(frame.to_le_bytes());
                    row.extend([tag, array as u8, code]);
                    row.extend(rect.iter().flat_map(|w| w.to_le_bytes()));
                    row.extend(&cat);
                    send("shelfframe", &row);
                }
            }
        }
    }
}

// Round 3, the sampled campaign's survivors: the variants trailer's
// reserved bytes, seeded wrapping sizes, pictures whose public size a
// caller changed, rectangle lookups past an entry, a picture arrival's
// take and admission, and the owner seeds.
fn fourth_round() {
    use exact_game_asset::{
        catalogue, model_picture::EncodingSet, record::{Cut, ReadSeed, Sampling}, Arrival, Catalogue, Cells, Entry, Kind,
        Place, Shelf, Target, START,
    };
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let multi = multi_fixture();
    let trailer = multi.windows(5).position(|w| w == b"EXCV1").unwrap();
    for at in 5..8 {
        let mut b = multi.clone();
        b[trailer + at] = 1;
        let selected = Catalogue::select_encoding(&b, EncodingSet::ALL);
        send("variants", &[&[15, code(selected)][..], &(b.len() as u32).to_le_bytes(), &b].concat());
    }
    // Seeded headers: [tag, code, wire].
    let header = |w: u32, h: u32, indexed: u8| {
        let mut b = vec![b'E', b'X', b'A', b'R', 1, 2, 0, indexed];
        b.extend(w.to_le_bytes());
        b.extend(h.to_le_bytes());
        b.extend([0, 0, 0, 0]);
        b.extend(1u32.to_le_bytes());
        b.extend(1u32.to_le_bytes());
        b
    };
    for seed in [ReadSeed::WrappingSize, ReadSeed::DecodedSizeUnchecked, ReadSeed::LengthUnchecked] {
        for (w, h) in [
            ((1u32 << 31) - 1, (1u32 << 31) + 1), (1 << 31, 1 << 31), (u32::MAX, u32::MAX), (u32::MAX, 1 << 30),
            (1 << 31, (1 << 31) - 1), (65536, 16384), (3, 357913941), (1, 1),
        ] {
            for indexed in [0, 1] {
                let mut b = header(w, h, indexed);
                if indexed == 1 {
                    b.extend(1u32.to_le_bytes());
                    b.extend([1, 2, 3, 4]);
                }
                // A seeded read past its record is Rust's bounds panic, K's 840.
                let answer = catch_unwind(AssertUnwindSafe(|| code(record::picture_seeded(&b, seed)))).unwrap_or(21);
                send("seededwire", &[&[seed as u8 + 1, answer][..], &b].concat());
            }
        }
    }
    // A palette whose count word ends the record, unseeded and under each
    // seed: [tag, code, wire], tag 0 a normal read.
    for count in [0u32, 1, 2, 300] {
        for cut in [0usize, 1] {
            let mut b = header(1, 1, 1);
            b.extend(count.to_le_bytes());
            b.truncate(b.len() - cut);
            let answer = code(record::picture(&b));
            send("seededwire", &[&[0, answer][..], &b].concat());
            for seed in [
                ReadSeed::WrappingSize, ReadSeed::DecodedSizeUnchecked, ReadSeed::RectsUnchecked, ReadSeed::LengthUnchecked,
                ReadSeed::ChannelsUnchecked, ReadSeed::VersionUnchecked, ReadSeed::PaletteUnchecked, ReadSeed::IndexUnchecked,
            ] {
                let answer = catch_unwind(AssertUnwindSafe(|| code(record::picture_seeded(&b, seed)))).unwrap_or(21);
                send("seededwire", &[&[seed as u8 + 1, answer][..], &b].concat());
            }
        }
    }
    // Pictures resized through their public fields: [w, h, y, op, status,
    // n, out, wire]. Status 0 is success, 1 to 30 a refusal, 101 a bounds
    // panic, 102 copy_from_slice, 103 a zero chunk, 104 a multiply panic.
    let flat = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &[0; 16]);
    let many: Vec<u8> = (0u8..16).collect();
    let coded = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &many);
    let rich: Vec<u8> = (0u32..17 * 16).flat_map(|i| i.wrapping_mul(2654435761).to_le_bytes()).collect();
    let rows = record::write_picture([17, 16], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &rich);
    // Named rectangles give a picture data visits without a palette.
    let cuts = [exact_game_asset::Rect { name: 5, x: 0, y: 0, w: 2, h: 1, pivot: [1, 0] }];
    let named_coded = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Rects(&cuts), &many);
    let named_rows = record::write_picture([17, 16], Sampling::Nearest, 0, Cut::Rects(&cuts), &rich);
    // A palette larger than the picture's area, its one pixel the last colour.
    let mut wide_palette = header(1, 1, 1);
    wide_palette.extend(2u32.to_le_bytes());
    wide_palette.extend([1, 2, 3, 4, 5, 6, 7, 8, 1]);
    for wire in [flat, coded, rows, named_coded, named_rows, wide_palette] {
        // A width whose row is past u32 with no rows at all.
        for (w, h) in [(2, 2), (1, 2), (2, 1), (0, 2), (2, 0), (3, 1), (1, 4), (17, 16), (16, 17), (18, 16), (17, 15), (34, 8), (8, 34), (1 << 30, 0), (u32::MAX, 0)] {
            let mut p = record::picture(&wire).unwrap();
            p.width = w;
            p.height = h;
            let n_all = (w * h * 4) as usize;
            let mut ops = vec![(0u8, 0u32, n_all)];
            for y in [0, 1, h.saturating_sub(1)] {
                ops.push((1, y, (w as u64 * 4) as usize));
            }
            for (op, y, n) in ops {
                if n > 4096 {
                    continue;
                }
                let mut out = vec![0u8; n];
                let above = vec![7u8; if op == 1 { n } else { 0 }];
                let r = catch_unwind(AssertUnwindSafe(|| match op {
                    0 => p.pixels_into(&mut out),
                    _ => p.row_into(y, (y > 0).then_some(&above[..]), &mut out),
                }));
                let status = match &r {
                    Ok(Ok(())) => 0u8,
                    Ok(Err(e)) => code::<()>(Err(*e)),
                    Err(e) => {
                        let text = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                        if text.contains("copy_from_slice") {
                            102
                        } else if text.contains("chunk size") {
                            103
                        } else if text.contains("multiply") {
                            104
                        } else {
                            assert!(text.contains("out of range") || text.contains("index out of bounds"), "{text}");
                            101
                        }
                    }
                };
                let mut row = w.to_le_bytes().to_vec();
                row.extend(h.to_le_bytes());
                row.extend(y.to_le_bytes());
                row.extend([op, status]);
                row.extend((n as u32).to_le_bytes());
                row.extend(if status == 0 { out.clone() } else { vec![0; n] });
                row.extend(&wire);
                send("resized", &row);
            }
        }
    }
    // Lookups on caller-built rectangle entries past their own rectangles:
    // [first, count, mode, key, found, rect words, catalogue].
    let picture = |handle: u64, digest: u64, cells: Cells| Entry {
        handle,
        digest,
        group: START,
        bytes: 1,
        kind: Kind::Picture,
        place: Place::Own,
        sampling: Sampling::Nearest,
        border: 0,
        layer: u32::MAX,
        origin: [0, 0],
        size: [8, 8],
        cells,
        keepers: 1,
    };
    let rect = |name: u64, x: u32| exact_game_asset::Rect { name, x, y: 0, w: 4, h: 4, pivot: [2, 2] };
    let cat = catalogue::write(
        0,
        [0, 0],
        &[picture(1, 11, Cells::Rects { first: 0, count: 1 }), picture(2, 12, Cells::Rects { first: 1, count: 1 })],
        &[rect(0x1001, 0), rect(0x1002, 4)],
    );
    let c = Catalogue::read(&cat).unwrap();
    let base = c.entry(0).unwrap();
    for (first, count) in [(0u32, 1u32), (0, 2), (1, 1), (1, 2), (2, 1), (0, 3), (u32::MAX, 2)] {
        let mut e = base;
        e.cells = Cells::Rects { first, count };
        for (mode, key) in [(0u8, 0u64), (0, 1), (0, 2), (1, 0x1001), (1, 0x1002), (1, 0x1003), (2, (exact_game_asset::NAMED | 0x1002) as u64), (2, (exact_game_asset::NAMED | 0x1003) as u64)] {
            let r = match mode {
                0 => c.rect(&e, key as u32),
                1 => c.named(&e, key),
                _ => c.frame(&e, key as u32),
            };
            let words = r.map_or([0u32; 8], |r| [r.name as u32, (r.name >> 32) as u32, r.x, r.y, r.w, r.h, r.pivot[0] as u32, r.pivot[1] as u32]);
            let mut row = first.to_le_bytes().to_vec();
            row.extend(count.to_le_bytes());
            row.push(mode);
            row.extend(key.to_le_bytes());
            row.push(r.is_some() as u8);
            row.extend(words.iter().flat_map(|w| w.to_le_bytes()));
            row.extend(&cat);
            send("rectpast", &row);
        }
    }
    // A picture arrival: take_record before and after a record, its
    // staging and widest row, and records whose sampling or border differs
    // from the row: [mode, a, b, staging, widest, digest, catlen, cat, rec].
    let digest = |b: &[u8]| {
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(b);
        h.finish()
    };
    let big: Vec<u8> = (0..16 * 16 * 4).map(|i| (i * 3) as u8).collect();
    let small: Vec<u8> = (0..8 * 4 * 4).map(|i| (i * 7) as u8).collect();
    let rec_big = record::write_picture([16, 16], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &big);
    let rec_small = record::write_picture([8, 4], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &small);
    let entry = |handle: u64, rec: &[u8], size: [u32; 2], place: Place, sampling: Sampling, border: u32| Entry {
        handle,
        digest: digest(rec),
        group: START,
        bytes: rec.len() as u32,
        kind: Kind::Picture,
        place,
        sampling,
        border,
        layer: if place == Place::Own { u32::MAX } else { 0 },
        origin: [0, 0],
        size,
        cells: Cells::Grid([1, 1]),
        keepers: (place == Place::Own) as u32,
    };
    let packet = |mode: u8, a: u8, b: u8, staging: u32, widest: u32, d: u64, cat: &[u8], rec: &[u8]| {
        let mut row = vec![mode, a, b];
        row.extend(staging.to_le_bytes());
        row.extend(widest.to_le_bytes());
        row.extend(d.to_le_bytes());
        row.extend((cat.len() as u32).to_le_bytes());
        row.extend(cat);
        row.extend(rec);
        send("picturetake", &row);
    };
    let two = catalogue::write(
        16,
        [2, 0],
        &[
            entry(1, &rec_big, [16, 16], Place::Nearest, Sampling::Nearest, 0),
            Entry { layer: 1, ..entry(2, &rec_small, [8, 4], Place::Nearest, Sampling::Nearest, 0) },
        ],
        &[],
    );
    for bound in [u32::MAX, 64] {
        let shelf = Shelf::default();
        let mut a = Arrival::begin(&shelf, two.clone(), bound).unwrap();
        let before = a.take_record().is_none();
        a.record(digest(&rec_big), rec_big.clone()).unwrap();
        a.record(digest(&rec_small), rec_small.clone()).unwrap();
        // Every record given, none written yet.
        let after = a.take_record().is_none();
        // Rust's staging(): the largest picture or the bound; rows a pixel
        // wide each are as wide as the widest.
        let staging = (16 * 4 * 16u32).min(bound);
        let both = [&(rec_big.len() as u32).to_le_bytes()[..], &rec_big, &rec_small].concat();
        packet(0, before as u8, after as u8, staging, 16 * 4, digest(&rec_big), &two, &both);
    }
    let linear = record::write_picture([16, 16], Sampling::Linear, 0, Cut::Grid { cols: 1, rows: 1 }, &big);
    let bordered = record::write_picture([16, 16], Sampling::Nearest, 1, Cut::Grid { cols: 1, rows: 1 }, &big);
    for rec in [&rec_big, &linear, &bordered] {
        // The row states Nearest and no border; the record's digest is its own.
        let cat = catalogue::write(16, [1, 0], &[entry(1, rec, [16, 16], Place::Own, Sampling::Nearest, 0)], &[]);
        let shelf = Shelf::default();
        let mut a = Arrival::begin(&shelf, cat.clone(), u32::MAX).unwrap();
        let answer = code(a.record(digest(rec), rec.to_vec()).map_err(|e| e.0));
        packet(1, answer, 0, 0, 0, digest(rec), &cat, rec);
    }
    // Owners written for a picture kept twice, by shelf seed: [tag, count].
    let cat = catalogue::write(16, [1, 0], &[Entry { keepers: 2, ..entry(1, &rec_big, [16, 16], Place::Own, Sampling::Nearest, 0) }], &[]);
    for seed in [None, Some(ReadSeed::FirstOwnerOnly), Some(ReadSeed::OwnSkipped)] {
        let shelf = Shelf::default();
        if let Some(s) = seed {
            shelf.seed(s);
        }
        let mut a = Arrival::begin(&shelf, cat.clone(), u32::MAX).unwrap();
        shelf.keep(1, [16, 16]);
        shelf.keep(1, [16, 16]);
        a.record(digest(&rec_big), rec_big.clone()).unwrap();
        let mut names = std::collections::BTreeSet::new();
        while a.step(&mut |t, _, _| {
            if let Target::Own(n) = t {
                names.insert(n);
            }
        }) == Ok(false)
        {}
        send("owners", &[seed.map_or(0, |s| s as u8 + 1), names.len() as u8]);
    }
}

// Round 3: the picture writer with named rectangles. [w, h, sampling,
// border, rect count, panicked, pixel bytes, rect words, pixels, record].
fn rect_writer() {
    use exact_game_asset::{record::{Cut, Sampling}, Rect};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let r = |name: u64, x: u32, y: u32, w: u32, h: u32, px: i32, py: i32| Rect { name, x, y, w, h, pivot: [px, py] };
    let few: Vec<u8> = [1u8, 2, 3, 4, 5, 6, 7, 8].repeat(32);
    let rich: Vec<u8> = (0u32..17 * 16).flat_map(|i| i.wrapping_mul(2654435761).to_le_bytes()).collect();
    // Seven and nine rectangles: a rectangle count off by one word divides differently.
    let seven: Vec<Rect> = (0..7).map(|i| r(10 + i as u64, i, i, 1, 1, 0, 0)).collect();
    let nine: Vec<Rect> = (0..9).map(|i| r(20 + i as u64, i % 8, 0, 1, 2, 0, 1)).collect();
    let sets: [&[Rect]; 8] = [
        &[r(1, 0, 0, 8, 8, 4, 4)],
        &[r(1, 0, 0, 4, 8, 2, 4), r(2, 4, 0, 4, 8, 2, 4)],
        &[r(0x0102030405060708, 1, 2, 3, 4, -1, -2), r(9, 0, 0, 1, 1, 0, 0), r(u64::MAX, 7, 7, 1, 1, i32::MAX, i32::MIN)],
        &[r(1, 4, 0, 5, 8, 0, 0)],
        &[],
        &[r(1, 0, 0, 8, 8, 4, 4), r(1, 0, 0, 8, 8, 4, 4)],
        &seven,
        &nine,
    ];
    for (size, px) in [([8u32, 8u32], &few[..]), ([17, 16], &rich[..])] {
        for rects in sets {
            for (sampling, border) in [(Sampling::Nearest, 0u8), (Sampling::Linear, 0), (Sampling::Nearest, 1)] {
                let out = catch_unwind(AssertUnwindSafe(|| record::write_picture(size, sampling, border, Cut::Rects(rects), px)));
                let mut row = size[0].to_le_bytes().to_vec();
                row.extend(size[1].to_le_bytes());
                row.extend([sampling as u8, border, rects.len() as u8, out.is_err() as u8]);
                row.extend((px.len() as u32).to_le_bytes());
                for q in rects {
                    for w in [q.name as u32, (q.name >> 32) as u32, q.x, q.y, q.w, q.h, q.pivot[0] as u32, q.pivot[1] as u32] {
                        row.extend(w.to_le_bytes());
                    }
                }
                row.extend(px);
                row.extend(out.unwrap_or_default());
                send("writerects", &row);
            }
        }
    }
}
