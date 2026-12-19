//! @ref LLP 0049.017.013.007#obligations-at-a-join
use super::{Trial, ready, select};

const VALUES: &[&str] = &["--observe-values"];
const LIFT: &str = include_str!("lift.lsrm");
const MIDDLE: &str = include_str!("middle.lsrm");
const WIDE: &str = include_str!("wide.lsrm");

fn trial(label: &str) -> Trial {
    let t = Trial::new(label);
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    t
}

fn refuse(t: &Trial, src: &str, changes: &[(&str, &str)]) {
    for &(old, new) in changes {
        let changed = src.replacen(old, new, 1);
        assert_ne!(src, changed);
        select(t, &changed, "bad", VALUES, false);
    }
}

#[test]
fn arrival_and_progress() {
    if !ready() {
        return;
    }
    let t = trial("group-incoming");
    let exact = MIDDLE.replace("cmp w1,#4", "sub w7,w1,#0\n\t\tcmp w7,#4");
    select(&t, &exact, "lower", VALUES, true);
    let report = select(&t, MIDDLE, "middle", VALUES, true);
    assert!(report.contains(
        r#""group_points":[{"pc":6,"width":8,"lo":8,"hi_exclusive":4294967296,"remaining":1}"#
    ));
    assert!(report.contains(r#""width":4"#));
    refuse(
        &t,
        MIDDLE,
        &[
            ("in 8..", "in 9.."),
            ("b.lo middle", "b.lo body"),
            ("cmp w1,#4", "cmp w4,#4"),
            ("cmp w1,#4", "sub w7,w1,#1\n\t\tcmp w7,#3"),
            ("addv s2,v2.4s", "addv s2,v3.4s"),
            ("sub w4,w4,w7", "add w4,w4,w7"),
            ("b.lo tail", "b.lo middle"),
            ("cmp w1,#4", "ldr q0,[x0]\n\t\tcmp w1,#4"),
        ],
    );
    let x = "group middle 4 remaining w1 carry total=w4";
    let y = "group tail 1 remaining w1 carry total=w4";
    refuse(
        &t,
        MIDDLE,
        &[(&format!("{x}\n\t{y}"), &format!("{y}\n\t{x}"))],
    );
}

#[test]
fn equal_registers_can_hide_different_stores() {
    if !ready() {
        return;
    }
    let t = trial("group-stores");
    let diamond = LIFT.replace(
        "str w9,[x0]",
        "cbz w4,other\n\t\tstr w9,[x0]\n\t\tb common\n\tother:\n\t\tstr w9,[x0]\n\tcommon:",
    );
    select(&t, &diamond, "both", VALUES, true);
    refuse(
        &t,
        &diamond,
        &[
            ("other:\n\t\tstr w9,[x0]", "other:\n\t\tstr w8,[x0]"),
            ("str w9,[x0]\n\t\tb common", "b common"),
            ("str w8,[x2]", "str w8,[x0]"),
        ],
    );
}

#[test]
fn two_ways_to_the_result_store() {
    if !ready() {
        return;
    }
    let t = trial("group-result");
    let end = LIFT.replace(
        "entry:",
        "group done 0 remaining w1 in 0..<1 carry total=w4\n\tentry:",
    );
    select(&t, &end, "end", VALUES, true);
    refuse(
        &t,
        &end,
        &[
            ("0..<1", "0..<2"),
            ("b.lo done", "b.hs done"),
            ("b.lo done", "b.lo tail"),
            (
                "b.lo done",
                "b.lo miss\n\t\tb hit\n\tmiss:\n\t\tcbz w4,done\n\t\tb done\n\thit:",
            ),
            (
                "b.lo done",
                "b.lo miss\n\t\tb hit\n\tmiss:\n\t\tmov w4,w1\n\t\tb done\n\thit:",
            ),
            ("b tail", "b done"),
            ("cbnz w1,one", "cbnz w4,one"),
        ],
    );
}

#[test]
fn multiple_groups_can_share_a_procedure_budget() {
    if !ready() {
        return;
    }
    let t = trial("group-long");
    let result = select(&t, WIDE, "wide", VALUES, true);
    assert!(result.contains(r#""private_frame_bytes":16"#));
    let island = WIDE
        .replace(
            "group last",
            "group island 1 remaining w1 carry total=w4\n\tgroup last",
        )
        .replace("difference:", "island:\n\t\tb last\n\tdifference:");
    select(&t, &island, "bad", VALUES, false);
    refuse(
        &t,
        WIDE,
        &[
            ("clobber x8\n", "clobber x8,x2\n"),
            (
                "sub w8,w6,w7\n\t\tret",
                "comptime for k in 0..<82:\n\t\t\tsub w8,w6,w7\n\t\tret",
            ),
            (
                "cmp w1,#12",
                "comptime for k in 0..<155:\n\t\t\tmov w4,w4\n\t\tcmp w1,#12",
            ),
        ],
    );
}

#[test]
fn both_limits_include_private_work() {
    if !ready() {
        return;
    }
    let t = trial("group-limits");
    // Tail has 14 distinct words, including the three-word exit.
    let padded = |n| {
        LIFT.replace(
            "cbnz w1,one",
            &format!("comptime for k in 0..<{n}:\n\t\t\tcmp w1,#0\n\t\tcbnz w1,one"),
        )
    };
    select(&t, &padded(242), "distinct", VALUES, true);
    assert!(select(&t, &padded(243), "bad", VALUES, false).contains("group exceeds path budget"));
    // Mixed has 47 main words and shares its four-word exit. Add
    // nine more calls, four comparisons and a 96-word leaf.
    let limit = include_str!("../groups/mixed.lsrm")
        .replace(
            "bl difference",
            "comptime for k in 0..<10:\n\t\t\tbl difference",
        )
        .replace(
            "sub w13,w6,w7",
            "comptime for k in 0..<95:\n\t\t\tsub w13,w6,w7",
        )
        .replace(
            "cmp w1,#3",
            "comptime for k in 0..<4:\n\t\t\tcmp w1,#3\n\t\tcmp w1,#3",
        );
    // @ref LLP 0049.017.013.008#one-lookup-law
    select(&t, &limit, "aggregate", VALUES, true);
    // Same coverage and program size. On a short second view visit the
    // already reachable jump twice by redirecting only the first branch.
    let shared = limit
        .replace("0..<4:", "0..<3:")
        .replace("done:", "via:\n\t\tb done\n\tdone:");
    select(&t, &shared, "shared", VALUES, true);
    let extra = shared.replacen("b.lo done", "b.lo via", 1);
    assert!(select(&t, &extra, "bad", VALUES, false).contains("group exceeds path budget"));
}

#[test]
fn declared_and_undeclared_shared_suffixes() {
    if !ready() {
        return;
    }
    let t = trial("group-shared");
    let shared = WIDE
        .replace("b.lo last", "b.lo shared")
        .replace("difference:", "shared:\n\t\tb last\n\tdifference:");
    select(&t, &shared, "suffix", VALUES, true);
    let split = shared.replace(
        "group last",
        "group shared 1 remaining w1 carry total=w4\n\tgroup last",
    );
    select(&t, &split, "point", VALUES, true);
    refuse(
        &t,
        &split,
        &[
            ("ldp x29,x30,[sp],#16\n\t\t", ""),
            ("b.lo done", "b.lo shared"),
        ],
    );
}

#[test]
fn instruction_positions_preserve_decisions() {
    if !ready() {
        return;
    }
    let t = trial("group-position");
    let pad = |n| {
        WIDE.replace(
            "cmp w1,#10",
            &format!("comptime for k in 0..<{n}:\n\t\t\tmov w4,w4\n\t\tcmp w1,#10"),
        )
    };
    select(&t, &pad(161), "high", VALUES, true);
    assert!(select(&t, &pad(162), "bad", VALUES, false).contains("group exceeds path budget"));
    let supply = include_str!("../frames/supply.lsrm");
    select(&t, supply, "rooms", VALUES, true);
    let wrong = supply.replace("sub w1,w1,#14", "sub w1,w1,#13");
    assert_ne!(supply, wrong);
    assert!(select(&t, &wrong, "bad", VALUES, false).contains("group refused"));
}
