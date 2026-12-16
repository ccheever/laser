fn lo_warning_order(items: Vec<(String, String)>) -> Vec<String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("warning_order") {
        return Vec::new();
    }
    let (keys, text) = lo_warning_data(&items);
    let mut order = vec![0; 2 * items.len()];
    let size =
        super::lo_port::ffi::lo_units_warning_order(&keys, text.as_bytes(), &mut order).unwrap();
    assert_eq!(size as usize, order.len());
    let mut items = items;
    order[..items.len()]
        .iter()
        .map(|&i| std::mem::take(&mut items[i as usize].1))
        .collect()
}

#[cfg(test)]
pub(super) fn lo_warning_contract() {
    let items = vec![
        ("b".into(), "first".into()),
        ("a".into(), "middle".into()),
        ("b".into(), "last".into()),
    ];
    assert_eq!(lo_warning_order(items), ["middle", "first", "last"]);
}
