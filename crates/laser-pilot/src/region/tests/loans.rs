//! @ref LLP 0047.001#follow-the-validated-field — no workload names
//! or register assignments enter the analysis.
use super::*;

const SWAP: &str = include_str!("../../../../../examples/direct/holdouts/swaps.lsrk");
const PAIRS: &str = include_str!("../../../../../examples/direct/holdouts/swaps.lsrm");

fn schedule(src: &str, k: u32, reg: u32, error: &str, label: &str) -> String {
    let before = format!("b.hs {error}\n    subs x{reg}, x{reg}, #{k}\n    b.ne {label}");
    let after = format!("sub x{reg}, x{reg}, #{k}\n    b.hs {error}\n    cbnz x{reg}, {label}");
    assert!(src.contains(&before));
    src.replace(&before, &after)
}

#[test]
fn keeps_the_compared_value_across_independent_work() {
    let solver = checked(SOLVE);
    for src in [
        WHOLE.to_string(),
        schedule(WHOLE, 2, 8, "invalid", "validate_edges"),
    ] {
        let mut g = good(&solver, &src);
        let s = &g.report.instructions[147];
        assert!(s.memory.as_ref().unwrap().conditional.is_some());
        let proof = s.loan.as_ref().expect("handler reload");
        assert_eq!(
            (
                proof.start,
                proof.exit,
                proof.reload,
                proof.lane,
                proof.add,
                proof.access
            ),
            (196, 220, 580, 0, 584, 588)
        );
        assert!(
            g.compare(&format!("{SELF} => 3 [3,3,3,3] [3,2,3,3]"), 10000, 10000)
                .unwrap()
        );
    }
    let m = checked(SWAP);
    for src in [PAIRS.to_string(), schedule(PAIRS, 1, 5, "invalid", "check")] {
        let mut g = good(&m, &src);
        let steps = g
            .report
            .instructions
            .iter()
            .filter_map(|s| s.loan.as_ref())
            .map(|l| (l.reload, l.lane, l.add, l.access))
            .collect::<Vec<_>>();
        assert_eq!(
            steps,
            [
                (40, 0, 44, 52),
                (40, 1, 48, 56),
                (40, 0, 44, 60),
                (40, 1, 48, 64)
            ]
        );
        g.replay("[7,9] [1,0] => 1 [9,7]", 1000).unwrap();
    }
}

#[test]
fn flag_liveness_and_comparison_liveness_are_different() {
    let m = checked(SWAP);
    for (middle, ok) in [
        ("mov x14, #0", true),
        ("lsr w6, w6, #1", false),
        ("mov x1, #0", false),
        ("cbz w3, join\n mov x6, #0\n join:", false),
        ("cbz w3, join\n mov x14, #0\n join:", true),
        ("ldp w6, w7, [x2]", false),
        ("ldp w12, w13, [x2], #8", true),
    ] {
        let src = PAIRS.replace("b.hs invalid", &format!("{middle}\n b.hs invalid"));
        let g = Region::parse(&m, &src).unwrap();
        let site = g
            .report
            .instructions
            .iter()
            .find(|s| s.text == "b.hs invalid")
            .unwrap();
        assert_eq!(site.flag_origin.as_deref(), Some("+20"), "{middle}");
        assert_eq!(site.guard, ok.then_some(20), "{middle}");
    }
    // Even though writeback is to an address register, W comparisons
    // observe its low half.
    let src = PAIRS.replace("cmp w6, w1", "cmp w6, w2\n ldp w12, w13, [x2], #8");
    let g = Region::parse(&m, &src).unwrap();
    assert_eq!(g.report.instructions[7].guard, None);
}

#[test]
fn claim_is_a_selector_not_a_premise() {
    let m = checked(SWAP);
    let mut g = good(&m, PAIRS);
    let proof = g.loan_proof("pairs", 40, 1, "a", 64).unwrap();
    assert!(proof.contains("0x8b070c09") && proof.contains("#print axioms checkedLoan"));
    for (src, r, lane, target, pc) in [
        ("a", 40, 1, "a", 64),
        ("pairs", 41, 1, "a", 64),
        ("pairs", 40, 0, "a", 64),
        ("pairs", 40, 1, "pairs", 64),
        ("pairs", 40, 1, "a", 65),
        ("pairs", 40, 1, "a", usize::MAX),
    ] {
        assert!(g.loan_proof(src, r, lane, target, pc).is_err());
    }
    // No publication can survive an earlier invocation or be inferred
    // from equal values. A rejected suffix must leave the edit untouched.
    g.replay("[5,6] [1,0,0,1] => 1 [5,6]", 1000).unwrap();
    g.replay("[5,6] [1,0,0,2] => 0 [5,6]", 1000).unwrap();
    g.report.instructions[16].loan.as_mut().unwrap().lane = 0;
    assert!(
        g.replay("[5,6] [1,1] => 1 [5,6]", 1000)
            .unwrap_err()
            .contains("invalid pairs lane")
    );
    // Reaching a different, equally bounded field is still a failed claim.
    let redirected = good(&m, &PAIRS.replace("x9, x0, x7", "x9, x0, x6"));
    assert!(redirected.loan_proof("pairs", 40, 1, "a", 64).is_err());
    assert!(redirected.loan_proof("pairs", 40, 0, "a", 64).is_ok());
}

#[test]
fn rejects_bypass_wrong_version_and_incomplete_validation() {
    let m = checked(SWAP);
    for (old, new) in [
        ("cbz w3, done", "cbz w3, exchange"),
        ("b.hs invalid", "b.hs done\n mov x6, #0"),
        ("b.hs invalid", "mov x6, #0\n b.hs invalid"),
        ("b.hs invalid", "subs x11, x5, #0\n b.hs invalid"),
        ("b.hs invalid", "b.hs exchange"),
        ("b.hs invalid", "b.hs invalid\n sub x5, x5, #1"),
        ("cmp w6, w1", "cmp w6, w3"),
        ("ldr w6, [x4], #4", "ldr w6, [x4], #8"),
        ("lsl #3", "lsl #2"),
    ] {
        let src = PAIRS.replace(old, new);
        assert_ne!(src, PAIRS);
        let g = Region::parse(&m, &src).unwrap();
        assert!(
            g.report.instructions.iter().all(|s| s.loan.is_none()),
            "{old} -> {new}"
        );
    }
    let edited = checked(&SWAP.replace("pairs:Slice", "edit pairs:Slice"));
    assert!(
        good(&edited, PAIRS)
            .loan_proof("pairs", 40, 0, "a", 52)
            .is_err()
    );
    let solver = checked(SOLVE);
    let g = good(
        &solver,
        &WHOLE.replace("ldp w11, w12, [x10]", "ldp w12, w11, [x10]"),
    );
    assert!(g.loan_proof("edges", 580, 0, "incoming", 588).is_err());
}

#[test]
fn a_loan_requires_its_exact_covered_consumer() {
    let m = checked(SWAP);
    let mut g = good(&m, PAIRS);
    let sample = "[7,9] [0,1] => 1 [9,7]";
    let sites = &mut g.report.instructions;
    sites[15].loan = sites[13].loan.take();
    assert!(
        g.replay(sample, 1000)
            .unwrap_err()
            .contains("invalid pairs lane")
    );
    let mut g = good(&m, PAIRS);
    g.report.instructions[15]
        .memory
        .as_mut()
        .unwrap()
        .conditional = None;
    assert!(
        g.replay(sample, 1000)
            .unwrap_err()
            .contains("without a covered access")
    );
}

#[test]
fn subtract_result_can_explain_zero_but_not_carry() {
    let m = checked(SWAP);
    for between in [
        "cbz w3, test\n mov x5, #1\n test:",
        "more:\n mov x5, #1\n cbnz x3, more",
    ] {
        for (condition, guard) in [("hs", None), ("ne", Some(20))] {
            let src = PAIRS.replace(
                "cmp w6, w1\n    b.hs invalid",
                &format!("subs x11, x5, #1\n {between}\n b.{condition} invalid"),
            );
            let g = Region::parse(&m, &src).unwrap();
            let s = g
                .report
                .instructions
                .iter()
                .find(|s| s.text == format!("b.{condition} invalid"))
                .unwrap();
            assert_eq!(s.flag_origin.as_deref(), Some("+20"));
            assert_eq!(s.guard, guard);
        }
    }
}

#[test]
fn only_one_established_empty_exception_can_cross_the_cut() {
    let m = checked(SOLVE);
    let original = good(&m, WHOLE);
    let proof = original
        .loan_proof("edges", 580, 0, "incoming", 588)
        .unwrap();
    assert!(proof.contains("some 46⟩") && proof.contains("At +184 x8"));
    for replace in [
        "cbz x8, clean\n cbz x8, clean",
        "mov x8, #0\n cbz x8, clean",
    ] {
        let src = WHOLE.replace("cbz x8, clean", replace);
        let g = good(&m, &src);
        assert!(g.report.instructions.iter().all(|s| s.loan.is_none()));
    }
}
