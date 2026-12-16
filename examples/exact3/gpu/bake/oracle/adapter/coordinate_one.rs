pub(super) fn match_coordinate_type(words: &mut Vec<u32>) {
    let n = words.len().try_into().unwrap();
    words.resize(words.len() + 4, 0);
    let used = crate::ffi::gb_coordinate(words, n).unwrap();
    assert_ne!(used, 0, "invalid writer output or out of storage");
    words.truncate(used as usize);
}

#[cfg(test)]
#[path = "coordinate_one_tests.rs"]
mod tests;
