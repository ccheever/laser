//! @ref LLP 0049.017.013.015#revised-trial
use super::{LASER, Trial, fs, ready, select};

const HOT: &str = include_str!("hot.lsrm");
const SPEC: &str = include_str!("../layout/flowline.lsrk");
const FLAGS: &[&str] = &["--observe-values"];

fn sample(label: &str, source: &str) -> Trial {
    let t = Trial::new(label);
    t.write("deposit.lsrk", source);
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t
}

#[test]
fn scheduled_counters_and_lane_products() {
    if !ready() {
        return;
    }
    let t = sample("hot", SPEC);
    let row = select(&t, HOT, "hot", FLAGS, true);
    assert!(row.contains(r#""remaining_register":1,"remaining_add":8"#));
    let lean = fs::read_to_string(t.0.join("hot/selection.lean")).unwrap();
    let (context, _) = lean
        .split_once("theorem checked : Batch.decodeItems")
        .unwrap();
    t.write(
        "Checks.lean",
        &format!(
            "{context}{}\nend Laser.Entry\n",
            include_str!("Checks.lean")
        ),
    );
    t.run("lean", &["-DwarningAsError=true", "Checks.lean"], true);
    t.write("Slide.lean", include_str!("Slide.lean"));
    t.run("lean", &["-DwarningAsError=true", "Slide.lean"], true);
    // The prior constant must not be treated as an assumed fact.
    for (a, b, why) in [
        ("w1+8", "w1+9", "bias exceeds"),
        ("w1+8", "w1+0", "positive remaining bias"),
        ("w1+8", "w1+08", "positive remaining bias"),
        ("sub w1,w1,#8", "sub w1,w1,#7", "group refused"),
        ("subs w1,w1,#8", "subs w1,w1,#7", "group refused"),
        // An intervening compare discards carry. The branch now always
        // enters the loop even when fewer than eight cells remain.
        ("b.hs loop", "cmp w1,#0\n\t\tb.hs loop", "group"),
        ("b.hs loop", "b.ne loop", "group"),
        ("add w1,w1,#8", "add w1,w1,#7", "group refused"),
        (
            "mla v0.4s,v26.4s,v0.s[2]",
            "mla v0.4s,v26.4s,v0.s[1]",
            "group at pc 11",
        ),
        ("v26=[0,0,0,1]", "v26=[0,0,0,2]", "group"),
    ] {
        let bad = HOT.replacen(a, b, 1);
        assert_ne!(bad, HOT);
        let log = select(&t, &bad, "bad", FLAGS, false);
        assert!(log.contains(why), "{a} -> {b}: {log}");
    }
}

#[test]
fn scalar_cleanup_can_hide_a_different_branch() {
    if !ready() {
        return;
    }
    let t = sample("schedule-identity", SPEC);
    // At n=16 HI leaves eight words for scalar cleanup. Observable
    // values alone cannot establish that the requested HS was selected.
    let row = select(
        &t,
        &HOT.replace("b.hs loop", "b.hi loop"),
        "alt",
        FLAGS,
        true,
    );
    let words = row
        .split_once(r#""words":["#)
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let branch: u32 = words.split(',').nth(30).unwrap().trim().parse().unwrap();
    assert_eq!(branch, 0x54fffda8);
    assert_ne!(branch, 0x54fffda2);
}

#[test]
fn counter_offset_is_independent_of_width() {
    if !ready() {
        return;
    }
    let t = sample("offset", SPEC);
    let code=HOT.replace("w1+8","w1+4")
        .replace("sub w1,w1,#8\n\tloop:", "sub w1,w1,#4\n\tloop:")
        .replace("subs w1,w1,#8\n\t\tb.hs loop\n\t\tadd w1,w1,#8",
            "cmp w1,#12\n\t\tb.lo cleanup\n\t\tsub w1,w1,#8\n\t\tb loop\n\tcleanup:\n\t\tsub w1,w1,#4");
    let row = select(&t, &code, "four", FLAGS, true);
    assert!(row.contains(r#""remaining_register":1,"remaining_add":4"#));
    // An eleventh remaining physical word permits only one full trip.
    let log = select(
        &t,
        &code.replace("cmp w1,#12", "cmp w1,#11"),
        "wrong",
        FLAGS,
        false,
    );
    assert!(log.contains("group at pc 11"), "{log}");
}

#[test]
fn counted_window_uses_the_same_displacement_on_both_incoming_edges() {
    if !ready() {
        return;
    }
    let t = sample("counted-bias", include_str!("../frames/delta.lsrk"));
    // The physical counter is also the offset of the final four-word
    // load. Both the short input and the preceding loop must establish it.
    let body = include_str!("../windows/window.lsrm")
        .replace("cases remaining w1", "cases remaining w1+4")
        .replace("b.lo last", "b.lo setup")
        .replace(
            "\tlast:\n\t\tsub w6,w1,#4",
            "\tsetup:\n\t\tsub w1,w1,#4\n\tlast:\n\t\tmov w6,w1\n\t\tadd w1,w1,#4",
        );
    let row = select(&t, &body, "counted", FLAGS, true);
    assert!(row.contains(r#""remaining_register":1,"remaining_add":4"#));
    let skip = body.replace("b.lo setup", "b.lo last");
    let why = select(&t, &skip, "bad", FLAGS, false);
    assert!(why.contains("group"), "{why}");
}

#[test]
fn multiply_an_independent_view_by_an_arbitrary_word() {
    if !ready() {
        return;
    }
    let t = sample("gain", include_str!("gain.lsrk"));
    let body = include_str!("gain.lsrm");
    select(&t, body, "gain", FLAGS, true);
    // The ABI header follows the source filename supplied by select().
    t.write(
        "client.c",
        &include_str!("gain.c").replace("gain.h", "deposit.h"),
    );
    t.run(
        "clang",
        &[
            "-std=c11",
            "-Wall",
            "-Werror",
            "-O2",
            "-Igain",
            "client.c",
            "gain/lib.a",
            "-o",
            "client",
        ],
        true,
    );
    t.run("./client", &[], true);
    // The source register is partially initialized. A different lane is absent.
    let bad = body.replacen("v1.4s,v2.s[2]", "v1.4s,v2.s[1]", 1);
    let log = select(&t, &bad, "bad", FLAGS, false);
    assert!(log.contains("group refused"), "{log}");
}

#[test]
fn inspect_the_entire_schedule_without_authorizing_it() {
    if !ready() {
        return;
    }
    let t = sample("schedule", SPEC);
    let query = |code: &str, ok| {
        t.write("whole.lsrm", code);
        t.run(
            LASER,
            &["query", "entry", "deposit.lsrk", "whole.lsrm", "--json"],
            ok,
        )
    };
    let whole = include_str!("whole.lsrm");
    let log = query(whole, true);
    assert_eq!(log.matches(r#""instruction":"mla "#).count(), 48);
    assert_eq!(
        log.matches(r#""unproved_alignment_slack_bytes":15"#)
            .count(),
        3
    );
    assert!(log.contains(r#""post":true,"access_offset":0,"writeback_bytes":32"#));
    assert!(log.contains(r#""proved":false,"selectable":false"#));
    assert!(log.contains(r#""pending":["access_bounds","termination","equivalence"]"#));
    select(&t, whole, "bad", FLAGS, false);
    // A destructive destination is also an input at the inline boundary.
    let uninit = whole.replace("edit sums", "out sums");
    let why = query(&uninit, false);
    assert!(why.contains("inline output before definition"), "{why}");
    let uninit = whole.replace("mov v24.16b,v16.16b", "mov v25.16b,v16.16b");
    let why = query(&uninit, false);
    assert!(why.contains("undefined"), "{why}");
    // Query data flow separately from extent proofs. An AND cannot
    // confer edit rights, manufacture a root, or expose high ABI bits.
    t.write("deposit.lsrk", include_str!("gain.lsrk"));
    // Two paths to the same rounded base retain slack even after a
    // signed post-index change. A different root at the join must fail.
    let demo = "machine arm64 gain abi align 64:
\tclobber x0,x6
\tentry:
\t\tand x6,x0,#-16
\t\tcbz w1,join
\t\tand x6,x0,#-16
\tjoin:
\t\tstr w4,[x6],#4
\t\tstr w4,[x6],#-4
\t\tstr w4,[x6]
\t\tstr w4,[x5]
\t\tmov w0,#0
\t\tret
";
    let row = query(demo, true);
    assert_eq!(
        row.matches(r#""unproved_alignment_slack_bytes":15"#)
            .count(),
        3
    );
    let why = query(&demo.replacen("and x6,x0,", "and x6,x2,", 1), false);
    assert!(
        why.contains("inconsistent") || why.contains("read-only"),
        "{why}"
    );
    for (line, reason) in [
        ("neg wzr,w2", "register 31"),
        ("ubfx wzr,w2,#2,#2", "register 31"),
        ("eor wzr,w0,w1", "word difference"),
        ("eor wzr,w0,w2", "register 31"),
        ("and w6,w0,#12\n\t\tadd x6,x0,w6,uxtw #2", "arithmetic"),
        ("and x6,x0,#-16\n\t\tadd x6,x6,#4", "arithmetic"),
        ("and x6,x2,#-16\n\t\tstr w4,[x6]", "read-only"),
        ("and x6,x5,#-16", "alignment"),
        ("and w6,w0,#12\n\t\tstr w6,[x0]", "expected data"),
        ("and w6,w0,#12\n\t\tstr w4,[x6]", "expected view"),
        ("and x6,x0,#-8192", "alignment"),
        ("tst x4,#0x100000000", "unspecified upper bits"),
        ("fmov d0,x4", "unspecified upper bits"),
        ("movi v1.4s,#1\n\t\tmla v0.4s,v1.4s,v1.s[2]", "undefined"),
    ] {
        let code = format!(
            "machine arm64 gain abi align 64:\n\tclobber x0,x6,v0,v1,nzcv\n\tentry:\n\t\t{line}\n\t\tstr w4,[x5]\n\t\tmov w0,#0\n\t\tret\n"
        );
        let log = query(&code, false);
        assert!(log.contains(reason), "{line}: {log}");
    }
}
