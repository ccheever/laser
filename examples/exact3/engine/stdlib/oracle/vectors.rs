// The collector calls the real functions from a scratch copy of tests.rs.
// Each call emits a K expression with the observed result as a literal.
use exact_stdlib::{number as n, text as t, time as d};
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes()
            .map(|b| if b.is_ascii_alphanumeric() {
                (b as char).to_string()
            } else {
                format!("\\x{b:02x}")
            })
            .collect::<String>()
    )
}
fn check(expr: String) {
    println!("\tif {expr}: return false")
}
fn js_round(x: f64) -> f64 {
    let r = n::js_round(x);
    check(format!("stdlib_round({})!={}", x.to_bits(), r.to_bits()));
    r
}
fn js_max(a: f64, b: f64) -> f64 {
    let r = n::js_max(a, b);
    check(format!(
        "stdlib_max(a: {}, b: {})!={}",
        a.to_bits(),
        b.to_bits(),
        r.to_bits()
    ));
    r
}
fn js_min(a: f64, b: f64) -> f64 {
    let r = n::js_min(a, b);
    check(format!(
        "stdlib_min(a: {}, b: {})!={}",
        a.to_bits(),
        b.to_bits(),
        r.to_bits()
    ));
    r
}
fn parse_number(x: &str) -> Option<f64> {
    let r = n::parse_number(x);
    check(format!(
        "not stdlib_num_test(s: {}, bits: {})",
        bytes(x),
        r.unwrap_or(f64::NAN).to_bits()
    ));
    r
}
fn at_index(len: usize, x: f64) -> Option<usize> {
    let r = n::at_index(len, x);
    check(format!(
        "not stdlib_expect(r: stdlib_at_index(length: {len}, bits: {}), code: {}, value: {})",
        x.to_bits(),
        r.is_none() as u8,
        r.unwrap_or(0)
    ));
    r
}
fn range_count(x: f64) -> Result<usize, bool> {
    let r = n::range_count(x);
    let v = match r {
        Ok(usize::MAX) => "as_u64(STDLIB_MAX)".into(),
        Ok(n) if n > u32::MAX as usize => format!("stdlib_target_count({n})"),
        _ => r.unwrap_or(0).to_string(),
    };
    check(format!(
        "not stdlib_expect(r: stdlib_range_count({}), code: {}, value: {v})",
        x.to_bits(),
        r.err().map_or(0, |v| 1 + v as u8)
    ));
    r
}
fn trim(s: &str) -> &str {
    let r = t::trim(s);
    let i = r.as_ptr() as usize - s.as_ptr() as usize;
    check(format!(
        "not stdlib_slice(r: stdlib_trim({}), lo: {i}, hi: {})",
        bytes(s),
        i + r.len()
    ));
    r
}
fn length(s: &str) -> usize {
    let r = t::length(s);
    check(format!(
        "not stdlib_expect(r: stdlib_length({}), code: 0, value: {r})",
        bytes(s)
    ));
    r
}
fn case(s: &str, n: usize, upper: bool) -> Option<String> {
    let r = if upper {
        t::uppercase_bounded(s, n)
    } else {
        t::lowercase_bounded(s, n)
    };
    check(format!(
        "not stdlib_case_test(s: {}, upper: {upper}, cap: {n}, expected: {}, valid: {})",
        bytes(s),
        bytes(r.as_deref().unwrap_or("")),
        r.is_some()
    ));
    r
}
fn lowercase_bounded(s: &str, n: usize) -> Option<String> {
    case(s, n, false)
}
fn uppercase_bounded(s: &str, n: usize) -> Option<String> {
    case(s, n, true)
}
fn iso_date(s: &str) -> Option<(i64, i64, i64)> {
    let r = d::iso_date(s);
    let (y, m, k) = r.unwrap_or_default();
    check(format!(
        "not stdlib_date_test(r: stdlib_iso_date({}), y: {y}, m: {m}, d: {k})",
        bytes(s)
    ));
    r
}
fn calendar_diff(a: &str, b: &str, m: bool) -> Option<i64> {
    let r = d::calendar_diff(a, b, m);
    check(format!(
        "stdlib_calendar_diff(a: {}, b: {}, months: {m})!={}",
        bytes(a),
        bytes(b),
        r.unwrap_or(-2147483648)
    ));
    r
}
fn wall_ms(x: f64, y: f64) -> Option<f64> {
    let r = d::wall_ms(x, y);
    check(format!(
        "stdlib_wall_ms(epoch: {}, offset: {})!={}",
        x.to_bits(),
        y.to_bits(),
        r.unwrap_or(f64::NAN).to_bits()
    ));
    r
}
fn format_time(x: f64, y: f64, two: bool) -> String {
    let r = d::format_time(x, y, two);
    check(format!(
        "not stdlib_time_test(epoch: {}, offset: {}, two: {two}, expected: {})",
        x.to_bits(),
        y.to_bits(),
        bytes(&r)
    ));
    r
}
fn main() {
    harvest();
    println!("pub fn test_stdlib_seed() -> bool:");
    for cp in [
        0x277, 0x27c, 0xa7dd, 0xa7e2, 0xab4b, 0xab4c, 0xab6c, 0xab6d, 0x1df95,
    ]
    .into_iter()
    .chain(0x1df40..=0x1df7f)
    {
        let s = char::from_u32(cp).unwrap().to_string();
        case(&s, 12, true);
        case(&s, 12, false);
    }
    println!("\treturn true\npub fn test_stdlib_bounds() -> bool:");
    for cp in [
        8, 9, 13, 14, 32, 160, 5760, 8191, 8192, 8202, 8203, 8232, 8233, 8239, 8287, 12288, 65279,
        65280,
    ] {
        check(format!(
            "stdlib_space({cp})!={}",
            t::is_js_space(char::from_u32(cp).unwrap())
        ));
    }
    for a in [
        0.,
        -0.,
        1.,
        -1.,
        0.5,
        -0.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        2f64.powi(52),
        2f64.powi(63),
        2f64.powi(64),
    ] {
        for b in [0., -0., -1., 1., f64::NAN] {
            js_min(a, b);
            js_max(a, b);
        }
        js_round(a);
        at_index(1, a);
        at_index(0, a);
        let _ = range_count(a);
        wall_ms(a, 0.);
        wall_ms(0., a);
    }
    for s in [
        "1900-02-29",
        "2000-02-29",
        "1904-02-29",
        "2000-02-30",
        "2001-11-31",
        "1999-10-31",
        "1900-00-01",
        "1900-01-00",
        "1900-13-01",
        "1900-01-32",
        "0000-12-31",
        "2000-02:01",
        "2000-0:-01",
        "2000/02-01",
        "1999-0/-01",
        "1969-12-31",
        "0001-01-01",
        "2000-03-01",
        "2022-04-31",
        "2022-06-31",
        "2022-09-31",
        "2022-01-01",
        "2022-01-31",
        "2021-01-01",
        "2021-01-31",
        "2023-01-01",
    ] {
        iso_date(s);
        check(format!(
            "stdlib_iso_day({})!={}",
            bytes(s),
            d::iso_day(s).unwrap_or(-2147483648)
        ));
        for m in [false, true] {
            calendar_diff("2022-01-01", s, m);
            calendar_diff(s, "2022-01-01", m);
        }
    }
    for x in [
        -62135596800001.,
        -62135596800000.,
        253402300799999.,
        253402300800000.,
        0.,
        -1.,
        36000000.,
        43200000.,
        86399999.,
    ] {
        wall_ms(x, 0.);
        format_time(x, 0., false);
        format_time(x, 0., true);
    }
    for y in [-1081., -1080.5, -1080., -1e-15, 1080., 1080.5, 1081.] {
        wall_ms(0., y);
        format_time(0., y, false);
    }
    for v in [
        "", " \t", "12", "0e88", "0e-5", "1e309", "-0", "1e-999", "1E-999", "nan", "inf", " 1 ",
        "+.5", "1x",
    ] {
        parse_number(v);
    }
    for v in [
        "1.0", "-0.5", "1e-325", "1e+0000", "1e999", "1E-323", "0", "9e-324", "1e+", "1e", "2E2x",
        "-Inf", "x", "NaN", "1:", "1.2.3", "1/", "1e:", "1e/",
    ] {
        parse_number(&format!("{}{}", "0".repeat(801), v));
    }
    println!("\treturn true\npub fn test_stdlib_more() -> bool:");
    js_max(1., f64::INFINITY);
    js_max(1., f64::NEG_INFINITY);
    parse_number("9e-9999");
    let mut seed = 2317u64;
    for _ in 0..8 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = f64::from_bits(seed);
        js_round(x);
        js_max(x, -1.0);
        js_min(x, 0.5);
        parse_number(&format!("{}e-12", seed));
        at_index(50, x);
        let s = format!("{:04}-02-29", seed % 10000);
        check(format!(
            "stdlib_iso_day({})!={}",
            bytes(&s),
            d::iso_day(&s).unwrap_or(-2147483648)
        ));
        format_time((seed % 86400000) as f64, -90.0, false);
        case(&format!("Σ{seed}ß"), 32, true);
    }
    for s in ["1e-324", "1.7976931348623157e308", "-0e99999", "5e-324"] {
        parse_number(s);
    }
    println!("\treturn true");
}
