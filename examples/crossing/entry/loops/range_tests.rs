//! @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
use super::{Trial, block_tests::exercise, ready, select};

const K: &str = include_str!("traverse.lsrk");
const T: &str = include_str!("traverse.lsrm");

#[test]
fn handoff_reestablishes_all_values_and_the_full_extent() {
    exercise(
        "ranges-handoff",
        K,
        T,
        &[
            ("range 2", "range 0", "range number"),
            ("range 2", "range 3", "missing iterate"),
            (
                "read range 2 index w3 remaining w1",
                "read range 2 index w3 remaining w1 in 0..<8",
                "range 1 at pc",
            ),
            ("mov w1,w3", "mov w1,w1", "range 1 at pc"),
            (
                "mov w3,#0\n\t\tmov w4,w5",
                "mov w3,w1\n\t\tmov w4,w5",
                "range 1 at pc",
            ),
            ("mov w4,w5", "mov w4,w4", "range 1 at pc"),
            ("mov w1,w3", "cbz w1,write\n\t\tmov w1,w3", "range 1 at pc"),
        ],
    );
}

#[test]
fn reader_may_not_edit_or_reorder_the_two_fields() {
    // K supplies the named arguments in reverse declaration order.
    exercise(
        "ranges-reader",
        K,
        T,
        &[
            (
                "cbz w6,skip",
                "str w6,[x0,w3,uxtw #2]\n\t\tcbz w6,skip",
                "write permission",
            ),
            (
                "str w5,[x2]\n\t\tstr w4,[x2,#4]",
                "str w4,[x2]\n\t\tstr w5,[x2,#4]",
                "range 2 at pc",
            ),
            ("str w4,[x2,#4]", "str w4,[x2]", "result slots"),
            ("str w4,[x2,#4]", "", "result slots"),
            ("str w5,[x2]", "str w4,[x2,#4]", "result slots"),
            ("pos=w5,total=w4", "total=w4", "source local"),
            ("cbz w1,done", "cbz w6,done", "operand"),
        ],
    );
}

#[test]
fn no_range_can_be_skipped_or_reentered() {
    exercise(
        "ranges-transfer",
        include_str!("calibrate.lsrk"),
        include_str!("calibrate.lsrm"),
        &[
            ("eor w5,w5,w4", "eor w5,w5,w3", "range 2 at pc"),
            ("b gather", "cbz w1,fold\n\t\tb gather", "range 1 at pc"),
            ("b fold", "cbz w1,mix\n\t\tb fold", "range 3 at pc"),
            ("b mix", "cbz w1,done\n\t\tb mix", "range 2 at pc"),
            ("range 3", "range 4", "missing iterate"),
        ],
    );
}

#[test]
fn zero_index_requires_a_fresh_entry() {
    // Treating the dispatch index as zero on this backedge would
    // reset SIMD lanes at the ninth element.
    exercise(
        "ranges-dispatch",
        K,
        include_str!("pipeline.lsrm"),
        &[
            ("mov w8,#1", "mov w8,#2", "range 2 at pc"),
            ("b tail", "b scan", "range 2 at pc"),
            ("b.hs visit", "b.hs scan", "range 2 at pc"),
            ("in 8..", "in 9..", "range 2 at pc"),
        ],
    );
}

#[test]
fn record_return_defaults_to_range_one() {
    if !ready() {
        return;
    }
    let t = Trial::new("ranges-pair");
    let k = K.split_once("\tvar total").unwrap().0.to_owned()
        + "\treturn Results(score:speed,position:pos)\n";
    t.write("deposit.lsrk", &k);
    let code = T.split_once("\treset:").unwrap().0.replace(
        "\titerate read range 2 index w3 remaining w1 carry pos=w5,total=w4\n",
        "",
    ) + "\treset:\n\t\tstr w5,[x2]\n\t\tstr w4,[x2,#4]\n\t\tmov w0,#0\n\t\tret\n";
    for (i, header) in ["write", "write range 1"].into_iter().enumerate() {
        let code = code.replace("iterate write", &format!("iterate {header}"));
        assert!(select(&t, &code, &format!("ok{i}"), &[], true).contains("ranges-u32-trace"));
    }
    let bad = k.replace("score:speed,position:pos", "position:speed,score:pos");
    t.write("deposit.lsrk", &bad);
    assert!(select(&t, &code, "bad", &[], false).contains("range 1 at pc"));
}

#[test]
fn statement_and_expansion_budgets_cover_all_ranges() {
    if !ready() {
        return;
    }
    let t = Trial::new("ranges-budget");
    // 16 checked statements including the two captures for the record.
    for extra in [240, 241] {
        let k = K.replace("\treturn", &("\tpos=pos\n".repeat(extra) + "\treturn"));
        t.write("deposit.lsrk", &k);
        let log = select(&t, T, &format!("limit{extra}"), &[], extra == 240);
        if extra > 240 {
            assert!(log.contains("256 K statements"), "{log}");
        }
    }
    let k = K.replace(
        "\t\tif item",
        &("\t\tif item!=0: total=total\n".repeat(9) + "\t\tif item"),
    );
    t.write("deposit.lsrk", &k);
    assert!(select(&t, T, "expanded", &[], false).contains("1024 expanded K steps"));
}

#[test]
fn expression_growth_and_reuse_of_consumed_addresses_are_refused() {
    if !ready() {
        return;
    }
    let t = Trial::new("ranges-limits");
    t.write("deposit.lsrk", K);
    let repeated = T.replace(
        "str w5,[x2]",
        &("add w5,w5,w5\n\t\t".repeat(9) + "str w5,[x2]"),
    );
    let err = select(&t, &repeated, "large", &[], false);
    assert!(err.contains("expression budget"), "{err}");
    let store =
        include_str!("pipeline.lsrm").replace("ldp q3,q6,[x6]", "ldp q3,q6,[x6]\n\t\tstr q3,[x6]");
    let err = select(&t, &store, "write", &[], false);
    assert!(err.contains("operand"), "{err}");
}

#[test]
fn vector_sums_survive_a_scalar_edit_pass() {
    exercise(
        "ranges-vectors",
        include_str!("calibrate.lsrk"),
        include_str!("tuned.lsrm"),
        &[
            (
                "str w5,[x0,w6,uxtw #2]",
                "str w4,[x0,w6,uxtw #2]",
                "range 2 at pc",
            ),
            (
                "eor v3.16b,v3.16b,v1.16b",
                "eor v3.16b,v3.16b,v16.16b",
                "range 3 at pc",
            ),
        ],
    );
}
