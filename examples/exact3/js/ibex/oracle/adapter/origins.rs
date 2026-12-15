fn ibx_key(raw: &str) -> Vec<u8> {
    let mut host = vec![0; raw.len().saturating_mul(6).max(64)];
    let mut key = vec![0; host.len() + 14];
    let n = crate::k::ibx_origin(raw.as_bytes(), &mut host, &mut key).unwrap();
    key.truncate(n as usize);
    key
}
