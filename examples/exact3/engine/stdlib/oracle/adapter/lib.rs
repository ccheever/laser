include!(concat!(env!("K_ABI"), "/stdlib.rs"));
pub mod number {
    use super::ffi::*;
    pub fn js_round(x: f64) -> f64 {
        f64::from_bits(stdlib_round(x.to_bits()).unwrap())
    }
    pub fn js_min(a: f64, b: f64) -> f64 {
        f64::from_bits(stdlib_min(a.to_bits(), b.to_bits()).unwrap())
    }
    pub fn js_max(a: f64, b: f64) -> f64 {
        f64::from_bits(stdlib_max(a.to_bits(), b.to_bits()).unwrap())
    }
    pub fn parse_number(s: &str) -> Option<f64> {
        let r = stdlib_parse_number(s.as_bytes()).unwrap();
        (r.status == 0).then_some(f64::from_bits(r.value))
    }
    pub fn range_count(x: f64) -> Result<usize, bool> {
        let r = stdlib_range_count(x.to_bits()).unwrap();
        if r.status == 0 {
            Ok(r.value as usize)
        } else {
            Err(r.status == 2)
        }
    }
    pub fn at_index(n: usize, x: f64) -> Option<usize> {
        let r = stdlib_at_index(n as u64, x.to_bits()).unwrap();
        (r.status == 0).then_some(r.value as usize)
    }
}
pub mod time {
    use super::ffi::*;
    pub fn iso_date(s: &str) -> Option<(i64, i64, i64)> {
        let r = stdlib_iso_date(s.as_bytes()).unwrap();
        (r.day != 0).then_some((r.year, r.month, r.day))
    }
    pub fn iso_day(s: &str) -> Option<i64> {
        let r = stdlib_iso_day(s.as_bytes()).unwrap();
        (r != -2147483648).then_some(r)
    }
    pub fn calendar_diff(a: &str, b: &str, m: bool) -> Option<i64> {
        let r = stdlib_calendar_diff(a.as_bytes(), b.as_bytes(), m).unwrap();
        (r != -2147483648).then_some(r)
    }
    pub fn wall_ms(x: f64, o: f64) -> Option<f64> {
        let r = f64::from_bits(stdlib_wall_ms(x.to_bits(), o.to_bits()).unwrap());
        (!r.is_nan()).then_some(r)
    }
    pub fn format_time(x: f64, o: f64, two: bool) -> String {
        let mut dst = [0; 8];
        let n = stdlib_format_time(x.to_bits(), o.to_bits(), two, &mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }
}
pub mod text {
    use super::ffi::*;
    pub fn length(s: &str) -> usize {
        stdlib_length(s.as_bytes()).unwrap().value as usize
    }
    pub fn trim(s: &str) -> &str {
        let r = stdlib_trim(s.as_bytes()).unwrap();
        &s[r.start as usize..r.end as usize]
    }
    pub fn is_js_space(c: char) -> bool {
        stdlib_space(c as u32).unwrap()
    }
    fn case(s: &str, upper: bool, n: usize) -> Option<String> {
        let call = |dst: &mut [u8]| stdlib_case(s.as_bytes(), upper, n as u64, dst).unwrap();
        let r = call(&mut []);
        if r.status == 1 {
            return None;
        }
        let mut v = vec![0; r.value as usize];
        assert_eq!(call(&mut v).status, 0);
        Some(String::from_utf8(v).unwrap())
    }
    pub fn lowercase_bounded(s: &str, n: usize) -> Option<String> {
        case(s, false, n)
    }
    pub fn uppercase_bounded(s: &str, n: usize) -> Option<String> {
        case(s, true, n)
    }
}
#[cfg(test)]
mod tests;
