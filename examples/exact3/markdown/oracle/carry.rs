// Compare the last increment in stock Offsets::new at the two sides of
// overflow without allocating a four-billion-entry table.
include!("adapter/limits.rs");
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let checks = std::env::args().nth(1).unwrap() == "yes";
    for ch in ['a', '🐚'] {
        for end in [u32::MAX as u64, u32::MAX as u64 + 1] {
            let mut units = (end - ch.len_utf16() as u64) as u32;
            let stock = std::panic::catch_unwind(move || {
                units += ch.len_utf16() as u32;
                units
            });
            let port = std::panic::catch_unwind(|| {
                apply_carry(end >> 32);
                end as u32
            });
            assert_eq!(stock.as_ref().ok(), port.as_ref().ok());
            assert_eq!(port.is_err(), checks && end > u32::MAX as u64);
        }
    }
    println!(
        "matched prefix overflow checks={checks} debug={}",
        cfg!(debug_assertions)
    );
}
