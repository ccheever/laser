
#[test]
fn k_display_uses_current_field() {
    let mut f = Finding { line: String::new(), rule: Rule::Fence, report: Report::default() };
    assert_eq!(f.to_string(), "");
    f.line = "é\0β".into();
    assert_eq!(format!("{f}"), "é\0β");
}

#[test]
#[should_panic(expected = "invalid sector count")]
fn k_invalid_shift() {
    masks(32);
}

#[test]
#[should_panic(expected = "bound exceeds K count")]
fn k_large_bound() {
    Files::default().crash().states(0, u32::MAX as usize + 1, 0);
}
