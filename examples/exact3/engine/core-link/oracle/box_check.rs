// The caller supplies a typed patch and an independently authored value.
// This is important when the spelling has more precision than the row.
use exact_kernel_style::{StyleCodec, StyleId as K, StyleProps, StyleValue as S};
use std::sync::atomic::Ordering;
fn main() {
    let skip = std::env::args().any(|a| a == "--skip");
    let mut seed = 0x15b4_1c7a_112eu64;
    let mut draw = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut patch = StyleProps::default();
    patch.set_dynamic(K::Width, &S::Percent(12.5)).unwrap();
    let mut refused = 0;
    let mut count = 0;
    for _ in 0..1_000_000 {
        let sign = ["", "+", "-", " --", "\u{2002}-", " -+"][draw(6)];
        let int = [
            "",
            "0",
            "21474836",
            "21474837",
            "999999999999999999999",
            "12",
            "001",
        ][draw(7)];
        let frac = ["", ".", ".00", ".47", ".48", ".001", "..0", ".00000000000"][draw(8)];
        let exp = ["", "e-1", "E+05", "e9223372036854775808", "e-999", "e"][draw(6)];
        let end = ["%", "% ", "%%", "%\t", "%\u{3000}", "px", ""][draw(7)];
        let src = format!("{sign}{int}{frac}{exp}{end}");
        let want = probes::probe_lower(1, K::Width, &patch, &src);
        let before = cl_abi::CALLS.load(Ordering::Relaxed);
        let got = if skip {
            want
        } else {
            cl_mixed::probe_lower(1, K::Width, &patch, &src)
        };
        assert_eq!(got, want, "{src:?}");
        if before == cl_abi::CALLS.load(Ordering::Relaxed) {
            println!("K calls missing for box_values::lower");
            std::process::exit(42);
        }
        if got[0] == 0 {
            refused += 1
        }
        count += 1;
    }
    assert!(refused > 0 && refused < count);
    println!("box_values={count} box_refused={refused}");
}
