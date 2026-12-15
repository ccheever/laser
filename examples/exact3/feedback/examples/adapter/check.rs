mod adapter;

#[derive(Clone, Copy)]
struct Row {
    key: u32,
    value: u32,
}

// These two Rust implementations belong only to the comparison.
fn reference(key: u32) -> Option<u32> {
    let mut rows: Vec<Row> = (0..4).map(|i| Row { key: 2 + 4*i, value: 10 + i }).collect();
    let mut map: std::collections::HashMap<u32, Row> = rows.iter().map(|r| (r.key, *r)).collect();
    let at = rows.binary_search_by_key(&6, |r| r.key).unwrap();
    rows[at].value = 99;
    map.get_mut(&6).unwrap().value = 99;
    let sorted = rows.binary_search_by_key(&key, |r| r.key).ok().map(|i| rows[i].value);
    assert_eq!(sorted, map.get(&key).map(|r| r.value));
    sorted
}

fn main() {
    let probe = std::env::args().nth(1).as_deref() == Some("probe");
    for key in (0..=19).chain([u32::MAX]) {
        let expected = if probe { Some(key) } else { reference(key) };
        assert_eq!(adapter::lookup(key as usize), Ok(expected), "wrong answer for {key}");
    }
    #[cfg(target_pointer_width = "64")]
    assert_eq!(adapter::lookup(1usize << 32), Err("large key"));
}
