mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let mut seed = 0x9e3779b97f4a7c15u64;
    let (mut accepted, mut missing, mut negative) = (0, 0, 0);
    for step in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mode = step % 5;
        let handle = if seed % 17 == 0 { 0 } else { seed };
        let a = if seed % 7 == 1 {
            0
        } else {
            seed.rotate_left(27)
        };
        let b = if seed % 11 == 2 {
            0
        } else {
            seed.rotate_left(3)
        };
        let c = seed.rotate_left(47) as i32;
        let want = handle != 0
            && match mode {
                0 => true,
                1 => (a as i64) > 0 && (b as i64) >= 0 && c >= 0,
                2 => (a as i64) >= 0,
                3 => a != 0,
                4 => a != 0 && b != 0,
                _ => unreachable!(),
            };
        let ok = k::ah_handle_dispatch(handle, mode, a, b, c as u64).unwrap();
        assert_eq!(ok, want);
        if ok {
            accepted += 1
        }
        if handle == 0 {
            missing += 1
        }
        if ok && (handle as i64) < 0 {
            negative += 1
        }
    }
    println!("1000000 {accepted} {missing} {negative}");
}
