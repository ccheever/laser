mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut ready, mut failed, mut opened) = (0x744778089c4a2d4eu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut op = k::ah_app_begin().unwrap();
        for n in 1..=5 {
            assert_eq!(op, n);
            if n == 3 {
                ready += 1;
                op = k::ah_app_register(op).unwrap();
                continue;
            }
            let ok = seed & (1 << n) != 0;
            op = k::ah_app_reply(op, ok).unwrap();
            if !ok {
                assert_eq!(op, 0);
                failed += 1;
                break;
            }
        }
        if op != 0 {
            assert_eq!(op, 6);
            opened += 1
        }
    }
    println!("1000000 {ready} {failed} {opened}");
}
