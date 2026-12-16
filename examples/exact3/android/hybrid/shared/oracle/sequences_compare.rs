mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut skipped, mut decoded, mut accepted) = (0x17ed84b67cf084eeu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut op = k::ah_sample_next(0, (seed % 2) as u32).unwrap();
        if seed % 2 == 0 {
            skipped += 1;
            assert_eq!(op, 0);
            continue;
        }
        assert_eq!(op, 1);
        op = k::ah_sample_next(op, ((seed >> 2) % 2) as u32).unwrap();
        if seed & 4 == 0 {
            assert_eq!(op, 3);
            continue;
        }
        decoded += 1;
        assert_eq!(op, 2);
        let verdict = (seed >> 8) % 22;
        op = k::ah_sample_next(op, verdict as u32).unwrap();
        if verdict == 0 {
            accepted += 1;
            assert_eq!(op, 4)
        } else {
            assert_eq!(op, 3)
        }
    }
    println!("1000000 {skipped} {decoded} {accepted}");
}
