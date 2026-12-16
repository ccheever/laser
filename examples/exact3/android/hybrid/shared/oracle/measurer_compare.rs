mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut created, mut failed, mut cleanup) = (0x33128d5abfc65541u64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mode = (seed % 5) as u32;
        let inline = seed & 8 != 0;
        let runs = seed & 16 != 0;
        let vm = seed & 32 != 0;
        let method = seed & 64 != 0;
        let arr = seed & 128 != 0;
        let clear = seed & 256 != 0;
        let named = if inline { 3 } else { 4 };
        let want: &[u32] = match mode {
            1 if !vm => &[1, 0],
            1 if !method => &[1, 2, named, 5, 0],
            1 if !arr => &[1, 2, named, 6, 7, 0],
            1 => {
                created += 1;
                &[1, 2, named, 6, 7, 8, 9, 10, 11]
            }
            2 => {
                cleanup += 1;
                &[12, 13, 14]
            }
            3 if !inline || !runs => &[19, 20, 21],
            3 if !clear => {
                failed += 1;
                &[15, 16, 17, 18, 0]
            }
            3 => &[15, 16, 19, 20, 21],
            _ => &[0],
        };
        let mut op = k::ah_jm_begin(mode, inline, runs).unwrap();
        assert_eq!(op, want[0]);
        for &next in &want[1..] {
            let ok = match op {
                1 => vm,
                3 | 4 => method,
                7 => arr,
                16 => clear,
                _ => seed & 512 != 0,
            };
            op = k::ah_jm_complete(op, inline, ok).unwrap();
            assert_eq!(op, next);
        }
    }
    println!("1000000 {created} {failed} {cleanup}");
}
