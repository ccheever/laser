mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut resumed, mut direct, mut absent) = (0x9519ae3ff43c1102u64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let script = if seed % 3 == 0 { 0 } else { seed };
        let request = seed.rotate_left(21);
        let mut out = [0; 2];
        let data = seed & 1 != 0;
        let route = k::ah_local_resume(&[8, script, request], data, &mut out).unwrap();
        assert_eq!(out, [script, request]);
        let base = if script == 0 {
            direct += 1;
            1
        } else {
            resumed += 1;
            3
        };
        if !data {
            absent += 1
        }
        assert_eq!(route, base + u32::from(!data));
    }
    println!("1000000 {resumed} {direct} {absent}");
}
