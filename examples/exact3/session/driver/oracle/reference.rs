// Compile the original match arms in an isolated function for use with
// incomplete or otherwise unreachable client replies.
include!("predicate.rs");
fn main() {
    let source = include_str!("cases.rs");
    for check in [
        "height >= 32.25 within 0.25",
        "height == 32.2 within 0.2",
        "right + 0.0000000000000001",
        "width == 81",
    ] {
        assert!(source.contains(check));
    }
    let mut rows = vec![
        (false, 1, 1, 32., 0., 32.25, 0.25),
        (false, 1, 0, 32., 0., 32.2, 0.2),
        (true, 2, 0, 92., 92., 1e-16, 0.),
        (false, 1, 0, 80., 0., 81., 0.),
        (true, 2, 2, 40., 4., 36., 0.),
        (true, 2, 0, 52., 12., 40., 0.),
        (false, 1, 0, 4., 0., 3., 1.),
        (false, 1, 0, 4., 0., 2., 1.),
        (false, 1, 2, 4., 0., 3., 1.),
        (false, 1, 2, 4., 0., 2., 1.),
        (false, 1, 1, 3., 0., 5., 1.),
        (false, 1, 3, 0., 0., 0., 0.),
        (true, 1, 0, 0., 0., 0., 0.),
        (false, 2, 0, 0., 0., 0., 0.),
        (true, 3, 0, 0., 0., 0., 0.),
        (false, 0, 0, 0., 0., 0., 0.),
    ];
    let mut seed = 731u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        rows.push((
            i % 2 == 1,
            i % 2 + 1,
            i % 3,
            (seed % 10) as f64,
            1.,
            4.,
            (i % 3) as f64,
        ));
    }
    for (pair, n, c, a, b, e, w) in rows {
        let k = reference(pair, n, c, a, b, e, w).unwrap_or_else(|s| match s.as_str() {
            "the session returned an incomplete layout measurement" => 2,
            "layout requires a numeric comparison" => 3,
            _ => panic!("{s}"),
        });
        println!(
            "{pair} {n} {c} {} {} {} {} {k}",
            a.to_bits(),
            b.to_bits(),
            e.to_bits(),
            w.to_bits()
        );
    }
}
