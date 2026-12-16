fn time_key(time: std::time::SystemTime) -> [u8; 16] {
    let nanos = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    };
    let key = (nanos + (1i128 << 95)).to_be_bytes();
    key
}

fn entries(all: &[(PathBuf, std::time::SystemTime)]) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let mut bytes = vec![0; 12 + 4 * all.len()];
    bytes[..4].copy_from_slice(&u32::try_from(all.len()).unwrap().to_le_bytes());
    for (i, (path, time)) in all.iter().enumerate() {
        let key = time_key(*time);
        bytes.extend(&key[4..]);
        bytes.extend(path.file_name().unwrap().as_bytes());
        let end = u32::try_from(bytes.len()).unwrap();
        bytes[12 + i * 4..16 + i * 4].copy_from_slice(&end.to_le_bytes());
    }
    bytes
}

fn eviction_fields(all: &[(PathBuf, std::time::SystemTime)], pin: &str) -> Vec<u8> {
    let mut data = entries(all);
    data[4..8].copy_from_slice(&u32::try_from(pin.len()).unwrap().to_le_bytes());
    data.extend_from_slice(pin.as_bytes());
    data
}
