mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

use std::collections::BTreeMap;

fn main() {
    let mut seed = 0x5c31f234u32;
    let mut dir = vec![0];
    let mut data = vec![];
    let mut model = BTreeMap::<u32, Vec<u32>>::new();
    let (mut erase_count, mut resets, mut growths, mut empty) = (0, 0, 0, 0);
    for step in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        if seed % 101 == 0 {
            assert!(k::ah_index_reset(&mut dir).unwrap());
            model.clear();
            resets += 1;
        }
        let id = match seed % 61 {
            0 => u32::MAX,
            1 => 0,
            n => n * 103313,
        };
        let words: [u32; 12] = std::array::from_fn(|i| seed.rotate_left(i as u32));
        let src = &words[..((seed >> 12) % 13) as usize];
        let erase = seed % 5 == 1;
        let old = model.remove(&id);
        if !erase {
            model.insert(id, src.to_vec());
            if src.is_empty() {
                empty += 1
            }
        } else if old.is_some() {
            erase_count += 1
        }
        let before = (dir.clone(), data.clone());
        let reply = k::ah_index_set(&mut dir, &mut data, id, src, erase).unwrap();
        let size = model.values().map(Vec::len).sum::<usize>();
        let need = 1 + 2 * model.len();
        if need > dir.len() || size > data.len() {
            assert_eq!(reply, ((need as u64) << 32) | size as u64);
            assert_eq!((&dir, &data), (&before.0, &before.1));
            growths += 1;
            dir.resize(need.max(dir.len()), 0);
            data.resize(size.max(data.len()), 0);
            assert_eq!(
                k::ah_index_set(&mut dir, &mut data, id, src, erase).unwrap(),
                0
            );
        } else {
            assert_eq!(reply, 0)
        }
        assert_eq!(k::ah_index_count(&dir).unwrap() as usize, model.len());
        let mut offset = 0;
        for (i, (key, val)) in model.iter().enumerate() {
            assert_eq!(k::ah_index_key(&dir, i as u32).unwrap(), *key as u64);
            assert_eq!(
                k::ah_index_get(&dir, data.len() as u32, *key).unwrap(),
                ((offset as u64) << 32) | val.len() as u64
            );
            assert_eq!(&data[offset..offset + val.len()], val, "{step} {id} {key}");
            offset += val.len();
        }
        if erase {
            assert_eq!(
                k::ah_index_get(&dir, data.len() as u32, id).unwrap(),
                u64::MAX
            );
        }
    }
    println!("1000000 {erase_count} {resets} {growths} {empty}");
}
