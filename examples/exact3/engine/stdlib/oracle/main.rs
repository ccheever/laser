include!(concat!(env!("K_ABI"), "/stdlib.rs"));
include!(concat!(
    env!("EXACT3_DIR"),
    "/engine/wire/oracle/measure.rs"
));
use exact_stdlib::{number::*, text::*, time::*};
fn parse(s: &str) -> Option<u64> {
    let d = ffi::stdlib_parse_number(s.as_bytes()).unwrap();
    assert!(d.status <= 1);
    (d.status == 0).then_some(d.value)
}
fn check_case(s: &str, cap: usize) {
    let mut buf = vec![0; s.len() * 4 + 16];
    for upper in [false, true] {
        let want = if upper {
            uppercase_bounded(s, cap)
        } else {
            lowercase_bounded(s, cap)
        };
        let r = ffi::stdlib_case(s.as_bytes(), upper, cap as _, &mut buf).unwrap();
        assert!(r.status <= 1);
        assert_eq!(
            want.as_deref().map(str::as_bytes),
            (r.status == 0).then_some(&buf[..r.value as usize]),
            "case {s:?}"
        );
    }
}
fn compare_bits(got: u64, want: u64) {
    if f64::from_bits(want).is_nan() {
        assert!(f64::from_bits(got).is_nan())
    } else {
        assert_eq!(got, want)
    }
}
#[allow(dead_code)]
mod trials {
    include!(concat!(env!("EXACT3_DIR"), "/engine/stdlib/oracle/trials.rs"));
}
fn main() {
    let inputs = [" 2.5e2 ", "-0.002", "1.7976931348623157e308", "1e-400"];
    if measure(|k| {
        let mut hash = 0u64;
        for i in 0..100000 {
            let s = black_box(inputs[i % 4]);
            let bits = if k {
                parse(s)
            } else {
                parse_number(s).map(f64::to_bits)
            };
            hash = hash.wrapping_mul(31).wrapping_add(bits.unwrap_or(1));
        }
        hash
    }) {
        return;
    }
    let mut chunk = String::new();
    let mut total = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        total += 1;
        assert_eq!(ffi::stdlib_space(c as _).unwrap(), is_js_space(c));
        chunk.push(c);
        chunk.push(' ');
        if chunk.len() > 8192 {
            check_case(&chunk, usize::MAX);
            chunk.clear()
        }
    }
    check_case(&chunk, usize::MAX);
    println!("{total} scalar space checks and both full case maps matched");
    for s in ["AΣ", "ΙΣ́", "ÉΣ\u{345}Z", "ΣΣΣ", "İßﬁ", "", "AΣ'́B"] {
        for n in 0..20 {
            check_case(s, n)
        }
    }
    for s in [
        format!("0.{}1e655360", "0".repeat(65535)),
        format!("1.{}1", "0".repeat(900)),
        format!("0.{}1e70001", "0".repeat(70000)),
    ] {
        assert_eq!(parse(&s), parse_number(&s).map(f64::to_bits));
    }
    trials::compare();
    let mut seed = 52u64;
    let edges = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
    ];
    let mut rows = 0;
    for i in 0..1_000_049 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let edge = i >= 1_000_000;
        let x = if edge {
            edges[(i - 1_000_000) / 7]
        } else {
            f64::from_bits(seed)
        };
        let seed = x.to_bits();
        let y = if edge {
            edges[(i - 1_000_000) % 7]
        } else {
            f64::from_bits(seed.rotate_left(7))
        };
        compare_bits(ffi::stdlib_round(seed).unwrap(), js_round(x).to_bits());
        compare_bits(
            ffi::stdlib_max(seed, y.to_bits()).unwrap(),
            js_max(x, y).to_bits(),
        );
        compare_bits(
            ffi::stdlib_min(seed, y.to_bits()).unwrap(),
            js_min(x, y).to_bits(),
        );
        let n = if i % 2 == 0 { seed } else { seed % 1024 };
        let r = ffi::stdlib_at_index(n, seed).unwrap();
        assert_eq!(
            (r.status == 0).then_some(r.value as usize),
            at_index(n as _, x)
        );
        let c = ffi::stdlib_range_count(seed).unwrap();
        assert_eq!(
            if c.status == 0 {
                Ok(c.value as usize)
            } else {
                Err(c.status == 2)
            },
            range_count(x)
        );
        let text = if i % 7 == 0 {
            format!("😀{x}")
        } else {
            format!(
                "\u{feff}{}.{}e{} ",
                seed,
                seed >> 10,
                (seed % 720) as i64 - 360
            )
        };
        assert_eq!(
            parse(&text),
            parse_number(&text).map(f64::to_bits),
            "{text}"
        );
        let r = ffi::stdlib_trim(text.as_bytes()).unwrap();
        assert_eq!(&text[r.start as usize..r.end as usize], trim(&text));
        assert_eq!(
            ffi::stdlib_length(text.as_bytes()).unwrap().value,
            length(&text) as u64
        );
        let s = format!(
            "{:04}-{:02}-{:02}",
            seed % 10000,
            (seed >> 12) % 14,
            (seed >> 18) % 33
        );
        let a = ffi::stdlib_iso_date(s.as_bytes()).unwrap();
        assert_eq!(
            (a.day != 0).then_some((a.year, a.month, a.day)),
            iso_date(&s)
        );
        assert_eq!(
            ffi::stdlib_iso_day(s.as_bytes()).unwrap(),
            iso_day(&s).unwrap_or(-2147483648)
        );
        assert_eq!(
            ffi::stdlib_calendar_diff(s.as_bytes(), b"2024-02-29", i % 2 == 0).unwrap(),
            calendar_diff(&s, "2024-02-29", i % 2 == 0).unwrap_or(-2147483648)
        );
        let epoch = if edge || i % 3 == 0 {
            x
        } else {
            (seed % 320000000000000) as f64 - 63000000000000.5
        };
        let offset = if edge {
            y
        } else {
            ((seed >> 17) % 22000) as f64 / 10. - 1100.
        };
        let wall = ffi::stdlib_wall_ms(epoch.to_bits(), offset.to_bits()).unwrap();
        compare_bits(wall, wall_ms(epoch, offset).unwrap_or(f64::NAN).to_bits());
        let mut buf = [0; 8];
        let n = ffi::stdlib_format_time(epoch.to_bits(), offset.to_bits(), i % 2 == 0, &mut buf)
            .unwrap();
        assert_eq!(
            &buf[..n as usize],
            format_time(epoch, offset, i % 2 == 0).as_bytes()
        );
        rows += 1;
    }
    println!("{rows} seeded and boundary rows of 13 numeric, text and calendar comparisons matched")
}
