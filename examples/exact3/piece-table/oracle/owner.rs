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

// This stage follows the ordinary differential assertions. Only the
// compiler binding sees the altered replies. A call counter alone cannot
// detect an adapter returning a second implementation's answer.
fn adapter_results() {
    use adapter::k::{check_replies, substitute};
    let s = "[[piece]]\npath='a'\nceiling=1";
    for file in ["src/lib.rs", "tests.rs"] {
        substitute(5, 0, b"");
        assert_eq!(
            adapter::is_counted(file),
            !reference::is_counted(file),
            "is_counted discarded K's result"
        );
    }
    substitute(6, 0, b"");
    assert_eq!(
        adapter::source_lines("x.rs", "x"),
        reference::source_lines("x.rs", "x") + 1
    );
    substitute(0, 0, b"41");
    assert_eq!(adapter::ceiling("ceiling=1".parse().unwrap()), Ok(Some(41)));
    substitute(1, 1 << 32, b"probe");
    assert_eq!(adapter::validate(s), Err("probe".into()));
    substitute(2, 0, b"probe\x007\0");
    assert_eq!(adapter::ceilings(s).unwrap()["probe"], 7);
    substitute(3, 1 << 32, b"probe");
    assert_eq!(adapter::transition("", s), Err("probe".into()));
    for retiring in [false, true] {
        substitute(4, 0, b"probe\0\x01a\x001\0b\x002\0\x01");
        let r = if retiring {
            adapter::revision_transition_retiring("", s, "", &Default::default())
        } else {
            adapter::revision_transition("", s, "")
        }
        .unwrap();
        assert_eq!(r.failures, ["probe"]);
        assert_eq!(r.checked_ceilings["b"], 2);
        substitute(4, 0, b"\x01\x01b\0");
        assert_eq!(r.source_owner("a/x"), Some("b"));
    }
    check_replies();
    let replaced = adapter::k::replaced();
    assert_eq!(replaced, 0x7f);
    println!("runtime substituted mask {replaced}");
    println!("piece-table adapter propagated substituted K results for every runtime entry");
}
