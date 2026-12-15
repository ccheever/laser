#[path = "adapter/lib.rs"]
mod adapter;
fn owner_collision() {
    let after = "[[piece]]\npath = \"\\u0001\"\nceiling = 10\n";
    let expected = reference::revision_transition("", after, "").unwrap();
    let actual = adapter::revision_transition("", after, "").unwrap();
    for query in ["unowned/file.rs", "\u{1}", "\u{1}/file.rs"] {
        assert_eq!(
            actual.source_owner(query),
            expected.source_owner(query),
            "{query:?}"
        );
    }
}
