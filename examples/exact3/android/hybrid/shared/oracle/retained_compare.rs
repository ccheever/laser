mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

use std::collections::BTreeMap;
fn main() {
    let mut seed = 0x5da2e974u32;
    let (mut same, mut growth, mut empty) = (0, 0, 0);
    let mut want = BTreeMap::new();
    let mut dir = vec![0];
    let mut data = vec![];
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let id = seed % 41;
        let mut row = vec![seed, seed.rotate_left(21)];
        if seed % 4 == 0 {
            row = want.get(&id).cloned().unwrap_or_default()
        }
        if seed % 7 == 3 {
            row.clear();
            empty += 1;
        }
        if seed % 5 == 1 {
            row.truncate(1);
        }
        let changed = want.get(&id) != Some(&row);
        if !changed {
            same += 1;
        }
        loop {
            let reply = k::ah_retained_update(&mut dir, &mut data, id, &row).unwrap();
            assert_ne!(reply, u64::MAX);
            if reply <= 1 {
                assert_eq!(reply, u64::from(changed));
                break;
            }
            growth += 1;
            dir.resize(dir.len().max((reply >> 32) as usize), 0);
            data.resize(data.len().max(reply as u32 as usize), 0);
        }
        want.insert(id, row);
        assert_eq!(dir[0] as usize, want.len());
        let mut at = 0;
        for (i, (key, value)) in want.iter().enumerate() {
            assert_eq!(dir[1 + 2 * i], *key);
            assert_eq!(&data[at..at + value.len()], value);
            at += value.len();
            assert_eq!(dir[2 + 2 * i] as usize, at);
        }
    }
    println!("1000000 {same} {growth} {empty}");
}
