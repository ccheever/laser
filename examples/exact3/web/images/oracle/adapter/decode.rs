pub(crate) fn decode_pair(bytes: &[u8]) -> u64 {
    if u32::try_from(bytes.len()).is_ok() {
        return k::web_img_dims_decode(bytes).unwrap();
    }
    decode_windows(bytes, 1 << 20)
}

fn decode_windows(bytes: &[u8], limit: usize) -> u64 {
    let mut tail = bytes;
    loop {
        let part = &tail[..tail.len().min(limit)];
        let answer =
            k::web_img_dims_window(part, tail.len() == bytes.len(), part.len() < tail.len())
                .unwrap();
        if answer == 0 || answer > u32::MAX as u64 {
            return answer;
        }
        tail = &tail[usize::try_from(answer).unwrap()..];
    }
}
