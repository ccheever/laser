fn hash(seed: u64, text: &str) -> u64 {
    crate::dt_ffi::dt_oracle_hash(seed, text.as_bytes()).unwrap()
}
