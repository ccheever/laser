// The public interface borrows static str slices. Only the finite set of
// immutable schema strings can enter this pool. Free-form messages are owned.
pub(crate) fn from_schema(s: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static POOL: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut pool = POOL.get_or_init(Default::default).lock().unwrap();
    if let Some(&s) = pool.get(s) {
        return s;
    }
    let item: &'static str = Box::leak(s.to_owned().into_boxed_str());
    pool.insert(item);
    item
}

fn vocabulary_result(size: usize, read: impl FnOnce(&mut [u8]) -> u32) -> Option<String> {
    let mut bytes = vec![0; size];
    let n = read(&mut bytes);
    if n == u32::MAX {
        return None;
    }
    assert!(n as usize <= bytes.len());
    bytes.truncate(n as usize);
    Some(String::from_utf8(bytes).unwrap())
}

fn schema_field(read: impl FnOnce(&mut [u8]) -> u32) -> Option<&'static str> {
    vocabulary_result(8192, read).as_deref().map(from_schema)
}

fn schema_list(read: impl FnOnce(&mut [u8]) -> u32) -> Vec<&'static str> {
    schema_field(read).unwrap().split_terminator('\0').collect()
}

/// Test a sheet height.
pub fn detent_word(word: &str) -> bool {
    crate::cl_ffi::cl_vocab_detent_word(word.as_bytes()).unwrap()
}

/// Borrow the first height K rejects in declaration order.
pub fn detent_out_of_order<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for word in words {
        text.extend_from_slice(word.as_bytes());
        ends.push(u32::try_from(text.len()).unwrap());
    }
    let index = crate::cl_ffi::cl_vocab_detent_out_of_order(&text, &ends).unwrap();
    words.get(index as usize).copied()
}

fn schema_rows(name: &str) -> &'static [StyleId] {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static POOL: OnceLock<Mutex<HashMap<Vec<u8>, &'static [StyleId]>>> = OnceLock::new();
    let mut buf = [0; 256];
    let n = crate::cl_ffi::cl_vocab_shorthand_rows(name.as_bytes(), &mut buf).unwrap() as usize;
    assert!(n > 0);
    let wire = &buf[..n];
    let mut pool = POOL.get_or_init(Default::default).lock().unwrap();
    pool.entry(wire.to_vec()).or_insert_with(|| {
        let ids: Vec<_> = wire.iter().map(|&id| StyleId::ALL[id as usize]).collect();
        Box::leak(ids.into_boxed_slice())
    })
}
