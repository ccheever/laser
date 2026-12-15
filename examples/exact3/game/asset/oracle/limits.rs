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
