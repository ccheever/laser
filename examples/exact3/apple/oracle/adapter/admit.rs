pub fn check(bytes: &[u8], tables: u128) -> Result<u32, String> {
    let mut scratch = Vec::new();
    loop {
        let mut words = [0; 10];
        let verdict = crate::apple_admit_k::apple_admit(bytes, tables as u64,
            (tables >> 64) as u64, &mut scratch, &mut words).unwrap();
        let tag = (verdict >> 32) as u32;
        if tag == 0 { return Ok(verdict as u32) }
        if words[9] > scratch.len() as u64 {
            scratch.resize(words[9] as usize, 0);
            continue
        }
        return Err(crate::apple_errors::rejection(tag, &words, bytes).to_string())
    }
}
