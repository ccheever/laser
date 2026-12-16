mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let mut seed = 0x5c31f234u32;
    let (mut replaced, mut clears, mut growth, mut empty) = (0, 0, 0, 0);
    let mut model = std::collections::BTreeMap::new();
    let mut dir = vec![0];
    let mut loc = Vec::new();
    let mut bytes = Vec::new();
    let mut st = [0; 2];
    for step in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let id = (seed % 39).wrapping_sub(1);
        let name = ["", "שלום", "bike\0ride", "key", "🚦", "a.b", "id", "A"][(seed >> 29) as usize];
        if step % 127 == 0 {
            assert!(k::ah_label_reset(&mut st, &mut dir).unwrap());
            model.clear();
            clears += 1;
        }
        let mut size = [0; 3];
        let mut result = k::ah_label_put(
            &mut st,
            &mut dir,
            &mut loc,
            &mut bytes,
            &mut size,
            id,
            name.as_bytes(),
        )
        .unwrap();
        if result == 2 {
            dir.resize(dir.len().max(size[0] as usize), 0);
            loc.resize(loc.len().max(size[1] as usize), 0);
            bytes.resize(bytes.len().max(size[2] as usize), 0);
            result = k::ah_label_put(
                &mut st,
                &mut dir,
                &mut loc,
                &mut bytes,
                &mut size,
                id,
                name.as_bytes(),
            )
            .unwrap();
            growth += 1;
        }
        assert_eq!(result, 1);
        if model.insert(id, name).is_some() {
            replaced += 1;
        }
        if name.is_empty() {
            empty += 1;
        }
        assert_eq!(model.len(), st[0] as usize);
        for (&key, &label) in &model {
            let range = k::ah_label_find(&st, &dir, &loc, bytes.len() as u32, key).unwrap();
            assert_ne!(range, u64::MAX);
            let at = (range >> 32) as usize;
            assert_eq!(label.as_bytes(), &bytes[at..at + range as u32 as usize]);
        }
    }
    println!("1000000 {replaced} {clears} {growth} {empty}");
}
