fn record(d: &Rows, op: u32, replies: &[u32], dst: &[u8], status: u32, value: u32) {
    use std::io::Write;
    let Some(name) = std::env::var_os("CS_DECL_TRACE") else { return };
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(name).unwrap();
    let mut data = vec![];
    let words = d.a[0] as usize;
    let n = d.a[3] as usize;
    for w in [
        op,
        status,
        value,
        u32::try_from(d.tokens.len()).expect("checked ABI length"),
        u32::try_from(d.text.len()).expect("checked ABI length"),
        u32::try_from(replies.len()).expect("checked ABI length"),
        u32::try_from(words).expect("checked ABI length"),
        u32::try_from(n).expect("checked ABI length"),
    ]
    .iter()
    .chain(d.tokens.iter())
    .chain(replies.iter())
    .chain(d.a[..words].iter())
    {
        data.extend(w.to_le_bytes());
    }
    data.extend(d.text.as_bytes());
    data.extend(&dst[..n]);
    file.write_all(&data).unwrap();
}
