mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

use std::collections::BTreeMap;

fn main() {
    let (mut seed, mut missing, mut retired, mut growth) = (0x694642c39a78531du64, 0, 0, 0);
    let mut st = [9; 2];
    let mut meta = vec![];
    let mut data = vec![];
    let mut map = BTreeMap::new();
    assert!(k::ah_packet_reset(&mut st).unwrap());
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let id = (seed % 31) << 58;
        let mut view = [0; 4];
        let found = k::ah_packet_read(&st, &meta, data.len() as u32, id, &mut view).unwrap();
        if let Some((lengths, payload)) = map.remove(&id) {
            assert!(found);
            assert_eq!(lengths, &meta[view[0] as usize..view[1] as usize]);
            assert_eq!(payload, &data[view[2] as usize..view[3] as usize]);
            assert!(k::ah_packet_retire(&mut st, &mut meta, &mut data, id).unwrap());
            retired += 1;
        } else {
            assert!(!found);
            if i % 7 == 0 {
                assert!(!k::ah_packet_retire(&mut st, &mut meta, &mut data, id).unwrap());
                missing += 1;
                continue;
            }
            let n = seed % 23;
            let lengths = vec![3, 4, 1, 1, 3, n];
            let payload = vec![seed as u8; 11 + n as usize];
            loop {
                let before = st;
                let need =
                    k::ah_packet_start(&mut st, &mut meta, &mut data, id, &lengths, &payload)
                        .unwrap();
                if need == 0 {
                    break;
                }
                assert_eq!(st, before);
                assert_ne!(need, u64::MAX);
                meta.resize(meta.len().max((need >> 32) as usize), 0);
                data.resize(data.len().max(need as u32 as usize), 0);
                growth += 1;
            }
            map.insert(id, (lengths, payload));
        }
    }
    println!("1000000 {missing} {retired} {growth}");
}
