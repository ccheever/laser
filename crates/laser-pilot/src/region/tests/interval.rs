//! @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
use super::*;

const FOLD: &str = include_str!("../../../../../examples/direct/holdouts/buckets.lsrk");
const FORWARD: &str = include_str!("../../../../../examples/direct/holdouts/buckets.lsrm");

#[test]
fn nested_loan_uses_the_requested_table_and_both_loop_directions() {
    let m = checked(FOLD);
    let mut g = good(&m, FORWARD);
    let sample = "[0,2,2,4] [2,7,0,5] [7,11,9223372036854775827] => 161";
    for table in ["items", "values", "missing"] {
        assert!(
            g.prepare_interval(table, true, "items", 192, 0, "values", 200)
                .is_err()
        );
    }
    let proof = g
        .prepare_interval("parts", true, "items", 192, 0, "values", 200)
        .unwrap();
    assert!(
        proof.contains("plan.layout.full = true")
            && proof.contains("#print axioms checkedInterval")
    );
    assert!(g.replay(sample, 1000).unwrap());
    assert!(g.replay("[0,0,0,2,2,2] [0,0] [7] => 23", 1000).unwrap());
    assert!(
        g.replay("[0,2] [0,0,1,2] [7,9] => 18446744073709551615", 1000)
            .unwrap()
    );
    assert!(g.replay(sample, 1000).unwrap());

    let m = checked(SOLVE);
    let mut solver = good(&m, WHOLE);
    solver
        .prepare_interval("graph", true, "edges", 580, 0, "incoming", 588)
        .unwrap();
    assert!(
        solver
            .replay(&format!("{SELF} => 3 [3,3,3,3] [3,2,3,3]"), 10000)
            .unwrap()
    );
    // The second row has already written both outputs when the first
    // row is reached. Neither edit invalidates a read-only loan.
    let rows = "[4294967295,4294967295,0,2,4294967295,4294967295,2,4]";
    let zeros = "[0,0,0,0,0,0,0,0]";
    let uses = "[1,0,0,0,2,0,0,0]";
    let input = format!("{rows} [4,63,0,63] {zeros} {uses} {zeros} {zeros} 3");
    assert!(!solver.replay(&input, 10000).unwrap());
    assert_eq!(solver.report.instructions[147].visits, 9);
}

#[test]
fn full_coverage_cannot_be_silently_downgraded() {
    let m = checked(FOLD);
    let dropped = FORWARD.replace("    cmp w7, w4\n    b.ne bad\n", "");
    let mut g = good(&m, &dropped);
    assert!(
        g.prepare_interval("parts", true, "items", 184, 0, "values", 192)
            .is_err()
    );
    let weaker = g
        .prepare_interval("parts", false, "items", 184, 0, "values", 192)
        .unwrap();
    assert!(weaker.contains("plan.layout.full = false"));
    // A bounds claim cannot hide the difference from the K specification.
    assert!(
        g.replay("[0,2] [0,0,1,2] [7,9]", 1000)
            .unwrap_err()
            .contains("Pilot")
    );
    let moved = FORWARD.replace("finish:\n", "finish:\n    mov x13, #0\n");
    let mut g = good(&m, &moved);
    assert!(
        g.prepare_interval("parts", true, "items", 196, 0, "values", 204)
            .is_ok()
    );
}

#[test]
fn concrete_replay_checks_each_position_even_for_equal_pairs() {
    let m = checked(FOLD);
    let mut g = good(&m, FORWARD);
    g.prepare_interval("parts", true, "items", 192, 0, "values", 200)
        .unwrap();
    let sample = "[0,4] [0,0,0,0] [0] => 1";
    assert!(g.replay(sample, 1000).unwrap());
    // Deliberately corrupt the proposed replay information. Both loads
    // would still see identical zeros and every byte would be in bounds.
    g.watch.as_mut().unwrap().first = 12;
    assert!(g.replay(sample, 1000).unwrap_err().contains("interval"));
    let freed = FORWARD.replace("    add x7, x7, #2", "    mov x8, #0\n    add x7, x7, #2");
    let mut g = good(&m, &freed);
    g.prepare_interval("parts", true, "items", 196, 0, "values", 204)
        .unwrap();
    assert!(g.replay(sample, 1000).unwrap());
}
