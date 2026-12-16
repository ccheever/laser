mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut starts, mut drops, mut reordered, mut growth) =
        (0xccc28eee30140404u64, 0, 0, 0, 0);
    let mut st = [0; 2];
    let (mut bytes, mut bank) = (Vec::new(), Vec::new());
    let mut want = Vec::<(u64, u64, u32, [u64; 6], Vec<u8>)>::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        if want.is_empty() || (seed % 2 == 0 && want.len() < 32) {
            let kind = (seed % 9) as u32;
            let mut payload = [seed, 2, 3, 4, 5, seed.rotate_right(3)];
            let mut data = Vec::new();
            if kind == 8 {
                let b = (seed >> 16) & 1;
                payload = [1, b, 2, 2, b, 0];
                data.extend_from_slice(&seed.to_ne_bytes()[..(5 + b) as usize]);
                reordered += 1;
            }
            let mut key = [0];
            loop {
                let need = k::ah_commit_keep(
                    &mut st, &mut bank, &mut bytes, seed, kind, &payload, &data, &mut key,
                )
                .unwrap();
                if need == 0 {
                    break;
                }
                assert_eq!(need >> 32, (want.len() as u64 + 1) * 10);
                assert_eq!(need as u32, st[1] + data.len() as u32);
                bank.resize((need >> 32) as usize, 0);
                bytes.resize(need as u32 as usize, 0);
                growth += 1;
            }
            let id = want.last().map_or(1, |r| r.0 + 1);
            assert_eq!(key[0], id);
            want.push((id, seed, kind, payload, data));
            starts += 1;
        } else {
            let rank = (seed >> 32) as usize % want.len();
            let (id, node, kind, p, data) = want.remove(rank);
            let mut row = [0; 10];
            assert!(k::ah_commit_view(&st, &bank, id, &mut row).unwrap());
            assert_eq!((row[0], row[1]), (node, u64::from(kind)));
            assert_eq!(row[2..8], p);
            assert_eq!(&bytes[row[8] as usize..row[9] as usize], data);
            assert!(k::ah_commit_retire(&mut st, &mut bank, &mut bytes, id).unwrap());
            assert!(!k::ah_commit_view(&st, &bank, id, &mut row).unwrap());
            drops += 1;
        }
        assert_eq!(st[0] as usize, want.len());
        assert_eq!(
            st[1] as usize,
            want.iter().map(|r| r.4.len()).sum::<usize>()
        );
    }
    println!("1000000 {starts} {drops} {reordered} {growth}");
}
