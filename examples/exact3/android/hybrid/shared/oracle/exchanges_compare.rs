mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut queued, mut released, mut refused) = (0xc7f75a35be4deec2u64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut st = [0; 26];
        st[1] = seed % 9;
        let mut pending = 0;
        for i in 0..st[1] as usize {
            let code = seed.rotate_left(i as u32) % 3;
            st[4 + 3 * i] = code;
            if code != 0 {
                pending += 1
            }
            if code == 2 {
                released += 1
            }
        }
        let size = k::ah_exchange_size(st[1]).unwrap();
        assert_eq!(size, 5 + 3 * st[1]);
        if seed % 19 == 0 && st[1] > 0 {
            st[4] = 3;
            assert_eq!(k::ah_exchange_pending(&st).unwrap(), u64::MAX);
            refused += 1;
        } else {
            queued += pending;
            assert_eq!(k::ah_exchange_pending(&st).unwrap(), pending)
        }
    }
    println!("1000000 {queued} {released} {refused}");
}
