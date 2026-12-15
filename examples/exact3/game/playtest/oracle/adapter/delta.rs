fn field(src: &[u8], p: usize) -> &[u8] {
    let n = u32::from_le_bytes(src[p..p + 4].try_into().unwrap()) as usize;
    &src[p + 4..p + 4 + n]
}

fn fact(src: &[u8]) -> FactValue {
    let number = || i64::from_le_bytes(src[1..].try_into().unwrap());
    match src[0] {
        0 => FactValue::Bool(number() != 0),
        1 => FactValue::Int(number()),
        2 => FactValue::Milli(number()),
        3 => FactValue::Text(String::from_utf8(src[1..].to_vec()).unwrap()),
        _ => unreachable!(),
    }
}

fn compute_facts_delta(
    saved: &mut Vec<u8>,
    tick: Tick,
    now: &OrderedMap<String, FactValue>,
) -> FactsDelta {
    let bytes = crate::clock::facts(now);
    let mut next = vec![0; bytes.len() + 8];
    let entries: Vec<_> = now.iter().collect();
    let mut changes = vec![0; saved.len() / 9 + entries.len()];
    let n = pt::pt_observe(saved, &bytes, tick.0, &mut changes, &mut next).unwrap();
    let since_tick =
        (!saved.is_empty()).then(|| Tick(u64::from_le_bytes(saved[..8].try_into().unwrap())));
    let mut d = FactsDelta {
        since_tick,
        added: vec![],
        changed: vec![],
        removed: vec![],
    };
    for &r in &changes[..n as usize] {
        let i = (r & 0x3fffffff) as usize;
        let old = || field(saved, 8 + (r >> 32) as usize);
        match (r as u32) >> 30 {
            0 => d.added.push((entries[i].0.clone(), entries[i].1.clone())),
            1 => d
                .changed
                .push((entries[i].0.clone(), fact(old()), entries[i].1.clone())),
            2 => d.removed.push(String::from_utf8(old().to_vec()).unwrap()),
            _ => unreachable!(),
        }
    }
    *saved = next;
    d
}
