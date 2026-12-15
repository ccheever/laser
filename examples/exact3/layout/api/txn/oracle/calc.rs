// Extra differential over binary64 encodings. Use the original table as the
// oracle. This isolates the operation that runs after a bitwise lookup miss.
use exact_layout::{CalcExpression, CalcTable};

fn main() {
    let mut seed = 0xe7ce_6e21_3819_0001u64;
    let mut generate = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let special = [
        0, 1, 0x8000_0000_0000_0000, 0x8000_0000_0000_0001,
        0x7fef_ffff_ffff_ffff, 0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000, 0xfff0_0000_0000_0000,
        0x7ff0_0000_0000_0001, 0xfff0_0000_0000_0001,
        0x7ff8_0000_0000_0000, 0xfff8_0000_0000_0000,
    ];
    let mut tested = 0;
    let mut sanitized = 0;
    for _ in 0..1024 {
        let mut table = CalcTable::default();
        for i in 0..1024 {
            let px = if i < 144 {special[i/12]} else {generate()};
            let frac = if i < 192 {special[i%12]} else {generate()};
            let id = table.insert(CalcExpression {
                px: f64::from_bits(px),
                fraction: f64::from_bits(frac),
                ..Default::default()
            });
            let expected = table.get(id).px;
            let actual = txn_k::la_txn_calc_px(px, frac).unwrap();
            if f64::from_bits(frac).is_infinite() {
                assert!(expected.is_nan() && f64::from_bits(actual).is_nan(),
                        "px={px:x} fraction={frac:x} actual={actual:x}");
                sanitized += 1;
            } else {
                assert_eq!(expected.to_bits(), actual, "px={px:x} fraction={frac:x}");
            }
            tested += 1;
        }
    }
    println!("{tested} {sanitized}");
}
