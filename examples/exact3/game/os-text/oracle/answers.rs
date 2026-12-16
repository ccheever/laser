// The same public operation runs on both implementations. The challenge
// changes one successful K output. A fallback to stock hides that change.
fn check_answer<T: PartialEq>(stock: impl Fn() -> T, port: impl FnOnce() -> T) {
    let expected = stock();
    let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(port));
    let answer = if std::env::var_os("PORT_RETURN_STOCK").is_some() {
        eprintln!("@answer=stock");
        Ok(stock())
    } else {
        actual
    };
    let same = answer.is_ok_and(|value| value == expected);
    if std::env::var_os("PORT_CHANGE_ENTRY").is_some() {
        assert!(!same, "adapter hid a changed K output");
    } else {
        assert!(same, "adapter differed from stock before mutation");
    }
}
