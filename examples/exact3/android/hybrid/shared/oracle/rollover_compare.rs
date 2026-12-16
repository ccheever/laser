mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut inserted, mut replaced, mut overflows) = (0, 0, 0);
    for seed in 0..1_000_000u64 {
        let id = (seed % 33).wrapping_sub(16);
        let checked = seed & 1 == 0;
        let mut want = std::collections::BTreeSet::from([0, 1, 4, u64::MAX - 2, u64::MAX]);
        if seed & 2 == 0 {
            want.remove(&u64::MAX);
        }
        let mut ids: Vec<_> = want.iter().copied().collect();
        let mut reply = [99, 99];
        let mut st = [id, ids.len() as u64];
        let code = k::ah_exchange_issue(&mut st, &mut ids, checked, &mut reply).unwrap();
        if checked && id.checked_add(1).is_none() {
            assert_eq!(code, 4);
            assert_eq!(st, [id, want.len() as u64]);
            assert_eq!(reply, [99, 99]);
            overflows += 1;
        } else {
            if want.insert(id) {
                assert_eq!(code, 3);
                assert_eq!(reply, [id, want.len() as u64]);
                assert_eq!(st, [id, ids.len() as u64]);
                ids.push(0);
                assert_eq!(
                    k::ah_exchange_issue(&mut st, &mut ids, checked, &mut reply).unwrap(),
                    1
                );
                inserted += 1;
            } else {
                assert_eq!(code, 2);
                replaced += 1;
            }
            assert_eq!(reply, [id, want.range(..=id).count() as u64]);
            assert_eq!(st, [id.wrapping_add(1), want.len() as u64]);
        }
        assert!(ids.iter().eq(want.iter()));
    }
    println!("1000000 {inserted} {replaced} {overflows}");
}
