use exact_plan::{bytes::Reader, Items, PlanError, Value as V};
use std::fs::write;

fn failure(err: PlanError) -> (u32, u32, u32) {
    match err {
        PlanError::Truncated { needed, available } => (
            1,
            u32::try_from(needed).unwrap(),
            u32::try_from(available).unwrap(),
        ),
        PlanError::BadCount(n) => (10, n, 0),
        PlanError::BadUtf8 => (11, 0, 0),
        PlanError::TrailingBytes(n) => (12, u32::try_from(n).unwrap(), 0),
        PlanError::UnknownValueTag(n) => (16, u32::try_from(n).unwrap(), 0),
        PlanError::NonFiniteValue => (17, 0, 0),
        PlanError::ValueTooDeep => (18, 0, 0),
        _ => unreachable!(),
    }
}
fn shared(v: &V, i: usize, j: usize, nested: bool) -> (bool, usize) {
    let V::List(items) = v else { panic!() };
    let get = |k: usize| match &items[k] {
        V::Record(a) if nested => &a[1],
        x => x,
    };
    match (get(i), get(j)) {
        (V::Record(a) | V::List(a), V::Record(b) | V::List(b)) => {
            (Items::ptr_eq(a, b), Items::strong_count(a))
        }
        (a, b) => (V::same_str(a, b), a.str_strong_count().unwrap_or(0)),
    }
}
fn case(dst: &mut Vec<u8>, bytes: &[u8], nodes: u32, text: u32, probes: &[(usize, usize, bool)]) {
    let mut r = Reader::new(bytes);
    let (result, pos) = if nodes == u32::MAX {
        (
            V::decode(&mut r).map(Some),
            u32::try_from(r.position()).unwrap(),
        )
    } else {
        (
            V::from_bytes_bounded(bytes, (nodes as u64, text as usize)),
            u32::MAX,
        )
    };
    let (err, x, y) = match &result {
        Ok(Some(_)) => (0, 0, 0),
        Ok(None) => (99, 0, 0),
        Err(e) => failure(e.clone()),
    };
    let value = result.ok().flatten();
    let encoded = value.as_ref().map(V::to_bytes).unwrap_or_default();
    let mut body = Vec::new();
    for x in [
        nodes,
        text,
        err,
        x,
        y,
        pos,
        u32::try_from(bytes.len()).unwrap(),
        u32::try_from(encoded.len()).unwrap(),
        u32::try_from(probes.len()).unwrap(),
    ] {
        body.extend(x.to_le_bytes());
    }
    body.extend(bytes);
    body.extend(encoded);
    for &(a, b, n) in probes {
        let (same, holds) = shared(value.as_ref().unwrap(), a, b, n);
        for x in [
            u32::try_from(a).unwrap(),
            u32::try_from(b).unwrap(),
            n as u32,
            u32::from(same),
            u32::try_from(holds).unwrap(),
        ] {
            body.extend(x.to_le_bytes());
        }
    }
    dst.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
    dst.extend(body);
}
fn main() {
    let mut d = vec![];
    let page = V::record(vec![
        V::list(vec![V::str("é"), V::some(V::str("é"))]),
        V::NONE,
        V::Number(1.),
    ])
    .to_bytes();
    for (n, t) in [(5, 4), (6, 3), (0, 4), (6, 4)] {
        case(&mut d, &page, n, t, &[]);
    }
    let invalid = [6, 2, 0, 0, 0, 255, 255];
    case(&mut d, &invalid, 2, 0, &[]);
    for b in [
        &invalid[..],
        &[4, 3],
        &[2, 1, 0, 0, 0, 255],
        &[9],
        &[0, 0, 0, 0, 0, 0, 0, 0xf8, 0x7f],
        &[6, 255, 255, 255, 127],
        &[],
        &[1, 42],
        &[0, 7],
        &[2, 255, 255, 255, 255],
        &[1],
    ] {
        case(&mut d, b, 3, 4, &[]);
        case(&mut d, b, u32::MAX, 0, &[]);
    }
    for n in [63, 64, 65, 100] {
        let mut b = vec![5; n];
        b.push(3);
        case(&mut d, &b, 1, 0, &[]);
    }
    let mut state = 31u32;
    for i in 0..256 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = page.clone();
        let k = (state as usize) % b.len();
        if i % 2 == 0 {
            b[k] = (state >> 24) as u8;
        } else {
            b.truncate(k);
        }
        case(&mut d, &b, 64, 50, &[]);
    }
    // Cold, first cached, and last occurrences under both read modes.
    for width in [14, 15, 23, 24, 25] {
        let bytes = V::list(vec![V::str(&"x".repeat(width)); 100]).to_bytes();
        for nodes in [101, u32::MAX] {
            case(
                &mut d,
                &bytes,
                nodes,
                u32::try_from(width).unwrap() * 100u32,
                &[(62, 63, false), (63, 64, false), (63, 99, false)],
            );
        }
    }
    for count in [31, 32, 33] {
        for constructor in [V::list, V::record] {
            // Warm the table with small objects. Keep the probe compact
            // enough to fit in a single literal K batch.
            let mut rows = vec![V::list(vec![]); 63];
            let row = constructor(vec![V::Number(2.5); count]);
            rows.extend([row.clone(), row]);
            let bytes = V::list(rows).to_bytes();
            let exact = 66 + 2 * u32::try_from(count).unwrap();
            for nodes in [exact, u32::MAX] {
                case(&mut d, &bytes, nodes, 0, &[(63, 64, false)]);
            }
            case(&mut d, &bytes, exact - 1, 0, &[]);
        }
    }
    // These two 19-byte strings select adjacent 12-bit slots 3913 and
    // 3912. Dropping another bit evicts the first before its repeat.
    let a = V::str("collision-test-0187");
    let b = V::str("collision-test-0063");
    let mut rows = vec![V::str("semibold condensed"); 63];
    rows.extend([a.clone(), b, a]);
    case(
        &mut d,
        &V::list(rows).to_bytes(),
        67,
        2048,
        &[(63, 65, false)],
    );
    let short = V::str("semibold condensed");
    let long = V::str(&"x".repeat(25));
    let big = V::list(
        [short.clone(), long]
            .into_iter()
            .cycle()
            .take(200)
            .collect(),
    );
    case(
        &mut d,
        &big.to_bytes(),
        201,
        5000,
        &[(198, 196, false), (199, 197, false)],
    );
    let obj = V::list(vec![]);
    for v in [short, obj] {
        case(
            &mut d,
            &V::list(vec![v; 2]).to_bytes(),
            3,
            100,
            &[(0, 1, false)],
        );
    }
    let objects = V::list(
        (0..400)
            .map(|i| match i % 4 {
                0 => V::record(vec![V::str("👍"), V::Number(3.0)]),
                1 => V::list(vec![V::str("👍"), V::Number(3.0)]),
                2 => V::record(vec![V::str(&"y".repeat(25)), V::list(vec![])]),
                _ => V::record(vec![V::some(V::Bool(true))]),
            })
            .collect(),
    );
    case(
        &mut d,
        &objects.to_bytes(),
        2000,
        10000,
        &[
            (396, 392, false),
            (397, 393, false),
            (396, 397, false),
            (398, 394, true),
            (398, 394, false),
            (399, 395, false),
        ],
    );
    for n in [0, 1, 9, 64, 1024] {
        let shared = V::str("long enough to require shared storage");
        let fields = (0..n)
            .map(|i| match i % 8 {
                0 => V::Number(-(i as f64)),
                1 => V::Bool(i % 2 == 0),
                2 => V::str("界é"),
                3 => shared.clone(),
                4 => V::Unit,
                5 => V::NONE,
                6 => V::some(shared.clone()),
                _ => V::list(vec![V::Number(i as f64), shared.clone()]),
            })
            .collect();
        case(&mut d, &V::record(fields).to_bytes(), 4096, 65535, &[]);
    }
    for v in [
        V::str(&"x".repeat(4097)),
        V::str("#112233"),
        V::str("7"),
        V::str("id"),
        V::Number(48.),
        V::Bool(false),
        V::list(vec![V::str("mv")]),
    ] {
        case(&mut d, &v.to_bytes(), 4, 5000, &[]);
    }
    // Competing failures. Preserve the first error, its payload and the
    // streaming reader position alongside the bounded result.
    for bytes in [
        &[][..],
        &[255, 4],
        &[1],
        &[4, 255],
        &[0, 0, 0],
        &[0, 0, 0, 0, 0, 0, 0, 240, 127, 4],
        &[2, 1, 0, 0, 0, 255, 4],
        &[2, 2, 0, 0, 0, 255],
        &[2, 1, 0, 0, 0, 97, 4],
        &[2, 255, 255, 255, 255],
        &[6, 0, 0, 0, 4],
        &[7, 1, 0, 0, 4],
        &[6, 2, 0, 0, 0, 255],
        &[7, 1, 0, 0, 0, 0],
        &[6, 1, 0, 0, 0, 255, 4],
    ] {
        for (nodes, text) in [(0, 0), (1, 0), (2, 0), (2, 1), (u32::MAX, 0)] {
            case(&mut d, bytes, nodes, text, &[]);
        }
    }
    for depth in [63, 64, 65] {
        for tail in [
            &[][..],
            &[255],
            &[4],
            &[6, 1, 0, 0, 0, 0],
            &[2, 1, 0, 0, 0, 255],
        ] {
            let mut bytes = vec![5; depth];
            bytes.extend(tail);
            for nodes in [0, 64, 65, 66, u32::MAX] {
                case(&mut d, &bytes, nodes, 0, &[]);
            }
        }
    }
    write("codec.bin", d).unwrap();
    let mut d = vec![];
    let broken: &[&[u8]] = &[
        &[128],
        &[192, 175],
        &[224, 159, 191],
        &[237, 160, 128],
        &[240, 143, 191, 191],
        &[244, 144, 128, 128],
        &[245, 128, 128, 128],
        &[240, 159, 146],
    ];
    for pad in 0..192 {
        let text = format!("{}é日📬\u{10ffff}{}", "x".repeat(pad), "🦉".repeat(40));
        case(&mut d, &V::str(&text).to_bytes(), 1, 500, &[]);
        for bad in broken {
            for tail in [0, 128] {
                let mut b = V::str(&"x".repeat(pad + bad.len() + tail)).to_bytes();
                b[pad + 5..pad + 5 + bad.len()].copy_from_slice(bad);
                b.push(128);
                case(&mut d, &b, u32::MAX, 0, &[]);
            }
        }
    }
    write("utf.bin", d).unwrap();
}
