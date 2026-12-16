use exact_vector::record::{Dynamic, Row};
include!("output.rs");
include!(env!("CASES"));
fn capture(b: &[u8]) -> Result<(), &'static str> {
    let result = exact_vector::record::decode_runtime(b);
    let mut answer = Vec::new();
    match result {
        Ok(ref r) => {
            answer.push(0);
            answer.extend(encode(r));
        }
        Err(msg) => answer.push(ERRORS.iter().position(|e| *e == msg).unwrap() as u8),
    }
    emit("wire", b, &answer);
    result.map(drop)
}
fn main() {
    let guards = ["nonFinite", "invalidParent", "invalidRow", "budgetExceeded", "minDashPeriod", "maxComputedDashes"];
    let check = |bytes: &[u8]| {
        let present = std::str::from_utf8(bytes)
            .is_ok_and(|s| guards.iter().all(|g| s.contains(g)));
        emit("swift", bytes, &[present as u8]);
    };
    let full = guards.join(" ");
    check(full.as_bytes());
    check(&[full.as_bytes(), &[0xff]].concat());
    for i in 0..full.len() {
        let mut changed = full.as_bytes().to_vec();
        changed[i] = b'?';
        check(&changed);
    }
    check(b"");
    paths();
    seeded_dash_expansion_bomb_1e7_refused();
    seeded_non_finite_and_invalid_parent_refused();
    seeded_invalid_row_and_node_limit_refused();
    seeded_dash_period_overflow_and_decode_runtime_header_tree_row_guards();
    // The stroke validator checks width before the miter limit.
    for (width, miter) in [
        (0.,1.), (-0.,1.), (-f32::from_bits(1),1.), (-1.,0.),
        (64.,10.), (64.0f32.next_up(),10.), (1.,1.0f32.next_down()),
        (1.,1.0f32.next_up()), (1.,10.0f32.next_up()),
    ] {
        let mut record = fixture(0);
        let shape = record.nodes[1].shape.as_mut().unwrap();
        shape.width = width;
        shape.miter = miter;
        let _ = capture(&encode(&record));
    }
    for depth in [7, 8, 9] {
        let mut r = fixture(0);
        r.nodes.truncate(1);
        for parent in 0..depth {
            r.nodes.push(Node { parent: Some(parent), ..r.nodes[0].clone() });
        }
        let _ = capture(&encode(&r));
    }
    for len in [65535, 65536, 65537] {
        let mut bytes = encode(&fixture(0));
        bytes.resize(len, 0);
        let _ = capture(&bytes);
    }
    structured_wire();
    let mut seed = 12345u32;
    for i in 0..64 {
        let mut b = encode(&fixture(i));
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % b.len();
        if i % 3 == 0 {
            b.truncate(j);
        } else if i % 3 == 1 {
            b[j] ^= (seed >> 16) as u8;
        }
        let _ = capture(&b);
    }
}
include!("fixture.rs");
// Records whose fields take edge values, so that the K replay meets every
// refusal, clamp and budget of the decoder on both sides, and single-byte
// edge patches of the encoded fixtures as in the native generator.
fn structured_wire() {
    let coords = [0., -0., 1., -1., 3., 10., 12.5, 50., 100., 1000., 2000., 1e5, -1e5,
        f32::from_bits(1e5f32.to_bits() + 1), -f32::from_bits(1e5f32.to_bits() + 1)];
    let lens = [0., -0., 0.001, 0.025, 0.0625, 0.125, 0.25, 0.5, 1., 3., 5., -1., -0.125,
        f32::NAN, f32::INFINITY, 1e30];
    let widths = [0., -0., 1., 2., 64., 64.0f32.next_up(), -1.];
    let miters = [1., 4., 10., 1.0f32.next_down(), 10.0f32.next_up()];
    let opacities = [0., 1., 0.5, 2e5, -2e5, f32::NAN];
    let mut seed = 4242u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    for i in 0..3000u32 {
        let mut r = fixture(i);
        let mut v: Vec<f32> = (0..48).map(|_| coords[next() % coords.len()]).collect();
        let mut c = move || v.pop().unwrap();
        let geometry = match i % 4 {
            0 => Geometry::Rect { x: c(), y: c(), w: c(), h: c(), rx: c(), ry: c() },
            1 => Geometry::Ellipse { cx: c(), cy: c(), rx: c(), ry: c() },
            _ => {
                let n = next() % 7;
                let kinds: Vec<usize> = (0..n).map(|k| (k + next()) % 4).collect();
                Geometry::Path(kinds.into_iter().map(|k| match k {
                    0 => Seg::Move(c(), c()),
                    1 => Seg::Line(c(), c()),
                    2 => Seg::Cubic(c(), c(), c(), c(), c(), c()),
                    _ => Seg::Close,
                }).collect())
            }
        };
        let shape = r.nodes[1].shape.as_mut().unwrap();
        shape.geometry = geometry;
        let count = [0, 1, 2, 3, 10, 255][next() % 6];
        shape.dashes = (0..count).map(|_| lens[next() % lens.len()]).collect();
        shape.width = widths[next() % widths.len()];
        shape.miter = miters[next() % miters.len()];
        shape.fill_opacity = opacities[next() % opacities.len()];
        shape.dash_offset = opacities[next() % opacities.len()];
        r.nodes[1].opacity = opacities[next() % opacities.len()];
        let _ = capture(&encode(&r));
    }
    // Exact dash budgets: a 50 by 12.5 rectangle is 125 long, and dashes
    // of 0.125 give a period of 0.25 and exactly 1000 computed dashes.
    for (w, h, a, b) in [
        (50., 12.5, 0.125, 0.125),
        (50., 12.5f32.next_up(), 0.125, 0.125),
        (50., 12.5, 0.125, 0.125f32.next_down()),
        (0., 100., 0.125, 0.125),
        (100., 0., 0.125, 0.125),
        (-5., 100., 0.125, 0.125),
    ] {
        let mut r = fixture(1);
        let shape = r.nodes[1].shape.as_mut().unwrap();
        shape.geometry = Geometry::Rect { x: 0., y: 0., w, h, rx: 0., ry: 0. };
        shape.dashes = vec![a, b];
        let _ = capture(&encode(&r));
    }
    // An ellipse is measured as tau times the hypotenuse of its radii, a
    // closed path from a start away from the origin with its closing segment.
    for dashes in [vec![0.5, 0.5], vec![1., 1.], vec![3.]] {
        for geometry in [
            Geometry::Ellipse { cx: 0., cy: 0., rx: 100., ry: 100. },
            Geometry::Path(vec![Seg::Move(1000., 1000.), Seg::Line(2000., 1000.), Seg::Close]),
            Geometry::Path(vec![Seg::Move(1000., 1000.), Seg::Line(2000., 1000.)]),
        ] {
            let mut r = fixture(2);
            let shape = r.nodes[1].shape.as_mut().unwrap();
            shape.geometry = geometry;
            shape.dashes = dashes.clone();
            let _ = capture(&encode(&r));
        }
    }
    let edges = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0x0f, 0x10, 0x20, 0x3f, 0x40, 0x7f,
        0x80, 0xbf, 0xc0, 0xfe, 0xff];
    for i in 0..3000u32 {
        let mut b = encode(&fixture(i));
        let j = next() % b.len();
        match i % 8 {
            0 => b.truncate(j),
            1 => b.push(edges[next() % edges.len()]),
            _ => b[j] = edges[next() % edges.len()],
        }
        let _ = capture(&b);
    }
}

mod seed {
    include!(env!("SEEDS"));
}
fn paths() {
    let s = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/corpus/app.contract"
    ));
    for d in s
        .split(" d=\"")
        .skip(1)
        .map(|r| r.split('"').next().unwrap())
        .chain(["", "M0 0z", "m-1.2e2.1a2,3,45,0112-5z", "M.5 5L1e+02 4"])
    {
        for (id, mode) in [
            seed::Seed::SweepInverted,
            seed::Seed::RelativeAsAbsolute,
            seed::Seed::MissingClose,
        ]
        .into_iter()
        .enumerate()
        {
            let mut bytes = vec![id as u8];
            bytes.extend(d.as_bytes());
            emit("seed", &bytes, seed::rewrite(d, mode).as_bytes());
        }
    }
}
