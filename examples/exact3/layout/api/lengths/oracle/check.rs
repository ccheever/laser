use exact_layout::*;
use std::io::{self, Write};
fn record(src: &[u32], dst: &[u32]) {
    let mut w = io::stdout().lock();
    for x in [src.len() as u32, dst.len() as u32]
        .iter()
        .chain(src)
        .chain(dst)
    {
        w.write_all(&x.to_le_bytes()).unwrap();
    }
}
mod decimal;
use decimal::percent;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--selection") {
        return selection();
    }
    arithmetic();
    extra();
    let inputs = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for s in inputs.lines().chain([
        "",
        "0",
        "00.00",
        ".",
        "-",
        ".e",
        "aE2",
        "+2.3.4",
        "42e+",
        "e1",
        "1E999999999999",
        "1e2147483648",
        "1e-2147483648",
        "1.000e-2147483647",
        "1e2147483647",
        "10000e2147483647",
        "1.2e+3",
        "-.2",
        "-0.00",
        "+1.",
        "000000000000000000002",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "92233720368547758070",
        "99999999999999999999",
        "1e-4e5",
        "1%",
        "３",
    ]) {
        let mut src = vec![1];
        src.extend(s.bytes().map(u32::from));
        let mut dst = [0; 4];
        match s.parse::<AuthoredPercentage>() {
            Ok(p) => dst[1..].copy_from_slice(&percent(p)),
            Err("percentage exponent") => dst[0] = 1,
            Err("percentage number") => dst[0] = 2,
            Err("percentage precision") => dst[0] = 3,
            _ => unreachable!(),
        }
        record(&src, &dst)
    }
}
fn split(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}
fn bits(x: f64) -> [u32; 2] {
    split(if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    })
}
fn arithmetic() {
    let mut seed = 0x9ded145f23u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let mut terms: Vec<_> = [
        "0",
        "1",
        "-1",
        "45",
        "-25.00",
        "8e80",
        "8e-80",
        "1e41",
        "1e40",
        "1e-36",
        "1e-37",
        "1e-308",
        "1e-305",
        "1e308",
        "19",
        "30",
        "-9223372036854775807",
        "9223372036854775807",
        "0.1",
        "1e20",
        "1e21",
        "1e-2147483648",
        "1e2147483647",
        "10000e2147483647",
        "-92233720368547758e2",
        "92233720368547758e2",
        "922337203685477581e1",
        "-922337203685477581e1",
        "1e2",
        "-1e2",
    ]
    .iter()
    .map(|s| s.parse::<AuthoredPercentage>().unwrap())
    .collect();
    for _ in 0..96 {
        terms.push(
            format!("{}e{}", next() as i64, (next() % 81) as i32 - 40)
                .parse()
                .unwrap(),
        );
    }
    // With a 10^19 denominator these remainders straddle the unsigned
    // conversion at 2^63. The third pair produces 2^63 + 1.
    let boundary = terms.len();
    terms.push("1e-17".parse().unwrap());
    for (i, p) in terms.iter().copied().enumerate() {
        let pairs = if i == boundary {
            vec![(1, i64::MAX), (-1, i64::MIN), (3, 3074457345618258603)]
        } else if i < 30 {
            vec![
                (0, 1),
                (1, -1),
                (-1, 1),
                (i32::MIN, i64::MIN),
                (i32::MAX, i64::MAX),
                (6400, 3),
            ]
        } else {
            vec![(next() as i32, next() as i64)]
        };
        for (b, count) in pairs {
            let other = if i == 23 {
                terms[21]
            } else if count == 1 {
                p
            } else {
                terms[2]
            };
            let mut src = vec![2];
            src.extend(percent(p));
            src.push(b as u32);
            src.extend(split(count as u64));
            src.extend(percent(other));
            let basis = LayoutUnit::from_raw(b);
            let (w, f) = p.sum_against(basis, count);
            let mut dst = vec![];
            dst.extend(split(w as u64));
            dst.extend(split((w >> 64) as u64));
            dst.extend(bits(f));
            dst.extend(bits(p.fraction()));
            let sum = p.checked_add(other);
            dst.extend([p.is_zero() as u32, sum.is_some() as u32]);
            dst.extend(percent(sum.unwrap_or_default()));
            dst.extend(percent(p.negated()));
            dst.extend(percent(AuthoredPercentage::from_basis_points(b)));
            dst.push(
                resolve_length(
                    LengthValue::AuthoredPercent(p),
                    Some(basis),
                    &CalcTable::default(),
                )
                .unwrap()
                .unwrap()
                .raw() as u32,
            );
            dst.extend(bits(
                CalcExpression {
                    percent: p,
                    ..Default::default()
                }
                .at(basis)
                    * 64.,
            ));
            record(&src, &dst);
        }
    }
}
include!("extra.rs");
