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

fn adapter_calls() {
    macro_rules! compare {
        ($op:expr, $call:ident($($arg:expr),*)) => {{
            let want = reference::$call($($arg),*);
            adapter::k::take_calls();
            let got = adapter::$call($($arg),*);
            assert_eq!(adapter::k::take_calls(),1u64 << $op,"K bypassed in {}",stringify!($call));
            assert_eq!(got,want);
        }};
    }
    let s = "[[piece]]\npath='a'\nceiling=1";
    compare!(0, ceiling("ceiling=1".parse().unwrap()));
    compare!(1, validate(s));
    compare!(2, ceilings(s));
    compare!(3, transition("", s));
    compare!(5, is_counted("src/lib.rs"));
    compare!(6, source_lines("src/lib.rs", "// hi\nx\n"));
    for retiring in [false, true] {
        let expected = reference::revision_transition("", s, "").unwrap();
        adapter::k::take_calls();
        let actual = if retiring {
            adapter::revision_transition_retiring("", s, "", &Default::default())
        } else {
            adapter::revision_transition("", s, "")
        }
        .unwrap();
        assert_eq!(adapter::k::take_calls(), 1 << 4, "K bypassed in revision");
        assert_eq!(actual.failures, expected.failures);
        assert_eq!(actual.checked_ceilings, expected.checked_ceilings);
        assert_eq!(actual.source_owner("a/x"), expected.source_owner("a/x"));
        assert_eq!(
            adapter::k::take_calls(),
            1 << 4,
            "K bypassed in owner lookup"
        );
    }
    println!("piece-table adapter calls matched the reference and crossed the K ABI");
}
