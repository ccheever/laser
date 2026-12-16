mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut cancelled, mut frames, mut empty) = (0x98738833u32, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let mut st = [0u64; 69];
        let count = (seed % 9) as usize;
        let mut ok = [0u8; 8];
        st[1] = count as u64;
        let mut expected = 0;
        for i in 0..count {
            let code = seed.rotate_left(i as u32 * 4);
            let len = u64::from((code % 13) * 27);
            st[9 + 8 * i] = st[2];
            st[10 + 8 * i] = len;
            st[2] += len;
            if code % 3 == 0 {
                expected += 12;
                cancelled += 1;
            } else {
                ok[i] = 1;
                if len != 0 {
                    expected += 4 + len;
                    frames += 1;
                } else {
                    empty += 1;
                }
            }
        }
        let package = seed % 31;
        let name = seed % 47;
        let args = seed % 63281;
        let bytes = st[2] + 24 + u64::from(package + name + args);
        let words = st[1] * 8 + 13;
        let live = &st[..5 + count * 8];
        assert_eq!(
            k::ah_call_reserve(live, package, name, args).unwrap(),
            words << 32 | bytes
        );
        assert_eq!(k::ah_call_output(live, &ok[..count]).unwrap(), expected);
    }
    println!("1000000 {cancelled} {frames} {empty}");
}
