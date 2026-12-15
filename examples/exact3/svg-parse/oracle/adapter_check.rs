//! Probe the adapted Rust API against the original, including caller-built rows.
use exact_svg_parse as r;
mod k {
    include!(concat!(env!("D"), "/abi/svg.rs"));
}
mod constants {
    include!(concat!(env!("D"), "/constants.rs"));
}
#[path = "adapter/path.rs"]
mod path;
mod rows;
#[path = "adapter/transform.rs"]
mod transform;
#[path = "adapter/view_box.rs"]
mod view_box;
use rows::bits;

fn geometry() {
    let values = [
        f32::NAN,
        f32::NEG_INFINITY,
        -f32::MAX,
        -1.0,
        -f32::from_bits(1),
        -0.0,
        0.0,
        f32::from_bits(1),
        1.0,
        f32::MAX,
        f32::INFINITY,
    ];
    let mut bounds = 0;
    let mut maps = 0;
    let encode = |(a, b, c, d)| [a, b, c, d].map(bits);
    for x in values {
        for y in values {
            for u in values {
                for v in values {
                    let want = r::Path(vec![r::Seg::Move(x, y), r::Seg::Line(u, v)]);
                    let got = path::Path(vec![path::Seg::Move(x, y), path::Seg::Line(u, v)]);
                    assert_eq!(
                        got.bounds().map(encode),
                        want.bounds().map(encode),
                        "{want:?}"
                    );
                    bounds += 1;
                }
            }
            for text in ["0 0 24 24", "-0 0 1 1", "3 4 1e-40 1e38", "1 1 0 0"] {
                for p in [
                    None,
                    Some("none"),
                    Some("xMidYMid slice"),
                    Some("xMaxYMin meet"),
                ] {
                    let want = r::view_box_transform(r::parse_view_box(text), p, x, y);
                    let got = view_box::view_box_transform(view_box::parse_view_box(text), p, x, y);
                    assert_eq!(
                        got.map(|a| a.map(bits)),
                        want.map(|a| a.map(bits)),
                        "{text} {p:?} {x} {y}"
                    );
                    maps += 1;
                }
            }
        }
    }
    println!("{bounds} caller-built bounds and {maps} viewport mappings matched");
}

// Distances between representable values, keeping the two signed zeros distinct.
fn ordered(x: u32) -> u32 {
    if x >> 31 != 0 { !x } else { x ^ (1 << 31) }
}
fn distance(a: &[u32], b: &[u32]) -> u32 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| ordered(x).abs_diff(ordered(y)))
        .max()
        .unwrap_or(0)
}
fn arcs() {
    let mut seed = 0x535647_u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(seed) * u64::from(n)) >> 32) as i32
    };
    let (mut counts, mut coordinates) = (0, 0);
    let (mut host_counts, mut host_coords, mut max_ulp) = (0, 0, 0);
    for _ in 0..1_000_000 {
        let s = format!(
            "M{} {} A{} {} {} {} {} {} {}",
            next(201) - 100,
            next(201) - 100,
            next(100) + 1,
            next(100) + 1,
            next(360),
            next(2),
            next(2),
            next(201) - 100,
            next(201) - 100
        );
        let (want, ends) = r::parse_d_commands(&s);
        let (got, marks) = path::parse_d_commands(&s);
        let (host, host_ends) = platform_svg::parse_d_commands(&s);
        let actual = r::Path(
            got.0
                .iter()
                .map(|seg| match *seg {
                    path::Seg::Move(a, b) => r::Seg::Move(a, b),
                    path::Seg::Cubic(a, b, c, d, x, y) => r::Seg::Cubic(a, b, c, d, x, y),
                    _ => panic!("unexpected segment {s} {seg:?}"),
                })
                .collect(),
        );
        let raw = rows::segments(&actual);
        if ends != marks || want.0.len() != got.0.len() {
            counts += 1;
        } else if rows::segments(&want) != raw {
            coordinates += 1;
        }
        if host_ends != marks || host.0.len() != got.0.len() {
            host_counts += 1;
        } else {
            let host = r::Path(
                host.0
                    .iter()
                    .map(|seg| match *seg {
                        platform_svg::Seg::Move(a, b) => r::Seg::Move(a, b),
                        platform_svg::Seg::Cubic(a, b, c, d, x, y) => {
                            r::Seg::Cubic(a, b, c, d, x, y)
                        }
                        _ => panic!("unexpected platform segment {s} {seg:?}"),
                    })
                    .collect(),
            );
            let ulp = distance(&raw, &rows::segments(&host));
            max_ulp = max_ulp.max(ulp);
            host_coords += usize::from(ulp != 0);
        }
    }
    println!(
        "platform arcs: {host_counts} count, {host_coords} coordinate differences, {max_ulp} max ulp"
    );
    println!("1000000 adapted arcs: {counts} count, {coordinates} coordinate differences");
    if counts + coordinates > 0 {
        std::process::exit(1);
    }
}

fn transforms() {
    let mut seed = 0x535647u32;
    let mut stats = [(0, 0); 2];
    let mut n = 0;
    for i in 0..100_002 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = f32::from_bits(match i {
            0 => 0x7ec5af4f,
            1 => 0xfec5af4f,
            _ => seed,
        });
        if !x.is_finite() {
            continue;
        }
        n += 1;
        for (j, (got, want, host)) in [
            (transform::rotate(x), r::rotate(x), platform_svg::rotate(x)),
            (
                transform::TransformFn::Skew(x, -x).matrix(),
                r::TransformFn::Skew(x, -x).matrix(),
                platform_svg::TransformFn::Skew(x, -x).matrix(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(got.map(bits), want.map(bits), "{x} function {j}");
            let ulp = distance(&got.map(bits), &host.map(bits));
            stats[j].0 += usize::from(ulp != 0);
            stats[j].1 = stats[j].1.max(ulp);
        }
    }
    for (name, (different, ulp)) in ["rotate", "skew"].into_iter().zip(stats) {
        println!("{name}: {n} matched libm, platform {different} differ, {ulp} max ulp");
    }
}

// Fixed domains exercise the same five f64 functions independently of SVG rounding.
fn platform_math() {
    let mut seed = 0x535647u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(seed) / 2147483648.0 - 1.0
    };
    let mut stats = [(0, 0); 5];
    for _ in 0..100_000 {
        let (x, y) = (sample(), sample());
        let a = x * 20.;
        let (s, c) = libm::sincos(a);
        let (ps, pc) = a.sin_cos();
        for (i, (v, p)) in [
            (s, ps),
            (c, pc),
            (libm::tan(x * 0.75), (x * 0.75).tan()),
            (libm::acos(x), x.acos()),
            (libm::hypot(x, y), x.hypot(y)),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(v.is_sign_negative(), p.is_sign_negative());
            let ulp = v.to_bits().abs_diff(p.to_bits());
            stats[i].0 += usize::from(ulp != 0);
            stats[i].1 = stats[i].1.max(ulp);
        }
    }
    for (name, (different, ulp)) in ["sin", "cos", "tan", "acos", "hypot"]
        .into_iter()
        .zip(stats)
    {
        println!("{name}: 100000 libm vs platform, {different} differ, {ulp} max ulp");
    }
}

fn main() {
    platform_math();
    transforms();
    geometry();
    arcs();
}
