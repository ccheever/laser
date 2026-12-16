// All spans in a call refer to the same byte loan.
pub(crate) fn term_key(data: &mut Vec<u8>, key: &str) -> k::TermKey {
    let at = data.len().try_into().unwrap();
    data.extend_from_slice(key.as_bytes());
    k::TermKey {
        at,
        size: key.len().try_into().unwrap(),
    }
}

pub(crate) fn term_indices<'a, 'b>(
    keys: impl Iterator<Item = &'a str>,
    queries: impl Iterator<Item = &'b str>,
) -> Vec<u32> {
    let mut data = Vec::new();
    let keys: Vec<_> = keys.map(|key| term_key(&mut data, key)).collect();
    let queries: Vec<_> = queries.map(|key| term_key(&mut data, key)).collect();
    let mut indices = vec![0; queries.len()];
    assert!(k::term_key_indices(
        &data,
        &keys,
        &queries,
        &mut vec![0; 4 * keys.len()],
        &mut indices
    )
    .unwrap());
    indices
}
