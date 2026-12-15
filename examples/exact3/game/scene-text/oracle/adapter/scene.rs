fn chain(names: &[&str], whole: usize) -> String {
    let mut pool = vec![];
    let mut ends = vec![];
    for name in names {
        pool.extend_from_slice(name.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    let mut dst = vec![0; pool.len() + ends.len() * 3 + 10];
    let n = st_k::st_chain(&pool, &ends, whole as u64, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
