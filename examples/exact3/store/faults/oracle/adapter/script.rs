pub fn generated(seed: u64, count: u16) -> Vec<Step> {
    let mut dst = vec![0; 12 * usize::from(count)];
    let n = kcuts::sf_generated(seed, count.into(), &mut dst).unwrap();
    let mut v = dst[..n as usize].iter().copied();
    (0..count)
        .map(|_| {
            let tag = v.next().unwrap();
            let durability = if v.next() == Some(1) {
                Durability::Strict
            } else {
                Durability::Relaxed
            };
            let edits = (0..v.next().unwrap())
                .map(|_| {
                    let key = vec![u8::try_from(v.next().unwrap()).unwrap()];
                    let len = v.next().unwrap() as usize;
                    let byte = u8::try_from(v.next().unwrap()).unwrap();
                    if len == 0 {
                        Edit::Delete(key)
                    } else {
                        Edit::Put(key, vec![byte; len])
                    }
                })
                .collect();
            match tag {
                0 => Step::Commit(durability, edits),
                1 => Step::Refuse(Call::Write, durability, edits),
                2 => Step::Refuse(Call::Flush, durability, edits),
                _ => unreachable!(),
            }
        })
        .collect()
}
