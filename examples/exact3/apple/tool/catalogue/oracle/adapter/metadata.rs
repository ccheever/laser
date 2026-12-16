fn at_host_target(data: &str) -> Result<Option<String>> {
    let mut tape = vec![0; data.len()];
    let mut canonical = vec![0; data.len().max(128)];
    let mut dst = vec![0; canonical.len()];
    let mut length = [0];
    loop {
        let reply = crate::at_bridge::at_host_metadata(data.as_bytes(), &mut tape,
            &mut canonical, &mut dst, &mut length).unwrap();
        match reply {
            1 => return Ok(None),
            2 | 3 => {
                dst.truncate(length[0] as usize);
                let value = String::from_utf8(dst).unwrap();
                if reply == 3 { return Err(value.into()); }
                return Ok(Some(value));
            }
            4 => {
                let next = canonical.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > canonical.len());
                canonical.resize(next, 0);
                dst.resize(next, 0);
            }
            _ => unreachable!("invalid metadata reply"),
        }
    }
}
