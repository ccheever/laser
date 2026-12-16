mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

use std::collections::BTreeMap;

fn main() {
    let (mut seed, mut short, mut retired, mut empty) = (0x3c97d0b5u32, 0, 0, 0);
    let mut dir = vec![0];
    let mut data = vec![];
    let mut old = BTreeMap::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let mut want = BTreeMap::new();
        let mut ids = Vec::new();
        let mut marks = Vec::new();
        for i in 0..seed % 18 {
            let id = (seed % 3) + i * 4;
            let bits = seed.rotate_left(i);
            ids.push(id);
            marks.push(bits);
            if bits & 8 != 0 {
                want.insert(
                    id,
                    4 + u32::from(bits & 16 != 0) + 2 * u32::from(bits & 32 != 0),
                );
            }
        }
        let count = want.len();
        if count == 0 {
            empty += 1;
        }
        if count > data.len() || seed % 19 == 0 && count > 0 {
            let snapshot = (dir.clone(), data.clone());
            let need = k::ah_path_publish(&mut dir, &mut data[..0], &ids, &marks).unwrap();
            assert_eq!(need, (((2 * count + 1) as u64) << 32) | count as u64);
            assert_eq!((&dir, &data), (&snapshot.0, &snapshot.1));
            dir.resize(dir.len().max(2 * count + 1), 0);
            data.resize(data.len().max(count), 0);
            short += 1;
        }
        assert_eq!(
            k::ah_path_publish(&mut dir, &mut data, &ids, &marks).unwrap(),
            0
        );
        assert_eq!(dir[0] as usize, count);
        for id in ids.iter().chain(old.keys()) {
            assert_eq!(
                k::ah_path_mark(&dir, &data, *id).unwrap(),
                want.get(id).copied().unwrap_or(0)
            );
        }
        retired += old.keys().filter(|id| !want.contains_key(*id)).count();
        old = want;
    }
    println!("1000000 {short} {retired} {empty}");
}
