pub(super) fn cargo_configuration(log: &str) -> Result<Vec<PathBuf>> {
    let mut ranges = vec![0; 16];
    let mut message = vec![0; 128];
    loop {
        let size = crate::at_bridge::at_catalogue_configuration(log.as_bytes(), &mut ranges, &mut message)
            .expect("K Cargo configuration");
        if size == -1 {
            ranges.resize(ranges.len() * 2, 0);
            message.resize(message.len() * 2, 0);
            continue;
        }
        if size < 0 {
            message.truncate((-size - 1) as usize);
            return Err(String::from_utf8(message).expect("K configuration UTF-8").into());
        }
        return Ok(ranges[..size as usize].chunks_exact(2)
            .map(|r| PathBuf::from(&log[r[0] as usize..r[1] as usize])).collect());
    }
}
