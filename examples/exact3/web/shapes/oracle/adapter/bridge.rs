mod k {
    include!(env!("BINDINGS"));
}

pub fn emit(op: u32, args: &[u32], fields: &[&str]) -> String {
    let mut ends = vec![0];
    let mut store = String::new();
    for s in fields {
        store.push_str(s);
        ends.push(store.len().try_into().unwrap());
    }
    let mut dst = vec![0; store.len() + 64];
    loop {
        let n = k::web_shapes_emit(op, args, &ends, store.as_bytes(), &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
