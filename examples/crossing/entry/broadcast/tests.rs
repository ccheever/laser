//! @ref LLP 0049.017.013.014#repeated-words
use super::{Trial, fs, ready, select};

const CODE: &str = include_str!("lanes.lsrm");
const FLAGS: &[&str] = &["--observe-values"];

fn sample(label: &str, k: &str) -> Trial {
    let t = Trial::new(label);
    t.write("deposit.lsrk", k);
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t
}

#[test]
fn broadcast_checks_both_engines_and_group_edges() {
    if !ready() {
        return;
    }
    let t = sample("broadcast", include_str!("../layout/flowline.lsrk"));
    select(&t, CODE, "lane", FLAGS, true);
    let proof = fs::read_to_string(t.0.join("lane/selection.lean")).unwrap();
    let (context, _) = proof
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
    let transition = "group at pc 65 cannot establish a transition to its next group";
    let frame = "group refused a guard, frame, access, register, stride, path or budget";
    for (from, to, reason) in [
        ("dup v5.4s,v3.s[3]", "dup v5.4s,v3.s[2]", transition),
        ("v0.s[0]=v0.s[3] ", "", frame),
        ("v0.s[0]=v0.s[3]", "v0.s[0]=v7.s[0]", "keep source"),
        ("v0.s[0]=v0.s[3]", "v0=v0.s[3]", "repeated"),
        ("v0.s[0]=v0.s[3]", "v0.s[0]=v0.s[1]", "keep source"),
        ("v0.s[0]=v0.s[3]", "v0.s[0]=v0", "lane"),
        (",v0,v1", ",v1", frame),
        // Only the entry disagrees. The loop still preserves equality.
        (
            "dup v0.4s,w4\n\tbulk:",
            "dup v0.4s,w4\n\t\tins v0.s[0],w1\n\tbulk:",
            "group disagrees on cells, carries, transition",
        ),
        // Only the exit disagrees. v3 holds the first half's sum.
        ("umov w4,v0.s[3]", "umov w4,v3.s[3]", transition),
        // Only the backedge breaks the asserted equality. The exit,
        // source projection and incoming edge all still use lane 3.
        (
            "b.hs bulk",
            "b.lo finish\n\t\tins v0.s[0],w1\n\t\tb bulk\n\tfinish:",
            transition,
        ),
    ] {
        let bad = CODE.replacen(from, to, 1);
        assert_ne!(CODE, bad);
        let log = select(&t, &bad, "bad", FLAGS, false);
        assert!(log.contains(reason), "{from} => {to}: {log}");
    }
}

#[test]
fn two_lane_sources_follow_primary_order_at_a_second_join() {
    if !ready() {
        return;
    }
    let t = sample("two-lanes", include_str!("../values/ribbon.lsrk"));
    // Every route to the scalar group has to establish both facts.
    let code = include_str!("../joins/ribbon.lsrm")
        .replace(
            "carry prev=w4,slope=w5",
            "carry slope=v5.s[3],prev=v3.s[3] keep w4=v3.s[3] w5=v5.s[3]",
        )
        .replace(
            "cmp w1,#8\n\t\tb.lo tail\n\t\tins v3.s[3],w4\n\t\tins v5.s[3],w5",
            "ins v3.s[3],w4\n\t\tins v5.s[3],w5\n\t\tcmp w1,#8\n\t\tb.lo tail",
        )
        .replace(
            "\ttail:\n",
            "\t\tins v3.s[3],w4\n\t\tins v5.s[3],w5\n\ttail:\n",
        );
    select(&t, &code, "swapped", FLAGS, true);
    let wrong = code.replace("w5=v5.s[3]", "w5=v3.s[3]");
    assert!(select(&t, &wrong, "bad", FLAGS, false).contains("group"));
}

#[test]
fn kept_component_is_not_the_sum() {
    if !ready() {
        return;
    }
    let t = sample("component", include_str!("../layout/flowline.lsrk"));
    // The entry splits the origin into 1 and origin-1, wrapping at
    // zero. The copy of the second component cannot equal the sum.
    let code = CODE
        .replace(
            "v0.s[3] keep v7=0 v0.s[0]=v0.s[3] v0.s[1]=v0.s[3] v0.s[2]=v0.s[3]",
            "v16.s[0]+%v0.s[3] keep v7=0 v17=v0.s[3]",
        )
        .replace(",v7,nzcv", ",v7,v16,v17,nzcv")
        .replace(
            "\tbulk:\n",
            concat!(
                "\t\tmovi v16.4s,#1\n\t\tsub v0.4s,v0.4s,v16.4s\n\t\tdup v17.4s,v0.s[3]\n",
                "\tbulk:\n\t\tdup v0.4s,v16.s[0]\n\t\tadd v0.4s,v0.4s,v17.4s\n"
            ),
        )
        .replace(
            "cmp w1,#8\n\t\tb.hs bulk",
            "dup v17.4s,v0.s[3]\n\t\tmovi v16.4s,#0\n\t\tcmp w1,#8\n\t\tb.hs bulk",
        );
    select(&t, &code, "split", FLAGS, true);
    let overlap = code.replace("v17=v0.s[3]", "v0=v0.s[3]");
    assert!(select(&t, &overlap, "bad", FLAGS, false).contains("repeated"));
    let false_copy = code.replace("v17=v0.s[3]", "v17=v16.s[0]");
    assert!(select(&t, &false_copy, "bad", FLAGS, false).contains("group"));
}
