// Host loans stay small regardless of total length. K carries the pending
// block, domain separator, instruction cursor and all compression state.
const CHUNK_BYTES: usize = 1 << 20;
pub fn sha(mode: u32, data: &[u8]) -> [u8; 32] {
    let mut state = [0; 104];
    let mut pos = 0;
    loop {
        let end = (pos + CHUNK_BYTES).min(data.len());
        let last = end == data.len();
        let status = k::gm_sha_chunk(mode, pos == 0, last, &data[pos..end], &mut state);
        assert_eq!(status, Ok(if last { 32 } else { 104 }));
        if last {
            return std::array::from_fn(|i| state[i]);
        }
        pos = end;
    }
}
pub fn checksum(data: &[u8]) -> [u8; 16] {
    let mut state = [0; 16];
    let mut pos: usize = 0;
    loop {
        let end = (pos + CHUNK_BYTES + if pos == 0 { 20 } else { 0 }).min(data.len());
        let status = k::gm_container_chunk(
            pos.saturating_sub(20) as u64,
            end == data.len(),
            &data[pos..end],
            &mut state,
        );
        assert_eq!(status, Ok(16));
        if end == data.len() {
            return state;
        }
        pos = end;
    }
}
pub fn uses_f16(words: &[u32]) -> bool {
    let mut pos = 0;
    loop {
        // At least one whole maximum-sized instruction fits.
        let end = (pos + CHUNK_BYTES / 4).min(words.len());
        let loan = words[pos..end]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        match k::gm_f16_chunk(pos == 0, end == words.len(), &loan) {
            Ok(4294967296) => return false,
            Ok(8589934592) => return true,
            Ok(n) if n > 0 && n as usize <= end - pos => pos += n as usize,
            other => panic!("invalid K word cursor {other:?}"),
        }
    }
}
