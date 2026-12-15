#![allow(dead_code, unused_imports)]
include!(concat!(
    env!("RUST_TREE"),
    "/store/collection-api/tests/source.rs"
));
use super::{ffi, rng};

pub fn numeric(seed: &mut u64) {
    let mut count = 0;
    let mut run = |s: &str| {
        for (i, t) in [Scalar::Unsigned, Scalar::Signed, Scalar::Number]
            .into_iter()
            .enumerate()
        {
            let expected = convert_one(t, s).map(|v| match v {
                Value::Number(x) => x.to_bits(),
                Value::Unsigned(x) => x,
                Value::Signed(x) => x as u64,
                _ => unreachable!(),
            });
            let mut k = [42];
            let st = ffi::ca_numeric(s.as_bytes(), i as u32 + 1, u64::MAX, &mut k).unwrap();
            let pair = expected.map_or((2, 42), |x| (0, x));
            // Only successful numeric results have float semantics.
            // Failure sentinels, signed zeros and integer bits remain exact.
            if i == 2 && pair.0 == 0 && f64::from_bits(pair.1).is_nan() {
                assert!(st == 0 && f64::from_bits(k[0]).is_nan(), "{t:?} {s:?}");
            } else {
                assert_eq!(pair, (st, k[0]), "{t:?} {s:?}");
            }
            count += 1;
        }
    };
    for s in [
        "",
        "+0",
        "01",
        "-00",
        " 1",
        "1\n",
        ".0",
        "1.",
        "1..0",
        "0e",
        "0eX",
        "0e+",
        "0e--1",
        "0e-.",
        "0ee1",
        "０",
        "0eBAD",
        "-922337203685477580.8e1",
        "184467440737095516150e-1",
        "1e23",
        "1e22",
        "340282366920938463463374607431768211456",
        "3e-324",
        "-2e-324",
        "0.1",
        "1e999999999",
        "1e-999999999",
        "-0.00e999999999",
        "NaN",
        "Infinity",
    ] {
        run(s)
    }
    for _ in 0..2500 {
        let n = rng(seed);
        let f = rng(seed);
        let e = (rng(seed) % 710) as i32 - 370;
        run(&format!("{n}.{f:010}e{e}"));
        run(&format!("{}e{}", *seed, e % 26));
    }
    let mut generated = 0;
    for i in 0..1_000_000 {
        let n = rng(seed);
        let fraction = rng(seed);
        let exponent = (rng(seed) % 850) as i32 - 450;
        let sign = ["", "-", "+", "00", "--", " ", "\r\n", "\0"][(n % 8) as usize];
        let part = ["", ".", "..", ".0", "e-", "E+", ".\n", "０"][(fraction % 8) as usize];
        let raw = match i % 8 {
            0 => format!("{sign}{n}{part}{fraction}"),
            1 => format!("-{n}.{fraction:010}E{exponent:+}"),
            2 => format!("{}e{}", *seed, exponent % 30),
            3 => format!("{sign}0.{fraction}e{exponent}"),
            4 => format!("{}{}", *seed, "0".repeat((n % 78) as usize)),
            5 => format!("{}{}{}", n, part, exponent),
            6 => format!("{}e-{}", *seed, n % 24),
            _ => format!("-{}{}", n, fraction),
        };
        run(&raw);
        generated += 1;
    }
    println!("{generated} generated decimal inputs per scalar");
    for n in [16384, 131072, 1048576] {
        let zeros = "0".repeat(n);
        let nine = "9".repeat(n);
        for s in [
            format!("1e{nine}"),
            format!("1e{zeros}3"),
            format!("0.{zeros}1"),
            format!("0.{zeros}1e{n}"),
            format!("1{zeros}e-{n}"),
            format!("340282366920938463463374607431768211456{zeros}e-{n}"),
            format!("9.{}e-{n}", &nine[1..]),
            nine,
        ] {
            run(&s)
        }
    }
    let at = format!(
        "1.00000000000000011102230246251565404236316680908203125{}",
        "0".repeat(4096)
    );
    run(&at);
    run(&format!("{at}1"));
    run(&format!("{:.0}", f64::MAX));
    println!("{count} numeric conversions");
}
