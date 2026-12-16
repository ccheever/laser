use super::{Manifest, words_abi};
type Rows = Vec<(String, u16)>;

// The input is already a Value. Transport its compact display for both
// ordering and exact error spelling. No word or platform tests here.
pub(super) fn project(m: &Manifest, mode: u32, platform: &str) -> Result<Rows, String> {
    let key = ["modules", "data", "hatches", "hatches", "hatches"][mode as usize];
    let value = m.json.get(key).map(ToString::to_string).unwrap_or_default();
    let n = value.len();
    let mut nodes = vec![0; 7 * (n / 2 + 2)];
    let mut bytes = vec![0; n];
    let mut rows = vec![0; 3 * (n / 2 + 1)];
    let mut message = vec![0; n + 256];
    let count = words_abi::cli_native_words(
        mode, value.as_bytes(), platform.as_bytes(), &mut nodes,
        &mut bytes, &mut rows, &mut message,
    ).unwrap();
    if count <= -10 {
        message.truncate((-10-count) as usize);
        return Err(String::from_utf8(message).unwrap());
    }
    assert!(count >= 0, "native word transport {count}");
    Ok(rows[..count as usize*3].chunks_exact(3).map(|r| {
        let start = r[0] as usize;
        let word = &bytes[start..start+r[1] as usize];
        (String::from_utf8(word.to_vec()).unwrap(), r[2] as u16)
    }).collect())
}

pub(super) fn names(m: &Manifest, mode: u32, platform: &str) -> Result<Vec<String>, String> {
    Ok(project(m,mode,platform)?.into_iter().map(|(word,_)| word).collect())
}
