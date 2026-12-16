mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut popped, mut withheld, mut growth) = (0x36b8c5a67c7c97e1u64, 0, 0, 0);
    let mut want = Vec::new();
    let mut bank = Vec::new();
    let mut st = [0];
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        if seed % 5 < 2 || want.len() > 96 {
            let answer = k::ah_walk_next(&mut st, &bank).unwrap();
            assert_eq!(answer, want.pop().map_or(0, |n| u64::from(n) + 1));
            popped += 1;
        } else {
            let ids = [
                seed as u32,
                (seed >> 32) as u32,
                seed.rotate_right(12) as u32,
            ];
            let src = &ids[..(seed >> 26) as usize % 4];
            let action = seed as u32 & 7;
            let mask = 1 << ((seed >> 19) % 3);
            loop {
                let need = k::ah_walk_append(&mut st, &mut bank, src, action, mask).unwrap();
                if need == 0 {
                    break;
                }
                assert_eq!(need as usize, want.len() + src.len());
                bank.resize(need as usize, 0);
                growth += 1;
            }
            if action & mask != 0 {
                want.extend_from_slice(src)
            } else {
                withheld += 1
            }
        }
        let n = k::ah_walk_view(st[0], bank.len() as u32).unwrap();
        assert_eq!(n as usize, want.len());
        assert_eq!(&bank[..n as usize], want);
    }
    println!("1000000 {popped} {withheld} {growth}");
}
