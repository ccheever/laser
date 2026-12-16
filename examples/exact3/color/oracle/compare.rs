#[path = "color.rs"]
mod k;
use exact_color::*;

fn check_hue() {
    use HueMethod::*;
    let mut seed = 0xc010_0101u32;
    let mut count = 0;
    for mode in [Shorter, Longer, Increasing, Decreasing] {
        for written in [true, false] {
            for i in 0..4096 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let (a, b) = match i {
                    0 => (0., -0.),
                    1 => (0., 180.),
                    2 => (180., 0.),
                    3 => (0., 180.0000001),
                    4 => (179.9999999, 0.),
                    5 => (30., 30.),
                    6 => (10., 350.),
                    7 => (350., 10.),
                    _ => ((seed >> 16) as f64 / 128., (seed & 65535) as f64 / 128.),
                };
                let got = k::color_hue(a, b, mode as u32, written).unwrap();
                assert_eq!(bits(got), bits(hue_arc(a, b, mode, written)));
                count += 1;
            }
        }
    }
    println!("Matched {count} hue arcs");
}
mod generated;
mod named;
mod private;
fn main() {
    generated::float_edges();
    generated::check(1_000_000);
    check_raw();
    check_guards();
    check_hue();
    check_named();
    check_text();
    check_math();
    check_conversions();
    check_mix();
}

fn check_named() {
    let mut count = 0;
    for name in include_str!("names.txt").lines() {
        for text in [
            name.to_owned(),
            name.to_ascii_uppercase(),
            format!("{name}x"),
        ] {
            let expected = match parse(&text) {
                Some(Parsed::Legacy(c, _)) => u32::from_be_bytes([1, c.r, c.g, c.b]),
                None => 0,
                _ => panic!("{text}"),
            };
            assert_eq!(k::color_named(text.as_bytes()).unwrap(), expected, "{text}");
            count += 1;
        }
    }
    assert_eq!(count, 444);
    println!("Matched {count} named cases");
}
const SPACES: [Space; 18] = [
    Space::Srgb,
    Space::SrgbLinear,
    Space::DisplayP3,
    Space::DisplayP3Linear,
    Space::A98Rgb,
    Space::ProphotoRgb,
    Space::Rec2020,
    Space::XyzD50,
    Space::XyzD65,
    Space::Lab,
    Space::Lch,
    Space::Oklab,
    Space::Oklch,
    Space::Rec2100Pq,
    Space::Rec2100Hlg,
    Space::Rec2100Linear,
    Space::Hsl,
    Space::Hwb,
];
const MIX: [MixSpace; 15] = [
    MixSpace::Srgb,
    MixSpace::SrgbLinear,
    MixSpace::DisplayP3,
    MixSpace::DisplayP3Linear,
    MixSpace::A98Rgb,
    MixSpace::ProphotoRgb,
    MixSpace::Rec2020,
    MixSpace::XyzD50,
    MixSpace::XyzD65,
    MixSpace::Lab,
    MixSpace::Lch,
    MixSpace::Oklab,
    MixSpace::Oklch,
    MixSpace::Hsl,
    MixSpace::Hwb,
];
const METHODS: [HueMethod; 4] = [
    HueMethod::Shorter,
    HueMethod::Longer,
    HueMethod::Increasing,
    HueMethod::Decreasing,
];

fn bits(v: f64) -> u64 {
    if v.is_nan() {
        f64::NAN.to_bits()
    } else {
        v.to_bits()
    }
}
fn triple(v: [f64; 3]) -> [u64; 3] {
    v.map(bits)
}
fn pixel(c: Rgba8) -> (u8, u8, u8, u64) {
    (c.r, c.g, c.b, bits(c.a))
}

fn kw(w: Wide) -> k::ColorWide {
    let [x, y, z] = w.c;
    let missing = w
        .missing
        .into_iter()
        .enumerate()
        .map(|(i, m)| (m as u32) << i)
        .sum();
    k::ColorWide {
        x,
        y,
        z,
        space: w.space as u32,
        alpha: w.alpha,
        missing,
    }
}

fn compare_css(w: Wide) {
    let mut text = [0xa5; 160];
    let n = k::color_css(&kw(w), &mut text).unwrap() as usize;
    assert_eq!(std::str::from_utf8(&text[..n]).unwrap(), w.css(), "{w:?}");
    assert_eq!(text[n], 0xa5);
}

fn compare_text(s: &str) {
    let p = k::color_parse(s.as_bytes()).unwrap_or_else(|e| panic!("{s:?} {e:?}"));
    let mut buf = vec![0; s.len() + 8];
    let why = k::color_refusal(s.as_bytes(), &mut buf).unwrap_or_else(|e| panic!("{s:?} {e:?}"));
    assert!(why <= 7, "unexpected refusal status {why} for {s:?}");
    let mut msg = [0; 180];
    let size = k::color_reason(why, &mut msg).unwrap_or_else(|e| panic!("{s:?} {e:?}")) as usize;
    assert_eq!(size == 0, why == 0, "{s:?}");
    assert_eq!(
        std::str::from_utf8(&msg[..size]).unwrap_or_else(|e| panic!("{s:?} {e:?}")),
        refusal(s).unwrap_or(""),
        "{s:?}"
    );
    let profile =
        k::color_parse_profiled(s.as_bytes(), &mut buf).unwrap_or_else(|e| panic!("{s:?} {e:?}"));
    match parse_profiled(s) {
        None => assert_eq!(profile.count, 0, "{s:?}"),
        Some((name, c, a)) => {
            assert_eq!(&buf[..profile.length as usize], name.as_bytes(), "{s:?}");
            assert_eq!(profile.count as usize, c.len(), "{s:?}");
            assert_eq!(
                &[profile.x, profile.y, profile.z, profile.w].map(bits)[..c.len()],
                c.into_iter().map(bits).collect::<Vec<_>>(),
                "{s:?}"
            );
            assert_eq!(bits(profile.alpha), bits(a), "{s:?}");
        }
    }
    let w = match parse(s) {
        None => return assert_eq!(p.tag, 0, "{s:?}"),
        Some(Parsed::Current) => return assert_eq!(p.tag, 3, "{s:?}"),
        Some(Parsed::Legacy(c, w)) => {
            assert_eq!(p.tag, 1, "{s:?}");
            assert_eq!(p.rgb, u32::from_be_bytes([0, c.r, c.g, c.b]), "{s:?}");
            assert_eq!(bits(p.alpha), bits(c.a), "{s:?}");
            w
        }
        Some(Parsed::Wide(w)) => {
            assert_eq!(p.tag, 2, "{s:?}");
            w
        }
    };
    assert_eq!(p.space, w.space as u32, "{s:?}");
    assert_eq!(p.missing, kw(w).missing, "{s:?}");
    assert_eq!(triple([p.x, p.y, p.z]), triple(w.c), "{s:?}");
    assert_eq!(bits(p.alpha), bits(w.alpha), "{s:?}");
    compare_css(w);
}

fn draw(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

fn check_text() {
    for (i, (name, platform, count)) in PROFILES.into_iter().enumerate() {
        let mut a = [0; 64];
        let mut b = [0; 64];
        let code = k::color_profile(i as u32, &mut a, &mut b).unwrap();
        assert_eq!((code & 255) as usize, count);
        assert_eq!(&a[..((code >> 8) & 255) as usize], name.as_bytes());
        assert_eq!(&b[..(code >> 16) as usize], platform.as_bytes());
        compare_text(&format!("COLOR({} 1 2 3 4 / none)", name.to_uppercase()));
    }
    for space in SPACES {
        let mut buf = [0; 32];
        let n = k::color_name(space as u32, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], space.name().as_bytes());
        assert_eq!(k::color_is_hdr(space as u32).unwrap(), space.is_hdr());
    }
    let fixtures: Vec<_> = include_str!("cases.txt").lines().collect();
    for s in &fixtures {
        compare_text(s);
    }
    let mut seed = 0x00c0_10ff;
    let choices = b" +-e.\t\x0c\r\n%,(0/1)9xE";
    let mut valid = 0;
    let mut trials = 0;
    for _ in 0..10000 {
        trials += 1;
        let mut s = fixtures[draw(&mut seed) as usize % fixtures.len()]
            .as_bytes()
            .to_vec();
        let i = draw(&mut seed) as usize % (s.len() + 1);
        s.insert(i, choices[draw(&mut seed) as usize % choices.len()]);
        if let Ok(s) = std::str::from_utf8(&s) {
            valid += 1;
            compare_text(s);
        }
    }
    let mut triples = 0;
    for i in 0..2048 {
        triples += 1;
        let v = std::array::from_fn(|_| f64::from_bits(draw(&mut seed)));
        compare_css(Wide::new(
            SPACES[i % 18],
            v,
            f64::from_bits(draw(&mut seed)),
        ));
        compare_text(&format!("color(xyz {} {} {})", v[0], v[1], v[2]));
    }
    println!("Matched {} fixtures, {} profiles, {} space names, {valid} UTF-8 mutations of {trials} and {triples} decimal triples",fixtures.len(), PROFILES.len(), SPACES.len());
}

fn kt([x, y, z]: [f64; 3]) -> k::ColorTriple {
    k::ColorTriple { x, y, z }
}
fn value(t: k::ColorTriple) -> [u64; 3] {
    triple([t.x, t.y, t.z])
}
fn kp(p: Rgba8) -> k::ColorPixel {
    k::ColorPixel {
        rgb: u32::from_be_bytes([0, p.r, p.g, p.b]),
        alpha: p.a,
    }
}
fn check_pixel(got: k::ColorPixel, want: Rgba8) {
    assert_eq!(
        (
            (got.rgb >> 16) as u8,
            (got.rgb >> 8) as u8,
            got.rgb as u8,
            bits(got.alpha)
        ),
        pixel(want)
    );
}
fn check_math() {
    let mut seed = 0xc010_0102;
    let powers = [
        2.4,
        1. / 2.4,
        563. / 256.,
        256. / 563.,
        1.8,
        1. / 1.8,
        1. / 0.45,
        0.45,
        2610. / 16384.,
        16384. / 2610.,
        2523. / 32.,
        32. / 2523.,
    ];
    let mut probes = 0;
    for i in 0..30000 {
        probes += 1;
        let mut v = f64::from_bits(draw(&mut seed));
        if i % 3 == 0 {
            v = (draw(&mut seed) as i64) as f64 / 1e16;
        }
        let w = f64::from_bits(draw(&mut seed));
        let p = powers[i % powers.len()];
        let probe = k::color_math_probe(v, w, p).unwrap();
        assert_eq!(
            value(probe),
            triple([libm::cbrt(v), libm::pow(v, p), libm::atan2(v, w)]),
            "{v:?} {w:?} {p:?}"
        );
        let trig = k::color_angle_probe(v).unwrap();
        assert_eq!(
            value(trig),
            triple([libm::cos(v), libm::sin(v), 0.]),
            "angle {v:?}"
        );
    }
    println!("Matched {probes} libm probes");
}

fn check_conversions() {
    let mut seed = 0x10cc;
    let edges = [
        0.,
        -0.,
        1.,
        -1.,
        0.5,
        17. / 255.,
        0.04045,
        0.0031308,
        1. / 512.,
        16. / 512.,
        0.018053968510807,
        0.018053968510807 * 4.5,
        0.75,
        1e-6,
        180.,
        360.,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let mut triples = 0;
    for i in 0..2048 {
        triples += 1;
        let v = std::array::from_fn(|j| {
            if i < edges.len() * 3 {
                let e = edges[(i / 3 + j) % edges.len()];
                match i % 3 {
                    0 => e,
                    1 => e.next_up(),
                    _ => e.next_down(),
                }
            } else if i % 4 == 0 {
                f64::from_bits(draw(&mut seed))
            } else {
                (draw(&mut seed) as i64) as f64 / 4e18
            }
        });
        let alpha = (draw(&mut seed) >> 32) as f64 / u32::MAX as f64;
        assert_eq!(
            bits(k::color_srgb_to_linear(v[0]).unwrap()),
            bits(srgb_to_linear(v[0]))
        );
        assert_eq!(
            bits(k::color_linear_to_srgb(v[0]).unwrap()),
            bits(linear_to_srgb(v[0]))
        );
        assert_eq!(
            value(k::color_linear_to_oklab(&kt(v)).unwrap()),
            triple(linear_to_oklab(v))
        );
        let rgb = Rgba8 {
            r: i as u8,
            g: (i >> 2) as u8,
            b: (i >> 3) as u8,
            a: alpha,
        };
        check_pixel(k::color_srgb8_to_p3(kp(rgb)).unwrap(), srgb8_to_p3(rgb));
        check_pixel(k::color_p3_8_to_srgb(kp(rgb)).unwrap(), p3_8_to_srgb(rgb));
        for space in SPACES {
            let w = Wide::new(space, v, alpha);
            let a = k::color_new(space as u32, &kt(v), alpha).unwrap();
            assert_eq!(a.missing, 0);
            assert_eq!(
                value(k::color_linear_srgb(&a).unwrap()),
                triple(w.linear_srgb()),
                "{w:?}"
            );
            assert_eq!(k::color_in_srgb(&a).unwrap(), w.in_srgb());
            check_pixel(k::color_srgb8(&a).unwrap(), w.srgb8());
            check_pixel(k::color_display_p3_8(&a).unwrap(), w.display_p3_8());
            let back = k::color_rec2100_from_linear_srgb(space as u32, &kt(v)).unwrap();
            assert_eq!(
                (back.valid != 0).then(|| triple([back.x, back.y, back.z])),
                rec2100_from_linear_srgb(space, v).map(triple),
                "{space:?} {v:?}"
            );
        }
        for space in MIX {
            let id = space.own() as u32;
            assert_eq!(
                value(k::color_to_linear_srgb(id, &kt(v)).unwrap()),
                triple(space.to_linear_srgb(v))
            );
            assert_eq!(
                value(k::color_from_linear_srgb(id, &kt(v)).unwrap()),
                triple(space.from_linear_srgb(v)),
                "{space:?} {v:?}"
            );
        }
    }
    println!(
        "Matched {triples} triples across {} spaces and {} interpolation spaces",
        SPACES.len(),
        MIX.len()
    );
}

fn check_mix() {
    let mut seed = 0xc010_0104;
    let mut count = 0;
    for space in MIX {
        for hue in METHODS {
            let how = Interpolation { space, hue };
            let spec = k::ColorInterpolation {
                space: space.own() as u32,
                hue: hue as u32,
            };
            let mut buf = [0; 64];
            let n = k::color_interpolation_css(spec, &mut buf).unwrap();
            assert_eq!(&buf[..n as usize], how.css().as_bytes());
            for mask in 0..256 {
                let mut a = Wide::new(space.own(), [30., 0.2, 0.1], 0.7);
                let mut b = Wide::new(space.own(), [10., 0.6, 0.25], 0.3);
                a.missing = [1, 2, 4, 8].map(|bit| mask & bit != 0);
                b.missing = [16, 32, 64, 128].map(|bit| mask & bit != 0);
                compare_mix(a, b, 0.25, how);
                count += 1;
            }
        }
    }
    let mut random = 0;
    for i in 0..32768 {
        random += 1;
        let mut make = || {
            let space = SPACES[draw(&mut seed) as usize % 18];
            let c = std::array::from_fn(|_| {
                if i % 8 == 0 {
                    f64::from_bits(draw(&mut seed))
                } else {
                    (draw(&mut seed) as i64) as f64 / 4e18
                }
            });
            let alpha = (draw(&mut seed) >> 32) as f64 / u32::MAX as f64;
            let bits = draw(&mut seed) >> 32;
            Wide {
                c,
                alpha,
                space,
                missing: [1, 2, 4, 8].map(|b| bits & b != 0),
            }
        };
        compare_mix(
            make(),
            make(),
            (i % 257) as f64 / 256.,
            Interpolation {
                space: MIX[i % 15],
                hue: METHODS[i % 4],
            },
        );
    }
    println!("Matched {count} missing-mask pairs and {random} random mixes");
    let mut methods = 0;
    for name in SPACES.map(Space::name).into_iter().chain([
        "xyz", "rgba", "hsla", "rgb", "color", "unknown", "OKLCH", "",
    ]) {
        for first in ["in", "IN", "on"] {
            for method in [
                "shorter",
                "LONGER",
                "decreasing",
                "increasing",
                "unknown",
                "",
            ] {
                for last in ["hue", "HUE", "", "tail"] {
                    let expected = Interpolation::parse(&[first, name, method, last])
                        .map_or(0, |(v, n)| {
                            v.space.own() as u32 | ((v.hue as u32) << 5) | ((n as u32) << 8)
                        });
                    let got = k::color_interpolation(
                        first.as_bytes(),
                        name.as_bytes(),
                        method.as_bytes(),
                        last.as_bytes(),
                    )
                    .unwrap();
                    assert_eq!(got, expected, "{first} {name} {method} {last}");
                    methods += 1;
                }
            }
        }
    }
    println!("Matched {methods} interpolation method parses");
}
fn compare_mix(a: Wide, b: Wide, t: f64, how: Interpolation) {
    let (v, alpha) = mix(&a, &b, t, how);
    let got = k::color_mix(
        &kw(a),
        &kw(b),
        t,
        k::ColorInterpolation {
            space: how.space.own() as u32,
            hue: how.hue as u32,
        },
    )
    .unwrap();
    assert_eq!(
        (triple([got.x, got.y, got.z]), bits(got.alpha)),
        (triple(v), bits(alpha)),
        "{a:?} {b:?} {t} {how:?}"
    );
}

fn check_raw() {
    let mut data = &include_bytes!("vectors.bin")[..];
    let mut cases = 0;
    let mut bad = 0;
    while !data.is_empty() {
        let len = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let row = &data[4..4 + len];
        data = &data[4 + len..];
        if row[0] != 27 {
            continue;
        }
        let mode = u32::from_le_bytes(row[1..5].try_into().unwrap());
        let word = |i: usize| u64::from_le_bytes(row[5 + i * 8..13 + i * 8].try_into().unwrap());
        let [a, b, c] = [0, 1, 2].map(word);
        let p = k::color_observe(mode, a, b, c).unwrap();
        let got = [p.x, p.y, p.z].map(bits);
        let expected = [3, 4, 5].map(|i| bits(f64::from_bits(word(i))));
        if got != expected {
            eprintln!(
                "raw row {cases} mode {mode} {a:x} {b:x} {c:x} got {got:x?} expected {expected:x?}"
            );
            bad += 1;
        }
        cases += 1;
    }
    assert!(cases >= 29);
    assert_eq!(bad, 0);
    println!("Matched {cases} raw ABI triples");
}

fn check_guards() {
    use k::LaserError::ContractViolation;
    let t = kt([0.5, 0.25, 0.]);
    let w = k::color_new(0, &t, 1.).unwrap();
    let mut count = 0;
    for space in [18, 19, 32, u32::MAX] {
        assert_eq!(k::color_to_linear_srgb(space, &t), Err(ContractViolation));
        assert_eq!(k::color_from_linear_srgb(space, &t), Err(ContractViolation));
        assert_eq!(k::color_new(space, &t, 1.), Err(ContractViolation));
        assert_eq!(
            k::color_linear_srgb(&k::ColorWide { space, ..w }),
            Err(ContractViolation)
        );
        count += 4;
    }
    for (space, hue) in [
        (18, 9),
        (18, 0),
        (13, 0),
        (14, 1),
        (15, 2),
        (0, 4),
        (16, 9),
        (17, u32::MAX),
    ] {
        let how = k::ColorInterpolation { space, hue };
        assert_eq!(k::color_mix(&w, &w, 0.5, how), Err(ContractViolation));
        assert_eq!(k::color_interpolation_css(how, &mut [0; 64]), Ok(0));
        count += 2;
    }
    assert_eq!(k::color_hue(0., 1., 4, true), Err(ContractViolation));
    assert_eq!(
        k::color_mix(
            &k::ColorWide { missing: 16, ..w },
            &w,
            0.5,
            k::color_oklab().unwrap()
        ),
        Err(ContractViolation)
    );
    count += 2;
    for space in MIX {
        assert_eq!(k::color_mix_tag(space as u32), Ok(space.own() as u32));
        assert_eq!(k::color_mix_index(space.own() as u32), Ok(space as u32));
    }
    println!(
        "Matched {count} ABI refusals and {} mix-space mappings both ways",
        MIX.len()
    );
}
