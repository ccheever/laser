struct Projection {
    text: Vec<u8>,
    fields: Vec<u64>,
}
impl Projection {
    fn row(&self, i: u32) -> &[u64] {
        let start = 7 * i as usize;
        &self.fields[start..start + 7]
    }
}

fn decode(data: &str) -> Result<Projection, String> {
    if bypass("decode") {
        return Err("bypass".into());
    }
    let mut n = 1024usize;
    loop {
        let mut events = vec![0; n];
        let mut text = vec![0; n];
        let mut rows = vec![0; n];
        let mut dst = vec![0; n];
        let mut fields = vec![0; n];
        let result = ffi::lo_defects_decode(
            data.as_bytes(),
            &mut events,
            &mut text,
            &mut rows,
            &mut dst,
            &mut fields,
        )
        .unwrap();
        if result < 0 {
            return Err(String::from_utf8(dst[..(-result) as usize].to_vec()).unwrap());
        }
        if result == 0 {
            assert!(n < u32::MAX as usize);
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        fields.truncate((result as usize - 1) * 7);
        return Ok(Projection { text: dst, fields });
    }
}
