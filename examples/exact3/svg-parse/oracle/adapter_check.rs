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

fn arcs() {
    let mut seed = 0x535647_u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(seed) * u64::from(n)) >> 32) as i32
    };
    let (mut counts, mut coordinates) = (0, 0);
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
        if ends != marks || want.0.len() != got.0.len() {
            counts += 1;
        } else {
            let convert = |seg: &path::Seg| match *seg {
                path::Seg::Move(a, b) => r::Seg::Move(a, b),
                path::Seg::Cubic(a, b, c, d, x, y) => r::Seg::Cubic(a, b, c, d, x, y),
                _ => panic!("unexpected segment {s} {seg:?}"),
            };
            let actual = r::Path(got.0.iter().map(convert).collect());
            if rows::segments(&want) != rows::segments(&actual) {
                coordinates += 1;
            }
        }
    }
    println!("1000000 adapted arcs: {counts} count, {coordinates} coordinate differences");
    if counts + coordinates > 0 {
        std::process::exit(1);
    }
}

fn main() {
    geometry();
    arcs();
}
