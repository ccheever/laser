// Matched Rust comparison. Only the reader and storage strategy differ
// from shipping Rust. Class lookup and rule order come directly from the pin.
pub fn scan(bytes: &[u8], dst: &mut [u32]) -> i64 {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let mut chars = text.char_indices();
    let mut pending = None;
    let mut read = || {
        for (i, ch) in chars.by_ref() {
            if let Some(next) = push_token(pending.as_mut(), i, ch, &|_| true) {
                if let Some(old) = pending.replace(next) {
                    return Some(old);
                }
            }
        }
        pending.take()
    };
    let mut state = BreakState::default();
    let mut count = 0;
    let mut right = read();
    let mut next = read();
    let mut after = read();
    while let Some((byte, t)) = right {
        if state.allows(t, next.map(|x| x.1), after.map(|x| x.1)) {
            if count == dst.len() {
                return -2;
            }
            dst[count] = byte as u32;
            count += 1;
        }
        state.push(t);
        right = next;
        next = after;
        after = read();
    }
    if count == dst.len() {
        return -2;
    }
    dst[count] = bytes.len() as u32;
    (count + 1) as i64
}
