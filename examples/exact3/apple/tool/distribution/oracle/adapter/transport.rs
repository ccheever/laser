// Borrow the existing Value without formatting it or selecting any keys.
// The validator needs only string contents and container shape. Number,
// boolean and null are equivalent non-string leaves for this projection.
fn transfer(
    value: &serde_json::Value,
    key: &str,
    parent: u32,
    words: &mut Vec<u32>,
    bytes: &mut Vec<u8>,
) {
    use serde_json::Value::*;
    let tag = match value {
        Array(_) => 1,
        Object(_) => 3,
        String(_) => 6,
        _ => 7,
    };
    let text = value.as_str().unwrap_or("");
    words.extend([
        parent,
        tag,
        key.len().try_into().unwrap(),
        text.len().try_into().unwrap(),
    ]);
    bytes.extend_from_slice(key.as_bytes());
    bytes.extend_from_slice(text.as_bytes());
    let id = (words.len() / 4).try_into().unwrap();
    match value {
        Array(values) => {
            for child in values {
                transfer(child, "", id, words, bytes)
            }
        }
        Object(values) => {
            for (k, child) in values {
                transfer(child, k, id, words, bytes)
            }
        }
        _ => {}
    }
}
fn selection(value: &serde_json::Value) -> std::result::Result<Option<String>, String> {
    let (mut words, mut bytes) = (Vec::new(), Vec::new());
    transfer(value, "", 0, &mut words, &mut bytes);
    let mut result = [0; 2];
    let mut error = vec![0; bytes.len().saturating_add(256).min(u32::MAX as usize)];
    let n = k::manifest::ffi::at_distribution_manifest(&words, &bytes, &mut result, &mut error)
        .unwrap();
    match n {
        0 => Ok(None),
        1 => {
            let start = result[0] as usize;
            Ok(Some(
                String::from_utf8(bytes[start..start + result[1] as usize].to_vec()).unwrap(),
            ))
        }
        _ => {
            assert!(n < -1 && -n <= error.len() as i64 && error[0] == b'!');
            Err(String::from_utf8(error[1..(-n) as usize].to_vec()).unwrap())
        }
    }
}
