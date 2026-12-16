
#[test]
fn seeded_comparisons_platform() {
    let mut seed = 0xd671_b48fu32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let alphabet = ['\0', '0', ' ', '}', '{', '\n', 'ß', '失', '🦀', '\u{10ffff}'];
    let mut detail = String::new();
    let mut split = 0;
    for _ in 0..1_000_000 {
        let index = next() % 11;
        let code = if index == 10 { 11 } else { index };
        let value = next();
        let available = next();
        assert_eq!(k::wg_interstage(value, available).unwrap(), value.min(available));
        detail.clear();
        for _ in 0..next() % 37 {
            detail.push(alphabet[next() as usize % alphabet.len()]);
        }
        let size = 4 + next() as usize % 29;
        split += usize::from(size < detail.len());
        assert_eq!(platform_parts(code, value, &detail, size), reference_reason(code, value, &detail));
    }
    let boundary = "x".repeat((1 << 20) - 1) + "🦀" + &"y".repeat(1 << 20);
    for code in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11] {
        assert_eq!(platform_reason(code, u32::MAX, &boundary), reference_reason(code, u32::MAX, &boundary));
    }
    println!("PLATFORM 1000000 {split} {}", boundary.len());
}
