// Give each generated wrapper at most one bounded byte window. All
// intermediate windows contain a whole number of compression blocks.

fn stream(window: usize, input: &[u8], digest: &mut [u8; 32]) {
    let mut state = [0; 8];
    let mut at = 0;
    loop {
        let end = input.len().min(at + window);
        let last = end == input.len();
        assert!(crate::ffi::dev_stream(&input[at..end], at as u64, last, &mut state, digest).unwrap());
        if last { break }
        at = end;
    }
}

fn wide(table: &[u8], old: &[u8], new: &[u8], excess: bool, window: usize) -> Result<(Vec<u8>, Work), String> {
    let head = &table[..table.len().min(36)];
    let tail = &table[table.len().saturating_sub(32)..];
    let mut dst = Vec::new();
    let mut digest = [0; 32];
    let mut job = [0; 2];
    let mut op = 0;
    loop {
        op = crate::ffi::dev_wide(op, table.len() as u64, old.len() as u64, new.len() as u64,
            excess, head, tail, &digest, &mut job).unwrap();
        let [at, len] = job.map(|n| n as usize);
        match op {
            0 => return Err(refusal()),
            1 => stream(window, &old[at..at+len], &mut digest),
            2 => stream(window, &table[at..at+len], &mut digest),
            3 => {
                dst.resize(len, 0);
                for (src, out) in table[at..at+len].chunks(window).zip(dst.chunks_mut(window)) {
                    assert!(crate::ffi::dev_write(src, out).unwrap());
                }
            }
            4 => stream(window, &new[at..at+len], &mut digest),
            5 | 8 => assert!(crate::ffi::dev_write(&digest, &mut dst[at..at+len]).unwrap()),
            6 | 7 => stream(window, &dst[at..at+len], &mut digest),
            9 => return Ok((dst, Work { bytes: at, hashes: len })),
            _ => unreachable!(),
        }
    }
}
