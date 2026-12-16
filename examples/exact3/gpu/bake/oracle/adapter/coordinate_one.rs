pub(super) fn match_coordinate_type(words: &mut Vec<u32>) {
    // Defer publication until the build's overflow policy is observed.
    if words.len() > 1 << 20 || words.get(3) == Some(&u32::MAX) {
        return segmented(words, 1 << 20);
    }
    let n = words.len().try_into().unwrap();
    words.resize(words.len() + 4, 0);
    let used = crate::ffi::gb_coordinate(words, n).unwrap();
    if used == 0 {
        words.truncate(n as usize);
    }
    assert_ne!(used, 0, "invalid writer output or out of storage");
    words.truncate(used as usize);
}

pub(super) fn segmented(words: &mut Vec<u32>, block: usize) {
    let mut stream = crate::streaming::host::Session::new(1).unwrap();
    stream.create(0).unwrap();
    assert!(stream.gb_begin(0, words[3]).unwrap());
    let mut at = 5;
    while at < words.len() {
        let end = words.len().min(at + 65535);
        let n = stream.gb_feed(0, &mut words[at..end]).unwrap();
        assert_ne!(n, 0);
        at += n as usize;
    }
    let mut header = [0; 5];
    header[3] = words[3];
    let insert = stream.gb_end(0, &mut header).unwrap();
    assert_ne!(insert, u64::MAX);
    if insert != 0 {
        // Rust's overflow-checks setting is independent of debug assertions.
        // On overflow the original has edited components but has not yet
        // published the bound or grown the Vec. K supplies the new bound.
        let _ = words[3] + 1;
        words[3] = header[3];
        words.resize(at + 4, 0);
        while at > insert as usize {
            let start = at.saturating_sub(block).max(insert as usize);
            assert!(
                stream
                    .gb_shift(0, &mut words[start..at + 4], start == insert as usize)
                    .unwrap()
            );
            at = start;
        }
    }
}

#[cfg(test)]
#[path = "coordinate_one_tests.rs"]
mod tests;
