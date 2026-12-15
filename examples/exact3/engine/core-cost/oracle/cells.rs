fn main() {
    for (family, n) in CELLS {
        for subject in ["baseline", "core"] {
            let cell = format!("{family}:{subject}:{n}");
            child(&cell);
            println!("completed {cell}");
        }
    }
    // Same inputs as hold_for_profile, with a fixed two turns to exercise
    // both branches of alternating replies, independent of host timing.
    let n = 10_000;
    let plan = decode(product::rows::BYTES);
    for op in [Op::Press(0), Op::One(0), Op::Insert(n), Op::Move] {
        let turns = repeat(product::rows::core(&plan), n, op, 2, u64::MAX);
        assert_eq!(turns, 2);
        println!("repeated {} {turns}", op.name(n));
    }
    let plan = decode(product::notes::BYTES);
    let turns = type_repeatedly(product::notes::core(&plan), n, 2, u64::MAX);
    assert_eq!(turns, 2);
    println!("repeated notes-type {turns}");
}
