
#[test]
fn k_display_uses_current_field() {
    let mut f = Finding { line: String::new(), rule: Rule::Fence, report: Report::default() };
    assert_eq!(f.to_string(), "");
    f.line = "é\0β".into();
    assert_eq!(format!("{f}"), "é\0β");
}

#[test]
fn k_masks_wide_counts() {
    let m32 = masks(32);
    assert_eq!(m32.len(), 62);
    assert_eq!(m32[0], 1);
    assert_eq!(*m32.last().unwrap(), 0x8000_0000);
    assert_eq!(masks(33).len(), 61);
    for n in [34usize, 35, 40, 63, 64, 255, 256] {
        let m = masks(n);
        assert!(!m.is_empty() && m.len() <= 104);
        assert!(m.windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn k_large_bound_matches_rust() {
    let empty = Files::default().crash().states(0, u32::MAX as usize + 1, 0);
    assert!(empty.exhaustive);
    assert_eq!(empty.images.len(), 1);
    let max = Files::default().crash().states(0, usize::MAX, 0);
    assert!(max.exhaustive);
    assert_eq!(max.images.len(), 1);
    let mut files = Files::default();
    files.create(1).unwrap();
    files.write(1, 0, b"a").unwrap();
    let one = files.crash().states(0, u32::MAX as usize + 1, 0);
    assert!(one.exhaustive);
    assert_eq!(one.images.len(), 2);
}

#[test]
fn k_resolve_trailing_comma_and_anchor_order() {
    let mut files = Files::default();
    files.create(1).unwrap();
    files.flush().unwrap();
    files.write(1, 0, b"a").unwrap();
    let crash = files.crash();
    assert!(crash.resolve("0:1,").is_none());
    assert!(crash.resolve("0:1").is_some());

    let mut rm = Files::default();
    rm.create(1).unwrap();
    rm.flush().unwrap();
    rm.remove(1).unwrap();
    let st = rm.crash().states(17, 0, 1);
    assert!(!st.exhaustive);
    assert_eq!(st.images.get(&BTreeMap::new()).map(String::as_str), Some("1:"));
}
