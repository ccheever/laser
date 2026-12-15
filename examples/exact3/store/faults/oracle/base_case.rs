// The vendored base text table (vendor/base/006) is exported by this crate's
// library: base_case on every Unicode scalar against this rustc's
// str::to_uppercase and str::to_lowercase (AUDIT round 2, finding 12; R7, R13).
include!(env!("KABI"));
fn main() {
    let (mut scalars, mut differ) = (0u32, Vec::new());
    let mut dst = vec![0u8; 64];
    for c in (0..=0x10FFFFu32).filter_map(char::from_u32) {
        let s = c.to_string();
        for upper in [false, true] {
            let want = if upper { s.to_uppercase() } else { s.to_lowercase() };
            let n = base_case(s.as_bytes(), upper, &mut dst).unwrap();
            if n < 0 || dst[..n as usize] != *want.as_bytes() {
                differ.push(format!("U+{:04X} {}", c as u32, if upper { "upper" } else { "lower" }));
            }
        }
        scalars += 1;
    }
    assert!(differ.is_empty(), "{} differ, first {:?}", differ.len(), &differ[..differ.len().min(10)]);
    println!("base_case matched rustc on all {scalars} scalars, both cases");
}
