mod generated {
    include!(concat!(env!("CAP"), "/swift-abi/swift_provider.rs"));
}

pub fn content(slice: &str, alias: &str) -> Result<String, String> {
    let mut capacity = 8192;
    loop {
        let mut input = vec![0; capacity];
        let mut dst = vec![0; capacity];
        let n =
            generated::at_capture_swift(slice.as_bytes(), alias.as_bytes(), &mut input, &mut dst)
                .expect("clipboard schema ABI");
        if n == -1 {
            assert!(capacity < u32::MAX as usize);
            capacity = capacity.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        if n == -2 {
            return Err("invalid clipboard schema".into());
        }
        if n < 0 {
            return Err(String::from_utf8(dst[..(-3 - n) as usize].to_vec()).unwrap());
        }
        dst.truncate(n as usize);
        return Ok(String::from_utf8(dst).unwrap());
    }
}
