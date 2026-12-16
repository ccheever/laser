// The oracle compiles this against a separate, instrumented copy of each
// adapter. The ordinary integration build contains no switches.
thread_local! {
    static CHANGE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static RESTORE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REACHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SKIP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn check_entries() {
    let literal = "a\n\t\r\0\x7f\"\\β";
    assert_eq!(lean_string::string(literal), contract::lean::string(literal));
    let mut original = crate::rng::Rng::new(1);
    let mut r = rng::Rng::new(1);
    assert_eq!(r.next_u64(), original.next_u64());
    assert_eq!(r.below(1), original.below(1));
    assert_eq!(r.chance(1, 1), original.chance(1, 1));
    assert_eq!(
        r.pick(&[7, 9, 10, 12, 15]),
        original.pick(&[7, 9, 10, 12, 15])
    );
    assert_eq!(r.range(3, 3), original.range(3, 3));
    assert_eq!(r.weighted(&[0, 1]), original.weighted(&[0, 1]));
    let mut c = census::Census::default();
    let mut stock = crate::census::Census::default();
    let v = ["== x", "outcome refused", "# SlotType"].map(String::from);
    assert_eq!(refusal_class("SlotType"), crate::refusal_class("SlotType"));
    assert_eq!(c.observe(&v).len(), stock.observe(&v).len());
    assert_eq!(c.passed(), stock.passed());
    let mut m = mirror::Mirror::default();
    let mut old = crate::mirror::Mirror::default();
    let mut delta = vec![
        129, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 65, 4, 0, 1, 0, 0, 0, 97, 0, 0, 0, 0,
    ];
    assert_eq!(m.apply(&delta), old.apply(&delta));
    let id = exact_core::SlotId {
        slot: 1,
        generation: 0,
    };
    assert_eq!(m.test_id(id), old.test_id(id));
    assert_eq!(m.preorder(), old.preorder());
    delta.truncate(1);
    assert_eq!(m.apply(&delta), old.apply(&delta));
    let p = contract::compile("component App\n  state n = 0\n  view\n    text \"go\"\n").unwrap();
    let obs = ["slot n none".to_owned()];
    assert_eq!(
        state_path::value(&p, &obs, "n"),
        crate::state_path::value(&p, &obs, "n")
    );
    assert_eq!(state_path::item("[true]", 0, '[', ']'), Some("true"));
}

pub fn check() {
    check_entries();
    let mut refused = 0;
    for i in 1..=ENTRIES {
        SKIP.set(i);
        let caught = std::panic::catch_unwind(check_entries).is_err();
        SKIP.set(0);
        assert!(caught, "surviving adapter bypass {i}");
        // Corrupt the completed call, then repeat against the same
        // corruption with just this adapter returning the Rust answer.
        CHANGE.set(i);
        REACHED.set(false);
        let caught = std::panic::catch_unwind(check_entries).is_err();
        assert!(REACHED.get() && caught, "unused K reply {i}");
        RESTORE.set(i);
        REACHED.set(false);
        check_entries();
        assert!(REACHED.get(), "substitution skipped K {i}");
        CHANGE.set(0);
        RESTORE.set(0);
        refused += 1;
    }
    println!("DT_BYPASS {refused}");
    println!("DT_SUBSTITUTIONS {refused}");
}
