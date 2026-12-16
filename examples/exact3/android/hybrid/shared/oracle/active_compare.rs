mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut inserted, mut replaced, mut removed) = (0x100aff7423003b7cu64, 0, 0, 0);
    let mut st = [0];
    let mut ids = Vec::new();
    let mut want = std::collections::BTreeSet::<u64>::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let key = (seed % 113).wrapping_mul(0xda58cd000011fbe3);
        let rank = want.range(..key).count() as u64 + 1;
        let present = want.contains(&key);
        let add = seed & 1 != 0;
        assert_eq!(
            k::ah_slot_find(&st, &ids, key).unwrap(),
            if present { rank as u32 } else { 0 }
        );
        loop {
            let code = k::ah_slot_change(&mut st, &mut ids, key, add).unwrap();
            if code != 0 && code as u32 == 0 {
                assert!(add && !present);
                assert_eq!(code >> 32, ids.len() as u64 + 1);
                ids.push(0);
                continue;
            }
            if add {
                if want.insert(key) {
                    assert_eq!(code, rank);
                    inserted += 1
                } else {
                    assert_eq!(code, (1 << 32) + rank);
                    replaced += 1
                }
            } else if want.remove(&key) {
                assert_eq!(code, rank);
                removed += 1
            } else {
                assert_eq!(code, 0)
            }
            break;
        }
        assert_eq!(st[0] as usize, want.len());
        assert!(want.iter().eq(ids[..want.len()].iter()));
    }
    println!("1000000 {inserted} {replaced} {removed}");
}
