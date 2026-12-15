fn string(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend_from_slice(s);
}

fn named(s: &str) -> Vec<u8> {
    let mut result=vec![];
    if let Some(n)=v0::read(s) {
        for (role, names) in [vec![n.defined], n.over, n.types, n.instantiated.into_iter().collect()].into_iter().enumerate() {
            for name in names {
                result.push(role as u8);
                string(&mut result,name.as_bytes());
            }
        }
    }
    result
}
