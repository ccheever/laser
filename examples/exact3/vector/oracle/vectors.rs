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
