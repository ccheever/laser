use crate::{
    child::Journal, properties as r, replay, urls::Projection, walk, world::World, Options,
};
use exact_core_engine::{Compiled, CoreEngine};
use serde_json::json;
mod k {
    include!("adapter/properties.rs");
    pub fn read(raw: &str) -> (u32, u64, String) {
        let v = written(raw);
        (v.tag, v.bits, v.string)
    }
    pub fn describe(raw: &str) -> String {
        written(raw).render(true)
    }
    pub fn add(a: f64, b: f64) -> f64 {
        let x = |n: f64| Val {
            tag: 1,
            bits: n.to_bits(),
            ..Val::default()
        };
        f64::from_bits(apply(8, &x(a), &x(b), "Add").ok().unwrap().bits)
    }
}
fn same(s: &str, emit: bool) {
    let mut a = r::oracle_written(s);
    let mut b = k::read(s);
    if a.0 == 1 && f64::from_bits(a.1).is_nan() {
        assert!(f64::from_bits(b.1).is_nan());
        a.1 = f64::NAN.to_bits();
        b.1 = a.1;
    }
    assert_eq!(a, b, "{s:?}");
    if emit {
        assert_eq!(k::describe(s), r::oracle_debug(s));
        println!("{}", json!([s, a.0, a.1, a.2]));
    }
}
pub fn run() {
    for s in [
        "",
        " \r\n ",
        "true",
        " false ",
        " ()",
        "none",
        "null",
        "nulls",
        "None",
        "NaN",
        "-inf",
        "-0.0",
        "1e-4",
        "0.00001",
        "1.25e16",
        "1e15",
        "-1e200",
        "2.7",
        "5e-324",
        "123e999",
        "\"quoted\"",
        "\"a\"x",
        "\"\\uD83D\\uDE03\"",
        "\"\\u0000\\t\"",
        "\"\\uD800\"",
        "\"",
        "x.y",
        "\u{2007}123\u{3000}",
    ] {
        same(s, true)
    }
    let mut state = 77u64;
    for i in 0..1_000_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let s = match i % 8 {
            0 => format!("{}e{}", state as i64, (state >> 34) as i32 % 800 - 400),
            1 => format!("\"{}\\u{:04x}\"", state, state >> 48),
            2 => format!("{}.{} ", state >> 32, state as u32),
            3 => format!("+{}x", state),
            4 => format!("\"{}\"tail", state),
            5 => format!("😀{state}"),
            6 => format!("-.{}e+0", state),
            _ => format!("\"\\{}\"", char::from((state >> 24) as u8)),
        };
        same(&s, false);
    }
    remainders();
    assert_eq!(k::add(2., 3.), 5.);
    check().unwrap();
    eprintln!("properties 1000000 writes plus step counter");
}
fn check() -> Result<(), String> {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/tests/footprints_and_certify.rs"
    ));
    let app = tests
        .split("let step_dir = dir.join")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let dir = replay::Dir(replay::fresh()?);
    let path = dir.0.join("app.contract");
    std::fs::write(&path, app).unwrap();
    let (file, expanded) = crate::verification_program(&dir.0).unwrap();
    let compiled = Compiled::for_verification(&path)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let ctx = walk::Context::new("", &journal, &projection, plan);
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let opts = Options {
        depth: 2,
        budget: 8,
        ..Options::default()
    };
    let walked = walk::walk(&make, &mut World::new(None), &["/".into()], &ctx, &opts)?;
    let replay = |_: &[walk::Input], _: bool| Err("probe refusal".into());
    for line in [
        "always \"holds\"\n  expect count >= 0\n",
        "always \"bad\"\n  expect count < 1\n",
        "after \"inc\" \"inc\"\n  expect count > old(count)\n",
        "after \"dec\" \"write\"\n  only writes count\n",
        "always \"unparsed\"\n  expect ",
    ] {
        std::fs::write(dir.0.join("app.test.contract"), line).unwrap();
        let side = r::read_sidecar(&dir.0);
        assert_eq!(side, k::read_sidecar(&dir.0));
        if let Ok(side) = side {
            let a = r::check_all(&file, &expanded, &side, &walked, &replay);
            let b = k::check_all(&file, &expanded, &side, &walked, &replay);
            assert!(a.len() >= 2);
            assert_eq!(
                serde_json::to_value(a).unwrap(),
                serde_json::to_value(b).unwrap()
            );
        }
    }
    Ok(())
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let cases = [
        "1.5",
        "\"hello\"",
        "-0",
        "false",
        "123.456e4",
        "\"\\u0041\"",
        "none",
        "Route.Main",
    ];
    eprintln!(
        "properties bits_loan=8 longest_input={}",
        cases.iter().map(|s| s.len()).max().unwrap()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..8192 {
            for x in cases {
                black_box(if laser {
                    k::read(black_box(x))
                } else {
                    r::oracle_written(black_box(x))
                });
            }
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("properties {r} {k} {}", measure(false));
    }
}

fn remainders() {
    let specials = [
        0u64,
        1,
        2,
        0x000fffffffffffff,
        0x0010000000000000,
        1.0f64.to_bits(),
        3.0f64.to_bits(),
        0x7fefffffffffffff,
        f64::INFINITY.to_bits(),
        f64::NAN.to_bits(),
    ];
    let edges: Vec<_> = specials.iter().flat_map(|&n| [n, n ^ (1 << 63)]).collect();
    let mut pairs = 0;
    let mut differences = 0;
    let equal = |a, b| a == b || (f64::from_bits(a).is_nan() && f64::from_bits(b).is_nan());
    let mut check = |x, y| {
        let mut out = [0];
        assert_eq!(
            vfy::vfy_eval(12, 1, 1, x, y, &[], &[], &mut out, &mut []).unwrap(),
            1
        );
        let reference = math_control::fmod(x, y);
        let platform = (f64::from_bits(x) % f64::from_bits(y)).to_bits();
        assert!(
            equal(out[0], reference),
            "libm fmod {x:x} % {y:x}: {:x} vs {reference:x}",
            out[0]
        );
        differences += usize::from(!equal(out[0], platform));
        pairs += 1;
    };
    for &x in &edges {
        for &y in &edges {
            check(x, y);
        }
    }
    let mut seed = 0x75fee21d7a982535u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..1_000_000 {
        check(next(), next());
    }
    eprintln!("fmod libm pairs={pairs} platform differences={differences} (NaNs by class)");
    assert_eq!(differences, 0);
}
