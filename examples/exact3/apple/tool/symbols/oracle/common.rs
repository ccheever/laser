fn string(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend_from_slice(s);
}

fn named(s: &str) -> Vec<u8> {
    let mut result = vec![];
    if let Some(n) = v0::read(s) {
        for (role, names) in [
            vec![n.defined],
            n.over,
            n.types,
            n.instantiated.into_iter().collect(),
        ]
        .into_iter()
        .enumerate()
        {
            for name in names {
                result.push(role as u8);
                string(&mut result, name.as_bytes());
            }
        }
    }
    result
}

fn ledger_bytes(rows: &lt::Ledger) -> Vec<u8> {
    let mut buf = vec![];
    for (name, n) in rows {
        string(&mut buf, name.as_bytes());
        buf.extend(n.to_le_bytes());
    }
    buf
}

fn reply<T>(r: &Result<T>, encode: impl FnOnce(&T) -> Vec<u8>) -> Vec<u8> {
    match r {
        Ok(x) => [vec![0], encode(x)].concat(),
        Err(e) => [vec![1], e.to_string().into_bytes()].concat(),
    }
}

fn live_bytes(map: &[u8], names: &Vec<&[u8]>) -> Vec<u8> {
    let mut bytes = vec![];
    for name in names {
        bytes.extend(((name.as_ptr() as usize - map.as_ptr() as usize) as u32).to_le_bytes());
        bytes.extend((name.len() as u32).to_le_bytes());
    }
    bytes
}

fn strings(values: &[String]) -> Vec<u8> {
    let mut buf = vec![];
    for s in values {
        string(&mut buf, s.as_bytes());
    }
    buf
}

fn report(f: &lt::Forbidden) -> Vec<u8> {
    let mut buf = vec![];
    for item in &f.objects {
        buf.push(1);
        string(&mut buf, item.as_bytes());
    }
    for c in &f.crates {
        buf.push(2);
        string(&mut buf, c.group.as_bytes());
        string(&mut buf, c.name.as_bytes());
        for n in [c.owned, c.inlined, c.named] {
            buf.extend(n.to_le_bytes());
        }
    }
    for item in &f.sentinels {
        buf.push(3);
        string(&mut buf, item.as_bytes());
    }
    if let Some((count, n, name)) = &f.unread {
        buf.push(4);
        buf.extend((*count as u64).to_le_bytes());
        buf.extend(n.to_le_bytes());
        string(&mut buf, name.as_bytes());
    }
    buf
}
