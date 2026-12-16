fn hash(seed: u64, text: &str) -> u64 {
    let mut parts = text.as_bytes().chunks(4096);
    let mut h = crate::dt_ffi::dt_oracle_hash(seed, parts.next().unwrap_or_default()).unwrap();
    for part in parts {
        h = crate::dt_ffi::dt_oracle_continue(h, part).unwrap();
    }
    h
}
