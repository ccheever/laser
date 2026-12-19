//! @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
use super::{Trial, ready, select};

const SRC: &str = include_str!("brighten.lsrk");
const CODE: &str = include_str!("brighten.lsrm");
const GRANT: &[&str] = &["--commute-edits", "cells:1"];

#[test]
fn both_parties_must_select_the_actual_edit() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-scope");
    t.write("deposit.lsrk", SRC);
    let exact = CODE.replace("\tcommute cells range 1\n", "");
    for (i, (code, args, msg)) in [
        (CODE, &[][..], "must agree"),
        (&exact, GRANT, "must agree"),
        (CODE, &["--commute-edits", "cells:2"], "must agree"),
        (
            CODE,
            &["--commute-edits", "cells:1", "--commute-edits", "cells:1"],
            "duplicate",
        ),
        (CODE, &["--commute-edits", "cells:01"], "must agree"),
    ]
    .into_iter()
    .enumerate()
    {
        let log = select(&t, code, &format!("opt{i}"), args, false);
        assert!(log.contains(msg), "{log}");
    }
    let wrong = CODE.replace("commute cells", "commute bias");
    let log = select(&t, &wrong, "name", &["--commute-edits", "bias:1"], false);
    assert!(log.contains("one edit parameter"), "{log}");
    // With both declarations removed, exact ordering is required.
    let exact = exact.replace("iterate visit index", "iterate visit range 1 index");
    let log = select(&t, &exact, "order", &[], false);
    assert!(log.contains("range 1 at pc"), "{log}");
    let readonly = SRC
        .replace("edit cells", "cells")
        .replace("cells[i]=cell+%bias", "let shifted=cell+%bias");
    t.write("deposit.lsrk", &readonly);
    let log = select(&t, CODE, "reader", GRANT, false);
    assert!(log.contains("immutable parameter"), "{log}");
}

#[test]
fn store_requires_root_authority_in_every_frame() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-roots");
    t.write("deposit.lsrk", SRC);
    let nested = CODE
        .replace(
            "\tentry:",
            concat!(
                "\tinline fn emit(stores owner:x,base:x,vect:q):\n",
                "\t\tput(stores root: owner,addr: base,data: vect)\n\tentry:"
            ),
        )
        .replace(
            "put(stores root: x0,addr: x6,data: q1)",
            "emit(stores owner: x0,base: x6,vect: q1)",
        );
    select(&t, &nested, "nested", GRANT, true);
    for (i, code) in [
        nested.replace("stores owner", "owner"),
        nested.replace("stores root", "root"),
        CODE.replace("stores root", "root")
            .replace("addr:", "stores addr:"),
    ]
    .iter()
    .enumerate()
    {
        let log = select(&t, code, &format!("authority{i}"), GRANT, false);
        assert!(log.contains("undeclared store base"), "{log}");
    }
}

#[test]
fn a_vector_store_requires_a_live_address_and_all_lanes() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-lanes");
    t.write("deposit.lsrk", SRC);
    for (i, (from, to, msg)) in [
        ("keep v0=w2", "keep v0=w6", "carried word"),
        ("\t\tdup v0.4s,w2\n", "", "operand"),
        (
            "dup v0.4s,w2",
            "dup v0.4s,w2\n\t\tmov v0.s[3],w4",
            "range 1 at pc",
        ),
        (
            "add w4,w4,#4",
            "mov v0.s[2],w4\n\t\tadd w4,w4,#4",
            "range 1 at pc",
        ),
        ("data: q1", "data: q0", "range 1 at pc"),
        ("add x6,x0,w4,uxtw #2\n\t\tput", "mov w6,w4\n\t\tput", "operand"),
        (
            "add x6,x0,w4,uxtw #2\n\t\tput",
            "add x6,x3,w4,uxtw #2\n\t\tput",
            "operand",
        ),
        (
            "add x6,x0,w4,uxtw #2\n\t\tput",
            "add x6,x0,w1,uxtw #2\n\t\tput",
            "range 1 at pc",
        ),
        ("cmp w1,#4", "cmp w1,#3", "range 1 at pc"),
        (
            "ldr q1,[x6]",
            "ldr q1,[x6]\n\t\tb resume\n\tresume:",
            "range 1 at pc",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let code = CODE.replace(from, to);
        assert_ne!(code, CODE);
        let log = select(&t, &code, &format!("refuse{i}"), GRANT, false);
        assert!(log.contains(msg), "{log}");
    }
}

#[test]
fn paired_edits_stay_inside_one_range() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-pairs");
    t.write("deposit.lsrk", include_str!("calibrate.lsrk"));
    let packed = include_str!("packed.lsrm");
    let args = &["--commute-edits", "cells:2"];
    let log = select(&t, packed, "ok", args, true);
    assert!(log.contains("commuting-u32-trace"));
    let missing = packed.replace("cells range 2", "cells range 1");
    let log = select(&t, &missing, "reader", GRANT, false);
    assert!(log.contains("source write"), "{log}");
    for (i, (from, to, msg)) in [
        ("stp q1,q2", "stp q2,q1", "range 2 at pc"),
        ("stp q1,q2", "str q1", "range 2 at pc"),
        // A next-pass read of cell zero cannot enter the current
        // pass, even on its last scalar iteration.
        (
            "str w5,[x0,w1,uxtw #2]",
            "mov w8,#0\n\t\tldr w8,[x0,w8,uxtw #2]\n\t\tstr w5,[x0,w1,uxtw #2]",
            "range 2 at pc",
        ),
        (
            "ldp q4,q5,[x6]",
            "ldp q4,q5,[x6]\n\t\tadd x6,x0,w3,uxtw #2\n\t\tstp q4,q5,[x6]",
            "write permission",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let log = select(
            &t,
            &packed.replace(from, to),
            &format!("pair{i}"),
            args,
            false,
        );
        assert!(log.contains(msg), "{log}");
    }
    let mut proof = std::fs::read_to_string(t.0.join("ok/selection.lean")).unwrap();
    proof.push_str(
        r#"
namespace Laser.Entry
open Commute
example : ¬ SpanOK (2^32-8) 8 (2^32-1) ∧ ¬ SpanOK (2^32-4) 4 (2^32-1) := by decide +kernel
example : movable 1 (.lit 2) (.lit 1) (.sample 0) = true ∧
    movable 1 (.lit 2) (.lit 1) (.sample 1) = false ∧
    movable 1 (.lit 2) (.sample 1) (.lit 6) = false ∧
    movable 1 (.lit 2) (.lit 2) (.lit 6) = false ∧
    movable 1 (.lit 2) (.lit (2^32+2)) (.lit 6) = false := by decide +kernel
end Laser.Entry
"#,
    );
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Edits.lean", &proof);
    t.run("lean", &["-DwarningAsError=true", "Edits.lean"], true);
}

#[test]
fn checked_helper_matches_pilot_and_a_linked_consumer() {
    if !ready() {
        return;
    }
    use laser_pilot::{ExecOutcome, PilotState, Val};
    let t = Trial::new("edit-linked");
    t.write("deposit.lsrk", SRC);
    let (g, _) = laser_ir::load_k_selection(&t.0.join("deposit.lsrk")).unwrap();
    assert!(g.diagnostics.is_empty());
    let module = g.modules.iter().find(|m| m.name == "deposit").unwrap();
    let mut cases = String::new();
    for n in (0..=35).chain([63, 64, 65, 257, 4096]) {
        for bias in [0u32, 1, 0x80000002, u32::MAX] {
            let cells = |plus: u32| {
                Val::Slice(
                    (0..n)
                        .map(|i| {
                            Val::Int(
                                (i as u32)
                                    .wrapping_mul(0x9e3779b9)
                                    .wrapping_add(plus)
                                    .into(),
                            )
                        })
                        .collect(),
                )
            };
            let mut args = [cells(0), Val::Int(bias.into())];
            let result =
                PilotState::new_program(module, &g.modules, 1000000).eval_fn("brighten", &mut args);
            assert_eq!(result, ExecOutcome::Return(Val::Int(bias.into())));
            assert_eq!(args[0], cells(bias));
            cases.push_str(&format!("{n} {bias}\n"));
        }
    }
    select(&t, CODE, "ok", GRANT, true);
    for name in ["deposit.h", "deposit.rs"] {
        let text = std::fs::read_to_string(t.0.join("ok").join(name)).unwrap();
        assert!(text.contains("Range 1 of cells may read ahead"));
        assert!(text.contains("laser_commute1_cells_brighten"));
    }
    t.write("cases.txt", &cases);
    t.write(
        "client.rs",
        r#"include!("ok/deposit.rs");
fn main(){
    for row in include_str!("cases.txt").lines() {
        let (n,bias)=row.split_once(' ').unwrap();
        let (n,bias)=(n.parse::<usize>().unwrap(),bias.parse::<u32>().unwrap());
        let mut a=vec![99;n+2];
        for i in 0..n { a[i+1]=(i as u32).wrapping_mul(0x9e3779b9); }
        let mut expected=a.clone();
        for v in &mut expected[1..1+n] { *v=v.wrapping_add(bias); }
        assert_eq!(brighten(&mut a[1..1+n],bias),Ok(bias));
        assert_eq!(a,expected);
    }
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "-O",
            "client.rs",
            "-Clink-arg=ok/lib.a",
            "-o",
            "client",
        ],
        true,
    );
    // A caller built against an exact declaration must fail to
    // resolve this changed contract, even without a linked demand.
    t.write(
        "old.rs",
        &std::fs::read_to_string(t.0.join("ok/deposit.rs"))
            .unwrap()
            .replace("laser_commute1_cells_brighten", "laser_brighten"),
    );
    t.write(
        "old_client.rs",
        &std::fs::read_to_string(t.0.join("client.rs"))
            .unwrap()
            .replace("ok/deposit.rs", "old.rs"),
    );
    let err = t.run(
        "rustc",
        &[
            "--edition=2024",
            "-O",
            "old_client.rs",
            "-Clink-arg=ok/lib.a",
            "-o",
            "old_client",
        ],
        false,
    );
    assert!(err.contains("laser_brighten"), "{err}");
    let link = ["--require-linked-entries", "client"];
    for (i, scope) in [&[][..], &["--commute-edits", "cells:2"], GRANT]
        .into_iter()
        .enumerate()
    {
        let log = select(
            &t,
            CODE,
            &format!("linked{i}"),
            &[&link[..], scope].concat(),
            i == 2,
        );
        if i != 2 {
            assert!(log.contains("must agree"), "{log}");
        }
    }
    t.run("./client", &[], true);
}

#[test]
fn store_only_keeps_the_ordered_contract_with_a_nonzero_root() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-store-only");
    let k = SRC
        .replace(
            "edit cells:Slice[u32],bias:u32",
            "bias:u32,edit cells:Slice[u32]",
        )
        .replace("\t\tlet cell=cells[i]\n", "")
        .replace("cell+%bias", "bias");
    let code = CODE
        .replace("\tcommute cells range 1\n", "")
        .replace("iterate visit index", "iterate visit range 1 index")
        .replace(
            "\t\tadd x6,x0,w4,uxtw #2\n\t\tldr q1,[x6]\n\t\tadd v1.4s,v1.4s,v0.4s\n",
            "",
        )
        .replace("data: q1", "data: q0")
        .replace("v0,v1", "v0")
        .replace(
            "\t\tldr w5,[x0,w4,uxtw #2]\n\t\tadd w5,w5,w2\n\t\tstr w5,",
            "\t\tstr w2,",
        )
        .replace("x0,x1,x4,x5", "x0,x2,x4")
        .replace("x0,", "x1,")
        .replace("clobber x1", "clobber x0")
        .replace("w2", "w0")
        .replace("w1", "w2");
    t.write("deposit.lsrk", &k);
    let log = select(&t, &code, "ordered", &[], true);
    assert!(log.contains("ranges-u32-trace") && !log.contains("commute"));
    let wrong = code.replace("root: x1", "root: x0");
    let log = select(&t, &wrong, "wrong", &[], false);
    assert!(log.contains("undeclared store base"), "{log}");
}

#[test]
fn register_facts_follow_carries_after_a_jump_and_reordering() {
    if !ready() {
        return;
    }
    let t = Trial::new("edit-slots");
    let k = SRC
        .replace("\tfor i", "\tvar sum:u32=0\n\tfor i")
        .replace("return bias", "return sum+%bias");
    let code = CODE
        .replace("x6,v0", "x6,x7,x8,v0")
        .replace("carry bias=w2", "carry bias=w2,sum=w7+%w8")
        .replacen("carry bias=w2,sum=w7+%w8", "carry sum=w7+%w8,bias=w2", 1)
        .replace("mov w4,#0", "mov w4,#0\n\t\tmov w7,#0\n\t\tmov w8,#0")
        .replace("\twide:", "\twide:\n\t\tb ahead\n\tahead:")
        .replace(
            "str w2,[x3]",
            "add w7,w7,w8\n\t\tadd w7,w7,w2\n\t\tstr w7,[x3]",
        );
    t.write("deposit.lsrk", &k);
    select(&t, &code, "moved", GRANT, true);
    let bad = code.replace("keep v0=w2", "keep v0=w7");
    assert!(select(&t, &bad, "stale", GRANT, false).contains("range 1 at pc"));
    t.write("deposit.lsrk", SRC);
    let shadow = CODE
        .replacen("add x6,x0,w4", "mov w6,w4\n\t\tadd x6,x0,w4", 1)
        .replace(
            "add x6,x0,w4,uxtw #2\n\t\tput",
            "add x6,x0,w6,uxtw #2\n\t\tput",
        );
    assert!(select(&t, &shadow, "shadow", GRANT, false).contains("operand"));
}
