mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut drains, mut ignored, mut growth) = (0x524ec718a928cdefu64, 0, 0, 0);
    let mut st = [9];
    let mut ids = Vec::new();
    let mut want = Vec::new();
    assert!(k::ah_cancel_init(&mut st).unwrap());
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        if seed % 13 == 0 {
            let mut out = vec![0; ids.len()];
            let n = k::ah_cancel_take(&mut st, &ids, &mut out).unwrap();
            assert_eq!(n, want.len() as u64);
            assert_eq!(&out[..n as usize], want);
            drains += 1;
            want.clear();
        } else {
            let publish = seed % 5 != 1;
            let id = seed.rotate_left(11);
            loop {
                let need = k::ah_cancel_enqueue(&mut st, &mut ids, id, publish).unwrap();
                if need == 0 {
                    break;
                }
                assert_eq!(need, ids.len() as u64 + 1);
                ids.resize(need as usize, 0);
                growth += 1;
            }
            if publish {
                want.push(id);
            } else {
                ignored += 1;
            }
        }
        assert_eq!(st[0] as usize, want.len());
        assert_eq!(&ids[..want.len()], want);
    }
    println!("1000000 {drains} {ignored} {growth}");
}
