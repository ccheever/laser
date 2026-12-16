include!(concat!(env!("K_ABI"), "/arith_cases.rs"));

pub fn compare() {
    let mut rows = 0;
    let mut numerals = 0;
    let mut dates = 0;
    let mut longest = 0;
    for c in generated(717, 1_000_000) {
        let actual = super::ffi::stdlib_trial(
            c.a.to_bits(),
            c.b.to_bits(),
            c.numeral.as_bytes(),
            c.from.as_bytes(),
            c.to.as_bytes(),
        )
        .unwrap();
        let parsed = exact_stdlib::number::parse_number(&c.numeral).map(canon);
        let diff = |months| exact_stdlib::time::calendar_diff(&c.from, &c.to, months);
        let years = diff(false);
        let months = diff(true);
        assert_eq!(
            (
                actual.max_bits,
                actual.min_bits,
                actual.round_bits,
                actual.parse_bits,
                actual.parse_status,
                actual.years,
                actual.months,
            ),
            (
                canon(exact_stdlib::number::js_max(c.a, c.b)),
                canon(exact_stdlib::number::js_min(c.a, c.b)),
                canon(exact_stdlib::number::js_round(c.a)),
                parsed.unwrap_or(0),
                u32::from(parsed.is_none()),
                years.unwrap_or(-2147483648),
                months.unwrap_or(-2147483648),
            ),
            "case {rows} a={:x} b={:x} numeral={:?} from={} to={}",
            c.a.to_bits(), c.b.to_bits(), c.numeral, c.from, c.to
        );
        rows += 1;
        numerals += usize::from(parsed.is_some());
        dates += usize::from(years.is_some());
        longest = longest.max(c.numeral.len());
    }
    println!("{rows} difftest arithmetic trials matched (six fields, {numerals} parsed numerals, {dates} valid date pairs, longest numeral {longest} bytes)");
}
