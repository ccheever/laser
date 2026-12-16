mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut resets, mut faces, mut absent) = (0x9fe0c71a0b67842cu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let kind = seed as u32 % 3;
        let live = seed & 4 == 0;
        let mut op = k::ah_tier_request(kind, live).unwrap();
        if live && kind < 2 {
            if kind == 0 {
                resets += 1
            } else {
                faces += 1
            }
            assert_eq!(op, 1 + 2 * kind);
            op = k::ah_tier_reply(op).unwrap();
            assert_eq!(op, 2 + 2 * kind);
            op = k::ah_tier_reply(op).unwrap();
        } else {
            absent += 1
        }
        assert_eq!(op, 0);
    }
    println!("1000000 {resets} {faces} {absent}");
}
