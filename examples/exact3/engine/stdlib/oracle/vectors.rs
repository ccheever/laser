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
