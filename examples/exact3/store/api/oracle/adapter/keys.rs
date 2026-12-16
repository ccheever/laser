// Even 256 maximum-sized values fit in one u32 reply. Each input loan
// keeps enough bytes for K to reject an overlong key. Preserve its true
// length in the answer, including when the original cannot fit in a loan.
fn key_loan(key: &[u8]) -> &[u8] {
    &key[..key.len().min(65536)]
}
fn key_error(e: Refusal, keys: &[&[u8]]) -> Refusal {
    if let Refusal::KeyOutOfBounds { bytes: 65536 } = e {
        let key = keys.iter().find(|k| k.len() >= 65536).unwrap();
        return Refusal::KeyOutOfBounds { bytes: key.len() };
    }
    e
}
fn read_windows(
    mut keys: &[&[u8]],
    mut read: impl FnMut(&[u8], usize) -> Result<Vec<Option<Value>>, Refusal>,
) -> Result<Vec<Option<Value>>, Refusal> {
    let mut result = Vec::new();
    let mut packed = Vec::new();
    // Empty requests must still reach K.
    loop {
        let (part, rest) = keys.split_at(keys.len().min(256));
        packed.clear();
        for key in part {
            let bytes = key_loan(key);
            packed.extend((bytes.len() as u32).to_le_bytes());
            packed.extend(bytes);
        }
        let mut values = read(&packed, part.len()).map_err(|e| key_error(e, part))?;
        if rest.is_empty() && result.is_empty() {
            return Ok(values);
        }
        result.append(&mut values);
        if rest.is_empty() {
            return Ok(result);
        }
        keys = rest;
    }
}
