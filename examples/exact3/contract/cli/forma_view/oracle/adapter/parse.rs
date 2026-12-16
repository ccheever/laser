/// Parse the design using the published K syntax stream.
pub fn parse(src: &str) -> Result<Design, Vec<Diagnostic>> {
    let s = src.as_bytes();
    let rows = k::forma_lines(s, &mut []).unwrap() as usize;
    let max = u32::MAX as usize;
    let mut lines = vec![0; rows.saturating_mul(6).min(max)];
    let mut words = vec![0; s.len().saturating_add(1).min(max)];
    let mut tmp = vec![0; s.len().max(48)];
    let mut output = vec![
        0;
        s.len()
            .saturating_add(rows.saturating_mul(40))
            .saturating_add(128)
            .min(max)
    ];
    loop {
        let code = k::forma_parse(s, &mut lines, &mut words, &mut tmp, &mut output).unwrap();
        if code >> 32 == 2 {
            let cap = output.len().saturating_mul(2).min(max);
            assert!(cap > output.len(), "design exceeds the u32 stream");
            output.resize(cap, 0);
            continue;
        }
        let bytes = &output[..code as u32 as usize];
        let parsed = match code >> 32 {
            0 => Ok(design(bytes)),
            1 => Err(diagnostics(bytes)),
            _ => unreachable!(),
        };
        if let Some(path) = std::env::var_os("FV_DESIGN_TRACE") {
            use std::io::Write;
            let mut record = (s.len() as u64).to_le_bytes().to_vec();
            record.extend_from_slice(s);
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(&record)
                .unwrap();
        }
        return parsed;
    }
}
