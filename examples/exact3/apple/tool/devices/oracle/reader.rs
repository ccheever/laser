// Record both operands in the original traversal order. Debug text must
// preserve the actual typed comparison for each row in this fixture.
thread_local! {
    static ROWS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}
fn differs<T: PartialEq + std::fmt::Debug + ?Sized>(a: &T, b: &T, key: &impl ToString) -> bool {
    let left = format!("{a:?}");
    let right = format!("{b:?}");
    assert_eq!(left != right, a != b);
    ROWS.with(|rows| {
        for s in [key.to_string(), left, right] {
            assert!(!s.contains('\0'));
            rows.borrow_mut().push_str(&s);
            rows.borrow_mut().push('\0');
        }
    });
    a != b
}
fn emit(failures: &[String]) {
    ROWS.with(|rows| {
        println!(
            "{}",
            serde_json::json!([
                "reader",
                rows.take(),
                failures
                    .iter()
                    .map(|s| format!("{s}\n"))
                    .collect::<String>()
            ])
        )
    });
}
