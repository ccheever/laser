/// An entry kind that is safe as a bundle filename on every host.
pub fn entry_identifier(value: &str) -> bool {
    let answer = plan_k_bindings::plan_entry_identifier(value.as_bytes()).unwrap();
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| eprintln!("K adapter called: entry"));
    answer
}
