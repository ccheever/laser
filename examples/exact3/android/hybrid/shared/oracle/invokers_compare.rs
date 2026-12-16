mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut detached, mut repeats, mut growth) = (0xd56729a9045033fdu64, 0, 0, 0);
    let mut st = [0];
    let mut bank = Vec::new();
    let mut want = Vec::<u32>::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        if seed % 9 == 0 {
            let n = k::ah_invoker_detach(&mut st, bank.len() as u32).unwrap();
            assert_eq!(n as usize, want.len());
            assert_eq!(&bank[..n as usize], want);
            detached += 1;
            want.clear();
        } else {
            let target = if seed % 3 == 0 && !want.is_empty() {
                repeats += 1;
                want[want.len() - 2]
            } else {
                seed as u32
            };
            let command = (seed >> 32) as u32;
            loop {
                let need = k::ah_invoker_defer(&mut st, &mut bank, target, command).unwrap();
                if need == 0 {
                    break;
                }
                assert_eq!(need, want.len() as u64 + 2);
                bank.resize(need as usize, 0);
                growth += 1;
            }
            want.extend([target, command]);
        }
        let n = k::ah_invoker_view(st[0], bank.len() as u32).unwrap();
        assert_eq!(n as usize, want.len());
        assert_eq!(&bank[..n as usize], want);
    }
    println!("1000000 {detached} {repeats} {growth}");
}
