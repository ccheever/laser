fn ibx_key(raw: &str) -> Vec<u8> {
    if u32::try_from(raw.len()).is_err() {
        return Vec::new();
    }
    let room = raw.len().saturating_mul(6).clamp(64, u32::MAX as usize - 14);
    let mut host = vec![0; room];
    let mut key = vec![0; host.len() + 14];
    let n = crate::k::ibx_origin(raw.as_bytes(), &mut host, &mut key).unwrap();
    key.truncate(n as usize);
    key
}
