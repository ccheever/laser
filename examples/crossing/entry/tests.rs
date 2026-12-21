//! @ref LLP 0049.019.001#revision — a refusal must not leave a library.
use super::{LASER, Trial};
use std::{fs, process::Command};

const K: &str = include_str!("deposit.lsrk");
const CODE: &str = include_str!("deposit.lsrm");

fn ready() -> bool {
    let available = laser_verify::find_lean_check_bin().is_some()
        && ["llvm-ar", "llvm-objdump", "lean", "clang"]
            .iter()
            .all(|tool| {
                Command::new(tool)
                    .arg("--version")
                    .env(
                        "ELAN_TOOLCHAIN",
                        include_str!("../../../lean/LaserCheck/lean-toolchain").trim(),
                    )
                    .output()
                    .is_ok_and(|o| o.status.success())
            });
    if !available {
        eprintln!(
            "SKIPPED public entry test: need laser-lean-check, Lean, llvm-ar, llvm-objdump and Clang"
        );
    }
    available
}

fn select(t: &Trial, code: &str, dest: &str, flags: &[&str], ok: bool) -> String {
    t.write("entry.lsrm", code);
    let lib = format!("{dest}/lib.a");
    let mut args = vec![
        "build",
        "deposit.lsrk",
        "--release",
        "--prove-asm",
        "--machine-entry",
        "entry.lsrm",
        "--emit-abi",
        dest,
        "--static-lib",
        &lib,
        "--json",
    ];
    args.extend_from_slice(flags);
    let log = t.run(LASER, &args, ok);
    assert_eq!(t.0.join(dest).exists(), ok, "{log}");
    log
}

#[test]
fn explicit_entry_cannot_fall_back() {
    if !ready() {
        return;
    }
    let t = Trial::new("demand-entry");
    t.write("deposit.lsrk", K);
    for flags in [
        &["--force-all-checks"][..],
        &["--asm-only", "deposit"],
        &["--portable-blocks"],
        &["--machine-entry", "entry.lsrm"],
        &["--require-linked-entries", "missing"],
    ] {
        select(&t, CODE, "bad", flags, false);
    }
    for (from, to) in [
        ("deposit", "other"),
        ("align 32", "align 9"),
        ("x0, x4", "x0, x0"),
        ("cbz w1", "cbz x1"),
        ("eor x4, x4, x2", "subs x4, x4, #0"),
        ("cbz w1, empty", "b entry"),
        ("str w4, [x0]", "str x4, [x0]"),
        ("ldr w4", "ldr w31"),
        ("empty:", "empty:\n\t\tret"),
        ("eor x4, x4, x2", ".long 0"),
    ] {
        select(&t, &CODE.replace(from, to), "bad", &[], false);
    }
    select(
        &t,
        CODE.trim_end().strip_suffix("ret").unwrap(),
        "bad",
        &[],
        false,
    );
    t.write(
        "deposit.lsrk",
        &K.replace("if cells.len==0: return value", ""),
    );
    select(&t, CODE, "bad", &[], false);
}

#[test]
fn equal_return_does_not_authorize_a_different_effect() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-trace");
    t.write("deposit.lsrk", K);
    for (from, to) in [
        ("x0, x4", "x0"),
        ("mov x0, #0", "mov x0, #1"),
        ("cbz w1", "cbnz w1"),
        ("eor x4, x4, x2", "eor x4, x4, x1"),
        ("ldr w4, [x0]", "ldr w4, [x0,#4]"),
        ("str w4, [x0]", "str w2, [x0]\n\t\tstr w4, [x0]"),
        ("str w2, [x3]", "str w2, [x3]\n\t\tstr w2, [x3]"),
        ("str w2, [x3]", "str w4, [x3]"),
        ("str w2, [x3]", "str w1, [x3]"),
        ("str w4, [x0]", "str w4, [x2]"),
    ] {
        let log = select(&t, &CODE.replace(from, to), "bad", &[], false);
        assert!(
            log.contains("machine entry rejected"),
            "{from} -> {to}: {log}"
        );
    }
}

fn link_deposit(t: &Trial) {
    t.write(
        "client.c",
        r#"#include "ok/deposit.h"
int main(void) {
    uint32_t a[]={3,17}, out=0;
    if(laser_deposit((LaserMutSliceU32){a,2},9,&out)||a[0]!=10||a[1]!=17||out!=10) return 1;
    return laser_deposit((LaserMutSliceU32){0,0},23,&out)||out!=23;
}"#,
    );
    t.run("clang", &["client.c", "ok/lib.a", "-o", "client"], true);
}

#[test]
fn compare_aligned_link_and_last_word() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-link");
    t.write("deposit.lsrk", K);
    let report = select(&t, CODE, "ok", &[], true);
    assert!(report.contains(r#""linked":null"#));
    assert_eq!(
        report.trim(),
        fs::read_to_string(t.0.join("ok/selection.json")).unwrap()
    );
    link_deposit(&t);
    t.run("./client", &[], true);
    let flags = ["--require-linked-entries", "client"];
    let log = select(&t, CODE, "check", &flags, true);
    assert!(log.contains(r#""linked":{"image_blake3""#));
    // @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
    // A checked public branch can live with the guarded load. Reuse
    // the independently linked flat client and its empty-input case.
    let extracted = include_str!("deposit-inline.lsrm");
    let matched = select(&t, extracted, "extracted", &flags, true);
    assert!(matched.contains(r#""linked":{"image_blake3""#));
    let reversed = extracted.replace("cbz len", "cbnz len");
    let refusal = select(&t, &reversed, "bad", &[], false);
    assert!(refusal.contains("machine entry rejected"), "{refusal}");
    let mismatch = select(&t, &reversed, "bad", &flags, false);
    assert!(mismatch.contains("word 0"), "{mismatch}");
    let skipped = CODE.replace("cbz w1, empty", "b empty");
    assert!(select(&t, &skipped, "bad", &[], false).contains("unreachable instruction"));
    let different = include_str!("different.lsrm");
    select(&t, different, "rescheduled", &[], true);
    select(&t, different, "bad", &flags, false);
    // Link independent fixtures, never execute them. Only the final
    // instruction differs in the first one. Alignment fails in the second.
    for (skip, last, why) in [(0, "nop", "word 9"), (4, "ret", "alignment")] {
        t.write(
            "fixture.s",
            &format!(
                ".text\n.p2align 5\n.space {skip}\n.globl _laser_deposit\n_laser_deposit:\n\
            cbz w1, Lempty\nldr w4,[x0]\neor x4,x4,x2\nstr w4,[x0]\nstr w4,[x3]\nmov x0,#0\nret\n\
            Lempty:\nstr w2,[x3]\nmov x0,#0\n{last}\n"
            ),
        );
        t.run("clang", &["client.c", "fixture.s", "-o", "fixture"], true);
        let log = select(
            &t,
            CODE,
            "bad",
            &["--require-linked-entries", "fixture"],
            false,
        );
        assert!(log.contains(why), "{log}");
    }
}

#[test]
fn word_width_does_not_change_storage_authority() {
    if !ready() {
        return;
    }
    let t = Trial::new("width-entry");
    t.write("deposit.lsrk", K);
    let w = include_str!("direct.lsrm");
    let log = select(&t, &w.replace("eor w2", "eor\tw2"), "direct", &[], true);
    let expected = [
        0x34000081u32,
        0xb9400008,
        0x4a020102,
        0xb9000002,
        0xb9000062,
        0x52800000,
        0xd65f03c0,
    ];
    assert!(log.contains(&format!(r#""words":{expected:?}"#)));
    for (from, to) in [
        ("w2, w8, w2", "w2, x8, w2"),
        ("w2, w8, w2", "x2, w8, x2"),
        ("mov w0, #0", "mov w0, x2"),
        ("mov w0, #0", "mov w0, w31"),
        ("mov w0, #0", "add w0, w31, #0"),
        ("mov w0, #0", "sub x0, x31, #0"),
        ("mov w0, #0", "mov w0, #65536"),
        ("ldr w8, [x0]", "mov w8, w0\n\t\tldr w8, [x0]"),
        ("ldr w8, [x0]", "mov x8, x0\n\t\tldr w8, [x0]"),
        ("ldr w8, [x0]", "mov w0, w2\n\t\tldr w8, [x0]"),
        ("clobber x0, x2, x8", "clobber x0, x8"),
    ] {
        select(&t, &w.replace(from, to), "bad", &[], false);
    }
    select(
        &t,
        &w.replace("mov w0, #0", "mov x0, #0\n\t\tmov w0, w0"),
        "copied_status",
        &[],
        true,
    );
    t.write("deposit.lsrk", include_str!("hoist.lsrk"));
    let hoist = include_str!("hoist.lsrm");
    select(&t, hoist, "moved", &[], true);
    let log = select(
        &t,
        &hoist.replace("str w0, [x3]", "str w0, [x1]"),
        "bad",
        &[],
        false,
    );
    assert!(
        log.contains("machine line 10: store through x1 cannot write immutable parameter src"),
        "{log}"
    );
    select(
        &t,
        &hoist.replace("mov x0, x8", "mov x0, x1"),
        "bad",
        &[],
        false,
    );
    // A width-only replacement is observationally equivalent here.
    // It must still disagree with the unchanged operand declaration.
    let proof = fs::read_to_string(t.0.join("direct/selection.lean")).unwrap();
    let other = proof.replace(".binary true .bxor 2 8 2", ".binary false .bxor 2 8 2");
    assert_ne!(proof, other);
    t.write("changed.lean", &other);
    let out = Command::new("lean")
        .env(
            "ELAN_TOOLCHAIN",
            include_str!("../../../lean/LaserCheck/lean-toolchain").trim(),
        )
        .args(["-j2", "-M", "2048", "-DwarningAsError=true", "changed.lean"])
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("is false"),
        "{out:?}"
    );
}

// @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
// @ref LLP 0050.001.008#checking-both-choices
#[test]
fn layout_choices_check_even_unselected_combinations() {
    if !ready() {
        return;
    }
    let t = Trial::new("layout-choices");
    let dense = include_str!("../resume/modules/cursor/walk.lsrk");
    let middle = include_str!("../resume/modules/cursor/middle.lsrk");
    let machine = include_str!("../resume/modules/cursor/walk.lsrm");
    let ask = |body: &str, ok| {
        t.write("entry.lsrm", body);
        t.run(
            LASER,
            &["query", "entry", "walk.lsrk", "entry.lsrm", "--json"],
            ok,
        )
    };
    let guard = "comptime if offsetof(Slot.pc)!=0:\n\t\t\tadd pcs,pcs,#(offsetof(Slot.pc))";
    t.write("walk.lsrk", dense);
    let report = ask(machine, true);
    assert!(report.contains(r#""taken":false}],"layout_variants_checked":2"#));
    assert!(report.contains(r#""layout_scalar_crosschecks":[false, false]"#));
    t.write(
        "walk.lsrk",
        "@export_abi\npub fn walk(edit pcs: Slice[u32]) -> u32:\n\tfacets no_gc, fuel\n\tcertify no_alloc\n\treturn 0\nrecord Slot size 4 align 4:\n\tpc: u32 at 0\n",
    );
    let scalar = format!(
        "machine arm64 walk abi align 32:\n\tclobber x0\n\tplace pcs=Slot.pc\n\tentry:\n\t\t{}\n\t\tmov w0,#0\n\t\tstr w0,[x2]\n\t\tret",
        guard.replace("add pcs,pcs,#(offsetof(Slot.pc))", "mov w0,#0")
    );
    let simple = ask(&scalar, true);
    assert!(
        simple.contains(r#""layout_scalar_crosschecks":[true, true]"#),
        "{simple}"
    );
    // Re-exercise both physical choices with a shared earlier suffix.
    let (decl, tail) = scalar.split_once("entry:\n").unwrap();
    let (choice, finish) = tail.split_once("\n\t\tmov w0,#0\n").unwrap();
    let reordered = format!(
        "{decl}entry:\n\t\tb visit\n\tdone:\n\t\tmov w0,#0\n{finish}\n\tvisit:\n{choice}\n\t\tb done"
    );
    let report = ask(&reordered, true);
    assert!(
        report.contains(r#""layout_scalar_crosschecks":[true, true]"#),
        "{report}"
    );
    t.write("walk.lsrk", dense);
    let fallthrough = machine.replace(
        "add pcs,pcs,#(offsetof(Slot.pc))",
        "b resume_here\n\tresume_here:",
    );
    let err = ask(&fallthrough, false);
    assert!(err.contains("ordinary instruction"), "{err}");
    for op in ["tbz w1,#0,bad", "blr x0", "ret"] {
        let err = ask(
            &machine.replace("add pcs,pcs,#(offsetof(Slot.pc))", op),
            false,
        );
        assert!(err.contains("flipping lines 7:"), "{err}");
    }
    // The dense layout never emits this row. It must still assemble,
    // decode, and obey the declared register frame.
    for bad in [
        "mov w9,w16",
        "add w9,w9,x2",
        "mov w12,#0",
        "add pcs,pcs,#4097",
    ] {
        let err = ask(
            &machine.replace("add pcs,pcs,#(offsetof(Slot.pc))", bad),
            false,
        );
        assert!(err.contains("layout alternative flipping lines"), "{err}");
    }
    let oversized = format!("nop{}", "\n\t\t\tnop".repeat(4078));
    let err = ask(
        &machine.replace("add pcs,pcs,#(offsetof(Slot.pc))", &oversized),
        false,
    );
    assert!(
        err.contains("layout alternative flipping lines 7:"),
        "{err}"
    );
    assert!(err.contains("expanded instruction limit"), "{err}");
    let first = "comptime if (sizeof(Slot)<<1)==8:\n\t\t\tmov w9,#0";
    let second = "comptime if alignof(Slot)>4:\n\t\t\tmov w10,w9";
    let pair = machine.replace(guard, &format!("{first}\n\t\t{second}"));
    // Either flip alone is valid. The joint flip reads undefined w9.
    let err = ask(&pair, false);
    assert!(err.contains("flipping lines 7,9:"), "{err}");
    let all = machine.replace(guard, &format!("{first}\n\t\t{first}\n\t\t{second}"));
    let err = ask(&all, false);
    assert!(err.contains("flipping lines 7,9,11:"), "{err}");
    let triple = format!("{first}\n\t\t{first}\n\t\t{guard}\n\t\telse:\n\t\t\tmov w10,#0");
    let report = ask(&machine.replace(guard, &triple), true);
    assert!(report.contains(r#""layout_variants_checked":8"#));
    for (body, why) in [
        (format!("{triple}\n\t\t{first}"), "at most three"),
        (
            format!("{first}\n\t\tesle:\n\t\t\tmov w10,#0"),
            "dedented label",
        ),
        (
            format!("{first}\n\telse:\n\t\tmov w10,#0"),
            "unexpected else",
        ),
        (format!("{first}\n\t\telse:"), "empty comptime arm"),
        (guard.replace("!=0", "!=loop-entry"), "local label"),
        (guard.replace("!=0", "!=0 extra"), "unexpected text"),
        (guard.replace("!=0", "!=1<<63"), "overflow"),
        (
            guard.replace("add pcs,pcs,#(offsetof(Slot.pc))", "adr pcs,entry"),
            "ordinary instruction",
        ),
        (
            guard.replace("add pcs,pcs,#(offsetof(Slot.pc))", "b bad"),
            "ordinary instruction",
        ),
    ] {
        let err = ask(&machine.replace(guard, &body), false);
        assert!(err.contains(why), "{err}");
    }
    t.write(
        "walk.lsrk",
        &format!("{}{}", dense.split_once("record Slot").unwrap().0, middle),
    );
    let err = ask(
        &machine.replace(
            guard,
            &format!("{guard}\n\t\telse:\n\t\t\tadd pcs,pcs,#(offsetof(Slot.pc)+4093)"),
        ),
        false,
    );
    assert!(
        err.contains("layout alternative flipping lines 7:"),
        "{err}"
    );
    let report = ask(machine, true);
    assert!(report.contains(r#""taken":true}],"layout_variants_checked":2"#));
    assert!(
        report.contains(r#""instruction":"add x2,x2,#4""#),
        "{report}"
    );
}

#[test]
fn indexed_byte_inputs_keep_their_width_and_root() {
    if !ready() {
        return;
    }
    let t = Trial::new("byte-inputs");
    let spec = include_str!("../resume/modules/cursor/walk.lsrk");
    let code = include_str!("../resume/modules/cursor/walk.lsrm");
    t.write("walk.lsrk", spec);
    let ask = |body: &str, ok| {
        t.write("entry.lsrm", body);
        t.run(
            LASER,
            &["query", "entry", "walk.lsrk", "entry.lsrm", "--json"],
            ok,
        )
    };
    let report = ask(code, true);
    for expected in [
        r#""selectable":false"#,
        r#""proved":false"#,
        r#""parameter":"pcs","index":1,"root":2,"count":3,"edit":true,"record":"Slot","field":"pc""#,
        r#""physical_placement""#,
        r#""root":0,"store":false,"bytes":1,"base":0,"index":9,"scale":1"#,
        r#""root":4,"store":false,"bytes":1,"base":4,"index":13,"scale":1"#,
    ] {
        assert!(report.contains(expected), "{report}");
    }
    let load = "ldrb w13,[code,x9]";
    for (from, to, reason) in [
        (
            "str x10,[out]",
            "str x10,[out]\n\t\tmov w9,#0\n\t\tldrb w13,[code,x9]",
            "byte read after result publication",
        ),
        (load, "ldr w13,[code,x9,lsl #2]", "width disagrees"),
        (load, "ldrb w13,[pcs,x9]", "width disagrees"),
        (load, "ldrb w13,[code,w9,uxtw]", "unsupported entry word"),
        ("mov w9,#0", "mov x9,x1", "unspecified upper bits"),
    ] {
        let err = ask(&code.replace(from, to), false);
        assert!(err.contains(reason), "{err}");
    }
    let copied = code.replace(load, &format!("mov x14,code\n\t\t{load}"));
    let report = ask(&copied.replace(load, "ldrb w13,[x14,x9]"), true);
    assert!(report.contains(r#""root":0,"store":false,"bytes":1,"base":14"#));
    ask(&copied.replace(load, "ldr w13,[x14]"), false);
    // @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
    // Keep the original byte-view refusal independent of the earlier
    // refusal for storage that requires a physical proof.
    let literal = code
        .replace("\tplace pcs=Slot.pc\n", "")
        .replace(
            "\t\tcomptime if offsetof(Slot.pc)!=0:\n\t\t\tadd pcs,pcs,#(offsetof(Slot.pc))\n",
            "",
        )
        .replace("#(sizeof(Slot))", "#4");
    for (body, why) in [
        (code, "separate physical proof"),
        (literal.as_str(), "unsupported portable parameter"),
    ] {
        t.write("entry.lsrm", body);
        let err = t.run(
            LASER,
            &[
                "query",
                "entry",
                "walk.lsrk",
                "entry.lsrm",
                "--proof-input",
                "--with-source",
            ],
            false,
        );
        assert!(err.contains(why), "{err}");
    }
    t.write("deposit.lsrk", spec);
    select(&t, code, "offline", &[], false);
    select(&t, &literal, "literal", &[], false);
}

// @ref LLP 0049.017.011#checking-the-k-caller
#[test]
fn compose_checks_words_across_a_record_result() {
    if !ready() {
        return;
    }
    let t = Trial::new("compose-record");
    let args = [
        "query",
        "entry",
        "pair.lsrk",
        "--compose",
        "client",
        "--providers",
        "choose",
        "--proof-input",
    ];
    let source = include_str!("pair.lsrk");
    let swapped = source.replace("back:a,front:diff", "back:diff,front:a");
    let library = concat!(
        include_str!("../../../crates/laser-cli/src/prove_asm/entry/portable.lean"),
        "\n",
        include_str!("../../../crates/laser-cli/src/prove_asm/entry/compose.lean")
    );
    for (program, fields) in [(source, "7,3"), (swapped.as_str(), "3,7")] {
        t.write("pair.lsrk", program);
        let data = t.run(LASER, &args, true);
        let proof = format!(
            r#"{library}
{data}
open Laser.Portable Laser.Portable.Compose Laser.Portable.Composed
def observed := do
  let (w,ys) ← root.invoke ⟨fun _ => none,[10],[]⟩ [3,10]
  return (ys,w.events,w.budgets)
example : observed = some ([{fields}],[⟨[99,104,111,111,115,101],[10,3],[],7⟩],[]) :=
  by decide +kernel
"#
        );
        t.write("Check.lean", &proof);
        let version = include_str!("../../../lean/LaserCheck/lean-toolchain").trim();
        let result = Command::new("lean")
            .current_dir(&t.0)
            .env("ELAN_TOOLCHAIN", version)
            .args(["-j2", "-M2048", "-DwarningAsError=true", "Check.lean"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    }
    let mut bad = args;
    bad[6] = "choose,missing";
    let error = t.run(LASER, &bad, false);
    assert!(error.contains("missing or unreachable"), "{error}");
    assert!(!error.contains("namespace Laser.Portable.Composed"));
}

// @ref LLP 0049.017.011#following-the-outer-call
#[test]
fn nested_graph_binds_all_exports_and_carries_scratch() {
    if !ready() {
        return;
    }
    let t = Trial::new("nested-graph");
    let args = [
        "query",
        "entry",
        "pair.lsrk",
        "--compose",
        "client",
        "--providers",
        "choose",
        "--body",
        "client.lsrm",
        "--body",
        "choose.lsrm",
        "--json",
    ];
    let client = include_str!("client.lsrm");
    t.write("pair.lsrk", include_str!("pair.lsrk"));
    t.write("choose.lsrm", include_str!("choose.lsrm"));
    t.write("client.lsrm", client);
    let plan = t.run(LASER, &args, true);
    for part in [
        r#""proved":false,"selectable":false"#,
        r#""image_blake3":null,"root":"_laser_client""#,
        r#""calls":[{"index":4,"link":false,"target":"_laser_choose"}]"#,
    ] {
        assert!(plan.contains(part), "{plan}");
    }
    let mut dup = args;
    dup[10] = "client.lsrm";
    assert!(
        t.run(LASER, &dup, false)
            .contains("duplicate machine procedure")
    );
    let mut missing = args[..9].to_vec();
    missing.push("--json");
    assert!(
        t.run(LASER, &missing, false)
            .contains("missing machine procedure choose")
    );
    for (old, new, error) in [
        (",x3,", ",", "expected caller clobbers"),
        ("b choose", "b client", "recursive call"),
        ("b choose", "bl choose", "caller falls outside its body"),
        ("b choose", "b choose\n\t\tret", "unreachable caller word"),
    ] {
        t.write("client.lsrm", &client.replace(old, new));
        let err = t.run(LASER, &args, false);
        assert!(err.contains(error), "{err}");
        assert!(!err.contains("graph_blake3"));
    }
}

// @ref LLP 0049.017.010.002#physical-order-of-continuations
#[test]
fn signed_exits_replay_the_whole_edit() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-order");
    t.write("deposit.lsrk", K);
    let code = "machine arm64 deposit abi align 32:
    clobber x0,x2,x8
    inline fn choose(len:w,full:label,absent:label):
        cbnz len,full
        b absent
    entry:
        b test
    touch:
        ldr w8,[x0]
        eor w2,w8,w2
        str w2,[x0]
    finish:
        str w2,[x3]
        mov w0,#0
        ret
    test:
        choose(len: w1,full: touch,absent: finish)";
    select(&t, code, "ok", &[], true);
    link_deposit(&t);
    let flags = ["--require-linked-entries", "client"];
    select(&t, code, "check", &flags, true);
    let flat = "machine arm64 deposit abi align 32:
    clobber x0,x2,x8
    entry:
        b test
    touch:
        ldr w8,[x0]
        eor w2,w8,w2
        str w2,[x0]
    finish:
        str w2,[x3]
        mov w0,#0
        ret
    test:
        cbnz w1,touch
        b finish";
    select(&t, flat, "flat", &flags, true);
    t.run("./client", &[], true);
    for bad in [
        code.replace("str w2,[x0]", "str w8,[x0]"),
        code.replace("cbnz len", "cbz len"),
        code.replace("absent: finish", "absent: touch"),
    ] {
        let err = select(&t, &bad, "bad", &[], false);
        assert!(err.contains("machine entry rejected"), "{err}");
    }
    let err = select(
        &t,
        &code.replace("cbnz len", "cbz len"),
        "bad",
        &flags,
        false,
    );
    assert!(err.contains("word 7"), "{err}");
}

#[test]
fn signed_displacements_reject_underflow_and_wrong_width() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-displacements");
    t.write(
        "lean-toolchain",
        include_str!("../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Edges.lean",
        concat!(
            include_str!("../../../crates/laser-cli/src/prove_asm/entry/model.lean"),
            r#"
example :
    decode 1 0x17ffffff = some (.jump 0) ∧
    decode 1 0x34ffffe1 = some (.test 1 true 0) ∧
    decode 0 0x17ffffff = none ∧ decode 0 0x34ffffe1 = none ∧
    decode 8 0x14000000 = none ∧ decode 8 0x35000001 = none ∧
    decode 255 0x16000000 = none ∧ decode 255 0x35800001 = none ∧
    decode 0 0x15ffffff = some (.jump 33554431) ∧
    decode 0 0x357fffe1 = some (.test 1 false 262143) ∧
    decode 255 0xb5ffffe1 = none ∧ decode 255 0x97ffffff = none ∧
    machine [.jump 1,.ret] [] 2 0 [(0,.data (.lit 0))] 0 (some (.lit 7)) =
      some (.done (.lit 0) (.lit 7)) ∧
    machine [.jump 3,.ret] [] 2 0 [(0,.data (.lit 0))] 0 (some (.lit 7)) = none ∧
    machine [.jump 1,.jump 0] [] 2 0 [] 0 none = none := by decide +kernel
end Laser.Entry
"#,
        ),
    );
    t.run("lean", &["Edges.lean"], true);
}

// @ref LLP 0049.017.010.003#operand-order-in-public-entries
fn assert_disagreement(error: &str) {
    // A timeout, failed guard or elaboration error is not evidence that
    // the equality check distinguishes these two computations.
    assert!(
        error.contains("Tactic `decide` proved that the proposition")
            && error.contains("Option.map Trace.erase actual = spec ∨")
            && error.contains("= Option.map canonical spec\nis false"),
        "{error}"
    );
}

fn change_operands(body: &str, changes: &[(&str, &str)]) -> String {
    let mut result = body.to_owned();
    for &(old, new) in changes {
        assert_eq!(result.matches(old).count(), 1, "{old} in {result}");
        result = result.replace(old, new);
    }
    result
}

#[test]
fn operand_order_does_not_change_effect_order() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-swaps");
    let source = include_str!("combine.lsrk");
    t.write("deposit.lsrk", source);
    let swapped = change_operands(
        include_str!("earlier.lsrm"),
        &[
            ("add w11,w11,w2", "add w11,w2,w11"),
            ("eor x11,x11,x9", "eor x11,x9,x11"),
            ("and w11,w11,w10", "and w11,w10,w11"),
        ],
    );
    select(&t, &swapped, "ok", &[], true);
    let refuse = |code: &str| {
        let error = select(&t, code, "bad", &[], false);
        assert_disagreement(&error);
    };
    for wrong in [
        swapped.replace("and w11,w10,w11", "and w11,w9,w11"),
        swapped.replace(
            "ldr w8,[x0]\n\t\tldr w9,[x3]",
            "ldr w9,[x3]\n\t\tldr w8,[x0]",
        ),
        swapped.replace("str w11,[x5]", "str w8,[x5]"),
        swapped.replace("ldr w11,[x5]", ""),
    ] {
        assert_ne!(wrong, swapped);
        refuse(&wrong);
    }
    t.write(
        "deposit.lsrk",
        &source.replace("((a+%bias)^b)-%3", "3-%((a+%bias)^b)"),
    );
    refuse(&swapped);
    t.write("deposit.lsrk", include_str!("merge.lsrk"));
    let merge = change_operands(
        include_str!("merge.lsrm"),
        &[
            ("eor x8, x8, x6", "eor w8, w6, w8"),
            ("orr x8, x8, x9", "orr x8, x9, x8"),
            ("and x8, x8, x10", "and w8, w10, w8"),
        ],
    );
    select(&t, &merge, "merge", &[], true);
}

#[test]
fn operand_swaps_preserve_the_guard_and_exact_link_demand() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-guard-order");
    let source = "@export_abi
pub fn choose(a:u32,b:u32)->u32:
\tfacets no_gc, fuel
\tcertify no_alloc
\tif (a^b)==0: return 3+%a
\treturn (a+%b)+%a";
    let body = "machine arm64 choose abi align 32:
    clobber x0,x3
    entry:
        eor w3,w1,w0
        cbnz w3,different
        add w3,w0,#3
        b finish
    different:
        add x3,x1,x0
        add w3,w0,w3
    finish:
        str w3,[x2]
        mov w0,#0
        ret";
    t.write("deposit.lsrk", source);
    select(&t, body, "ok", &[], true);
    t.write(
        "client.c",
        r#"#include "ok/deposit.h"
int main(void) {
    uint32_t out=0;
    if(laser_choose(5,5,&out)||out!=8) return 1;
    return laser_choose(2,3,&out)||out!=7;
}"#,
    );
    t.run("clang", &["client.c", "ok/lib.a", "-o", "client"], true);
    let flags = ["--require-linked-entries", "client"];
    select(&t, body, "linked", &flags, true);
    t.run("./client", &[], true);
    let alternate = body.replace("eor w3,w1,w0", "eor w3,w0,w1");
    select(&t, &alternate, "alternate", &[], true);
    let err = select(&t, &alternate, "bad", &flags, false);
    assert!(err.contains("word 0"), "{err}");
    for wrong in [
        body.replace("cbnz", "cbz"),
        body.replace(
            "add x3,x1,x0\n        add w3,w0,w3",
            "add x3,x0,x0\n        add w3,w1,w3",
        ),
    ] {
        let err = select(&t, &wrong, "bad", &[], false);
        assert_disagreement(&err);
    }
}

#[test]
fn operand_order_at_the_path_limit() {
    if !ready() {
        return;
    }
    let t = Trial::new("entry-order-budget");
    // One prefix, 127 tests and 128 copies of the seven-word suffix.
    let k = format!(
        "@export_abi\npub fn chain(a:u32,b:u32)->u32:\n\tfacets no_gc, fuel\n\tcertify no_alloc\n\tvar x=a+%a\n{}\tx=x+%b\n\tx=x+%x\n\tx=x+%x\n\treturn x+%b",
        "\tif b==0: x=x\n".repeat(7)
    );
    let mut body =
        "machine arm64 chain abi align 32:\n\tclobber x0\n\tentry:\n\t\tadd w0,w0,w0\n".to_string();
    for i in 0..7 {
        body.push_str(&format!("\t\tcbz w1,L{i}\n\tL{i}:\n"));
    }
    body.push_str("\t\tadd w0,w1,w0\n\t\tadd w0,w0,w0\n\t\tadd w0,w0,w0\n\t\tadd w0,w1,w0\n\t\tstr w0,[x2]\n\t\tmov w0,#0\n\t\tret");
    t.write("deposit.lsrk", &k);
    assert_eq!(body.matches("add w0,w1,w0").count(), 2);
    let ordered = body.replace("add w0,w1,w0", "add w0,w0,w1");
    select(&t, &ordered, "exact", &[], true);
    select(&t, &body, "swapped", &[], true);
    let wrong = body.replace("add w0,w1,w0\n\t\tstr", "add w0,w0,w0\n\t\tstr");
    let err = select(&t, &wrong, "bad", &[], false);
    assert_disagreement(&err);
}

// @ref LLP 0049.017.012.000#trial — distinguish graph, frame and kernel
// refusals. A timeout must never count as evidence.
#[test]
fn counted_selection() {
    if !ready() {
        return;
    }
    let t = Trial::new("counted-entry");
    let direct = include_str!("loops/integrate.lsrm");
    let helper = include_str!("loops/rotated.lsrm");
    t.write("deposit.lsrk", include_str!("loops/integrate.lsrk"));
    for (variant, dest) in [(direct, "direct"), (helper, "helper")] {
        assert!(select(&t, variant, dest, &[], true).contains("counted-u32-trace"));
    }
    select(
        &t,
        include_str!("loops/extracted.lsrm"),
        "extracted",
        &[],
        true,
    );
    for file in ["selection.lean", "lib.a"] {
        assert_eq!(
            fs::read(t.0.join("direct").join(file)).unwrap(),
            fs::read(t.0.join("extracted").join(file)).unwrap()
        );
    }
    let wrong = |src: &str, a: &str, b: &str, expected: &str| {
        let changed = src.replacen(a, b, 1);
        assert_ne!(src, changed);
        let msg = select(&t, &changed, "refused", &[], false);
        assert!(msg.contains(expected), "{a} -> {b}: {msg}");
    };
    let refused = "counted comparison refused";
    for (a, b, why) in [
        ("index w3", "index w1", "overlap"),
        ("pos=w5", "speed=w5", "repeated"),
        ("speed=w4", "lost=w4", "visible"),
        ("uxtw #2", "uxtw #1", "uxtw #2"),
        ("[x0,w3", "[x0,x3", "W register"),
        ("speed=w4", "speed=w2", "overlaps"),
        ("sub w1,w1,#1", "sub w1,w1,#0", refused),
        ("add w3,w3,#1", "add w3,w3,#2", refused),
        ("cbz w1", "cbnz w1", refused),
        ("b visit", "mov w0,#0\n\t\tb visit", refused),
        ("ldr w6,[x0,w3", "ldr w6,[x0,w1", refused),
        ("str w5,[x0,w3,uxtw #2]", "mov w6,w5", refused),
        ("mov w3,#0", "mov w3,#1", refused),
    ] {
        wrong(direct, a, b, why)
    }
    wrong(
        direct,
        "ldr w6",
        "again:\n\t\tcbz w5,visit2\n\t\tb again\n\tvisit2:\n\t\tldr w6",
        "cycle",
    );
    wrong(helper, "at: w7", "at: w1", refused);
    wrong(helper, "out dst: w10", "out dst: w8", refused);
    wrong(helper, "out dst: w10", "out dst: w0", "overlapping");
    wrong(helper, "add w8,w10,w8", "add w8,w10,w6", refused);
    wrong(helper, "ldr dst", "sub at,at,#1\n\t\tldr dst", "undeclared");
    wrong(direct, "iterate visit", "iterate absent", "label");
    wrong(
        direct,
        "remaining w1",
        "remaining w16",
        "unsupported register",
    );
    wrong(direct, "ret", "ret\n\ttrailing:", "trailing");
    let score = include_str!("loops/score.lsrm");
    let large = include_str!("loops/score.lsrk").replace(
        "\t\tif item!=0: total=total+%(item^i)",
        &"\t\tif item!=0: total=total+%(item^i)\n".repeat(10),
    );
    t.write("deposit.lsrk", &large);
    assert!(select(&t, score, "refused", &[], false).contains("1024 expanded K steps"));
    t.write("deposit.lsrk", include_str!("loops/score.lsrk"));
    select(&t, score, "score", &[], true);
    wrong(
        score,
        "cbz w6",
        "str w6,[x0,w4,uxtw #2]\n\t\tcbz w6",
        "immutable",
    );
    wrong(score, "cbz w6", "cbnz w6", refused);
    let reload = include_str!("loops/reload.lsrm");
    t.write("deposit.lsrk", include_str!("loops/reload.lsrk"));
    select(&t, reload, "reload", &[], true);
    let store = "str w3,[x0,w3,uxtw #2]";
    let read = "ldr w6,[x0,w3,uxtw #2]";
    wrong(
        reload,
        &format!("{store}\n\t\t{read}"),
        &format!("{read}\n\t\t{store}"),
        refused,
    );
    // Same final cells and result on every input, even though the first
    // store disappeared. The replacement uses i rather than the reload.
    wrong(
        &reload.replace("add w4,w4,w6", "add w4,w4,w3"),
        store,
        "",
        refused,
    );
}

// @ref LLP 0049.017.012.000#selecting-values-across-decisions
#[test]
fn selected_values_use_low_words_and_exact_decodings() {
    if !ready() {
        return;
    }
    let t = Trial::new("selected-values");
    t.write(
        "lean-toolchain",
        include_str!("../../../lean/LaserCheck/lean-toolchain"),
    );
    // Independently assembled via llvm-mc -triple=arm64-apple-darwin.
    // Include CMN, shifted CMP, X forms, CSINC, CSINV, LO, SP and
    // unsupported registers. Changing EQ to NE must change the operand.
    t.write(
        "Select.lean",
        concat!(
            include_str!("../../../crates/laser-cli/src/prove_asm/entry/model.lean"),
            r#"
example :
    decode 0 0x710000df = some (.decision (.compare 6 true 0)) ∧
    decode 0 0x713ffc9f = some (.decision (.compare 4 true 4095)) ∧
    decode 0 0x6b0500ff = some (.decision (.compare 7 false 5)) ∧
    decode 0 0x1a8603e6 = some (.decision (.select 6 31 6 true)) ∧
    decode 0 0x1a8613e6 = some (.decision (.select 6 31 6 false)) ∧
    ([0x310000df,0x714004df,0xf10000df,0x6b0508df,0x6b1f00df,0x710003ff,
      0x1a8607e6,0x5a8603e6,0x1a8633e6,0x9a8603e6,0x1a8603ff,0x1a9003e6].all
      fun w => (decode 0 w).isNone) = true := by decide +kernel
end Laser.Entry
"#
        ),
    );
    t.run("lean", &["Select.lean"], true);

    let choose = include_str!("loops/choose.lsrm");
    t.write("deposit.lsrk", include_str!("loops/score.lsrk"));
    select(&t, choose, "contribution", &[], true);
    select(
        &t,
        include_str!("loops/total.lsrm"),
        "accumulator",
        &[],
        true,
    );
    select(&t, include_str!("loops/weight.lsrm"), "overlap", &[], true);
    for (old, new, why) in [
        (",nzcv", "", "explicit nzcv"),
        ("sets nzcv", "clobber nzcv", "live nzcv"),
        ("wzr,w6,eq", "wzr,w6,lo", "expected cmp"),
        ("wzr,w6,eq", "wzr,w6,ne", "counted comparison refused"),
        ("wzr,w6,eq", "w7,w6,eq", "counted comparison refused"),
        ("wzr,w6,eq", "w0,w6,eq", "counted comparison refused"),
        (
            "csel w6",
            "cmp w4,#0\n\t\tcsel w6",
            "counted comparison refused",
        ),
        (
            // Same output for every input, one extra read.
            "test(item: w6)",
            "fetch(src: x0,at: w4,out dst: w6)\n\t\ttest(item: w6)",
            "counted comparison refused",
        ),
    ] {
        let changed = choose.replacen(old, new, 1);
        assert_ne!(changed, choose);
        let err = select(&t, &changed, "bad", &[], false);
        assert!(err.contains(why), "{old} => {new}: {err}");
    }

    let pair = include_str!("loops/match_key.lsrm");
    let src = include_str!("loops/match_key.lsrk");
    t.write("deposit.lsrk", src);
    select(&t, pair, "pair", &[], true);
    assert_disagreement(&select(
        &t,
        &pair.replace("w2,eq", "w2,ne"),
        "bad",
        &[],
        false,
    ));
    t.write("deposit.lsrk", &src.replace("key-%expected", "key-%4095"));
    select(
        &t,
        &pair.replace("cmp w0,w1", "cmp w0,#4095"),
        "immediate",
        &[],
        true,
    );
    t.write("deposit.lsrk", include_str!("loops/hold.lsrk"));
    let hold = include_str!("loops/hold.lsrm");
    select(&t, hold, "hold", &[], true);
    let bad = hold.replace("w2,w6,eq", "w2,w6,ne");
    assert!(select(&t, &bad, "bad", &[], false).contains("counted comparison refused"));
}

#[path = "loops/group_tests.rs"]
mod group_tests;

#[path = "loops/block_tests.rs"]
mod block_tests;
#[path = "loops/range_tests.rs"]
mod range_tests;
#[path = "loops/quad_tests.rs"]
mod quad_tests;

#[path = "loops/edit_tests.rs"]
mod edit_tests;

#[path = "loops/fragment_tests.rs"]
mod fragment_tests;

#[path = "visit/tests.rs"]
mod visit_tests;

#[path = "values/tests.rs"]
mod value_tests;

#[path = "groups/tests.rs"]
mod group_schedule_tests;

#[path = "joins/tests.rs"]
mod join_tests;

#[path = "returns/tests.rs"]
mod return_tests;

#[path = "effects/tests.rs"]
mod effect_tests;

#[path = "windows/tests.rs"]
mod window_tests;

#[path = "intervals/tests.rs"]
mod interval_tests;

#[path = "broadcast/tests.rs"]
mod broadcast_tests;

#[path = "schedule/tests.rs"]
mod schedule_tests;

#[path = "../common/projection/banks/tests.rs"]
mod doubleword_tests;

#[path = "../common/projection/fused/tests.rs"]
mod private_registers;
