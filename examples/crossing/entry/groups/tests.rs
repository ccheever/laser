//! @ref LLP 0049.017.013.006#evidence-before-any-speed-claim
use super::{Trial, ready, select};

const GRANT: &[&str] = &["--observe-values"];
const LIFT: &str = include_str!("lift.lsrm");
const REPAIR: &str = include_str!("repair.lsrm");
const RIBBON: &str = include_str!("ribbon.lsrm");

fn refuse(t: &Trial, src: &str, changes: &[(&str, &str)]) {
    for &(old, new) in changes {
        let changed = src.replacen(old, new, 1);
        assert_ne!(src, changed);
        select(t, &changed, "refuse", GRANT, false);
    }
}

#[test]
fn cursors_are_real_pointers() {
    if !ready() {
        return;
    }
    let t = Trial::new("groups-scalar");
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    let three = include_str!("three.lsrm");
    select(&t, three, "old", &[], false);
    let result = select(&t, three, "ok", GRANT, true);
    for claim in [
        r#""group_pairs":3"#,
        r#""tail_pairs":1"#,
        "representable_view_ends",
        "_laser_k_groups__laser_lift",
    ] {
        assert!(result.contains(claim), "{claim}");
    }
    let mixed = include_str!("mixed.lsrm");
    assert!(select(&t, mixed, "calls", GRANT, true).contains(r#""private_frame_bytes":16"#));
    refuse(
        &t,
        mixed,
        &[
            ("clobber x13\n", "clobber x13,x12\n"),
            ("clobber x13\n", "clobber x13,x2\n"),
            ("sub w13,w6,w7", "add w13,w6,w7"),
        ],
    );
    refuse(
        &t,
        three,
        &[
            ("full 3", "full 1"),
            ("tail 1", "tail 2"),
            ("b.lo done", "b.hs done"),
            ("cmp w1,#3", "cmp w1,#2"),
            ("add x0,x0,#12", "add x0,x2,#12"),
            ("add x2,x2,#12", "add x2,x2,#8"),
            ("sub w1,w1,#3", "sub w1,w1,#2"),
            ("b tail", "b done"),
            ("ldr w6,[x0]", "ldr w6,[x0,#12]"),
            ("add x2,x2,#4", "add x2,x2,#8"),
            ("ldr w7,[x2]", "mov w2,w1\n\t\tldr w7,[x2]"),
        ],
    );
}

#[test]
fn projection_and_reload_use_the_whole_window() {
    if !ready() {
        return;
    }
    let t = Trial::new("groups-split");
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    let lift = select(&t, LIFT, "ok", GRANT, true);
    assert!(lift.contains(r#""model":"grouped-u32-values""#));
    let reload=LIFT.replace("stp q6,q7,[x0]", "umov w6,v6.s[0]\n\t\tstr w6,[x0]\n\t\tldr q2,[x0]\n\t\tumov w7,v2.s[0]\n\t\tins v6.s[0],w7\n\t\tstp q6,q7,[x0]");
    select(&t, &reload, "overlap", GRANT, true);
    refuse(&t, &reload, &[("str w6,[x0]", "str w6,[x0,#4]")]);
    refuse(
        &t,
        LIFT,
        &[
            ("v4+%v5", "v4+%v4"),
            ("total=w4", "total=w0"),
            ("v7,nzcv", "v7,v8,nzcv"),
            ("ldp q0,q1,[x0]", "ldp q0,q0,[x0]"),
            ("full 8", "full 17"),
            ("cmp w1,#8", "cmp w1,#7"),
            ("sub v5.4s,v5.4s,v1.4s", "sub v5.4s,v5.4s,v0.4s"),
            ("add v4.4s,v4.4s,v5.4s", "add v4.4s,v4.4s,v4.4s"),
            ("addv s4,v4.4s", ""),
            ("stp q6,q7", "stp q7,q6"),
            ("ldp q0,q1,[x0]", "add x7,x0,#4\n\t\tldp q0,q1,[x7]"),
        ],
    );
}

#[test]
fn masks_and_skipped_words() {
    if !ready() {
        return;
    }
    let t = Trial::new("groups-mask");
    t.write("deposit.lsrk", include_str!("../visit/repair.lsrk"));
    select(&t, REPAIR, "ok", GRANT, true);
    refuse(
        &t,
        REPAIR,
        &[
            ("dup v6.4s,w5", "dup v6.4s,w4"),
            ("stp q2,q3,[x2]", "stp q2,q3,[x2]\n\t\tins v6.s[1],w4"),
            ("bif v2.16b,v0.16b,v7.16b", "bif v2.16b,v0.16b,v6.16b"),
            ("v0.16b,v7.16b", "v0.16b,v16.16b"),
            ("ldp q0,q1,[x0]", "ldp q0,q1,[x0]\n\t\tstp q0,q1,[x0]"),
            ("bic v1.16b,v1.16b,v16.16b", ""),
            ("keep v6=w5", ""),
        ],
    );
}

#[test]
fn named_lane_survives_the_whole_group() {
    if !ready() {
        return;
    }
    let t = Trial::new("groups-stencil");
    t.write("deposit.lsrk", include_str!("../values/ribbon.lsrk"));
    select(&t, RIBBON, "ok", GRANT, true);
    refuse(
        &t,
        RIBBON,
        &[
            ("slope=v5.s[3]", "slope=v5.s[2]"),
            ("v1.16b,#12", "v1.16b,#8"),
            ("v1.16b,#12", "v1.16b,#11"),
            ("v3.s[3],w4", "v3.s[2],w4"),
            ("sub w1,w1,#8", "ins v5.s[3],w1\n\t\tsub w1,w1,#8"),
            ("umov w5,v5.s[3]", "umov w5,v5.s[2]"),
            ("ldr q0,[x0]", "add v7.4s,v5.4s,v5.4s\n\t\tldr q0,[x0]"),
            ("add x2,x2,#16", "add x2,x2,#20"),
        ],
    );
}
