// Pack Rust-owned argument loans. K supplies the full order.
fn ordered<T>(values: Vec<T>, mode: u32, fields: impl Fn(&T) -> (&str, u64, &str)) -> Vec<T> {
    use crate::ffi::{t262_order, T262Row, T262Span};
    let mut data = Vec::new();
    let mut rows = Vec::new();
    let mut numbers = Vec::new();
    for v in &values {
        let (key, n, extra) = fields(v);
        let lo = data.len().try_into().unwrap();
        data.extend_from_slice(key.as_bytes());
        let hi = data.len().try_into().unwrap();
        data.extend_from_slice(extra.as_bytes());
        rows.push(T262Row {
            key: T262Span { lo, hi },
            tag: data.len().try_into().unwrap(),
        });
        numbers.push(n);
    }
    let mut ids = vec![0; rows.len()];
    assert!(t262_order(&data, &rows, &numbers, mode, &mut ids).unwrap());
    let mut slots: Vec<_> = values.into_iter().map(Some).collect();
    ids.into_iter()
        .map(|i| slots[i as usize].take().unwrap())
        .collect()
}
