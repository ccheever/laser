pub fn binding(ledger: &str, reducer: &str, rules: &str, captures: &str) -> Result<String, String> {
    let mut dst = vec![0; capacity(256, 1, captures.len())];
    let n = k::lc_reduce_binding(
        ledger.as_bytes(),
        reducer.as_bytes(),
        rules.as_bytes(),
        captures.as_bytes(),
        &mut dst,
    )
    .unwrap();
    if n == -2 {
        return Err("the development captures have no generation".into());
    }
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())
}
pub fn verify_clusters(file: &str, ledger: &str, binding: &str) -> Result<(), String> {
    let mut slots = vec![0; 4 * (ledger.len() / 10 + 1)];
    let mut work = vec![0; capacity(128, 1, binding.len())];
    let msg = text(512, |dst| {
        k::lc_reduce_verify_clusters(
            file.as_bytes(),
            ledger.as_bytes(),
            binding.as_bytes(),
            &mut slots,
            &mut work,
            dst,
        )
        .unwrap()
    });
    if msg.is_empty() { Ok(()) } else { Err(msg) }
}
