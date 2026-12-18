//! @ref LLP 0049.017.010.004#one-occurrence
use super::{Trial, compile, linked, setup};

#[path = "substitution.rs"]
mod substitution;

const APP: &str = include_str!("cascade.lsrm");
const ASM: &str = include_str!("cascade.S");
const MAIN: &str = r#"
#include <stdint.h>
#include <assert.h>
typedef uint32_t U;
extern U gold_cascade(U,U,U*,U);
int main(void) {
    U values[] = {0,1,2,5,6,7,8,9,0x80000000,UINT32_MAX};
    for(int i=0;i<10;i++) for(int j=0;j<10;j++) for(int k=0;k<10;k++){
        U a=values[i], b=values[j], c=values[k], x=a<b?a:b, y=x<c?x:c;
        U cells[]={51,52,53,54,55};
        assert(!gold_cascade(a,b,cells+1,c));
        assert(cells[0]==51 && cells[1]==x && cells[2]==y && cells[3]==(y&1) && cells[4]==55);
    }
    return 0;
}
"#;

fn inspect(t: &Trial, code: &str, asm: &str, before: bool, ok: bool) -> String {
    t.write("cascade.lsrm", code);
    t.write("caller.S", asm);
    let ordered = if before {
        ["caller.S", "leaves.S"]
    } else {
        ["leaves.S", "caller.S"]
    };
    t.run(
        "clang",
        &["-O3", "main.c", ordered[0], ordered[1], "-o", "control"],
        true,
    );
    let mut extra = vec!["--also-entry", "parity.lsrm"];
    if t.0.join("bound.lsrm").exists() {
        extra.extend(["--also-entry", "bound.lsrm"]);
    }
    extra.extend(["--with-caller", "cascade.lsrm"]);
    linked(t, include_str!("../../../entry/clamp.lsrm"), ok, &extra)
}

// @ref LLP 0049.017.010.005#profile-before-changing-reuse
// Move the slow modules together only for the timing experiment.
// Retain the individual imports in the actual test, including failures.
fn replay(t: &Trial, image: &str) -> String {
    compile(t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    compile(t, "Frame", include_str!("../../../entry/Frame.lean"));
    let mut log = compile(t, "Image", image);
    for (name, body) in [
        ("Names", include_str!("../../../entry/Names.lean")),
        ("Nested", include_str!("../../../entry/Nested.lean")),
        ("Effects", include_str!("../../../entry/Effects.lean")),
        ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
        ("Path", include_str!("../../../entry/Path.lean")),
        ("Trace", include_str!("../../../entry/Trace.lean")),
        ("Wide", include_str!("../../../entry/Wide.lean")),
        ("Delivery", include_str!("../../../entry/Delivery.lean")),
        ("Bridge", include_str!("../../../entry/Bridge.lean")),
        ("Calls", include_str!("../../../entry/Calls.lean")),
        ("Legs", include_str!("../../../entry/Legs.lean")),
        ("Carry", include_str!("../../../entry/Carry.lean")),
        ("Continue", include_str!("../../../entry/Continue.lean")),
        ("Actions", include_str!("../../../entry/Actions.lean")),
        ("Clamp", include_str!("../../../entry/Clamp.lean")),
        ("Parity", include_str!("Parity.lean")),
        ("Cascade", include_str!("Cascade.lean")),
        ("CallRoute", include_str!("CallRoute.lean")),
    ] {
        log.push_str(&compile(t, name, body));
    }
    log
}

fn fixture() -> Option<Trial> {
    let t = setup()?;
    t.write(
        "line.lsrk",
        &format!(
            "{}\n{}",
            include_str!("../../../entry/clamp.lsrk"),
            include_str!("parity.lsrk")
        ),
    );
    t.write("parity.lsrm", include_str!("parity.lsrm"));
    let (clamp, tail) = include_str!("two.S")
        .split_once(".globl _gold_two")
        .unwrap();
    let (_, parity) = tail.split_once(".globl _gold_parity").unwrap();
    t.write("leaves.S", &format!("{clamp}.globl _gold_parity{parity}"));
    t.write("main.c", MAIN);
    Some(t)
}

#[test]
fn second_return() {
    let Some(t) = fixture() else { return };
    let relay = APP
        .replace("x8,nzcv", "x8,x9,nzcv")
        .replace("mov x1,second", "mov x9,second\n\t\tmov x1,x9");
    let asm = ASM.replace("mov x1,x3", "mov x9,x3\n    mov x1,x9");
    for before in [true, false] {
        for (code, body, direct) in [(APP, ASM, true), (relay.as_str(), asm.as_str(), false)] {
            // Fresh import path per image. Prior modules cannot satisfy
            // a missing dependency, even after an identical export.
            let t = fixture().expect("tools checked at test entry");
            let image = inspect(&t, code, body, before, true);
            let mut log = replay(&t, &image);
            log.push_str(&compile(&t, "Use", include_str!("Use.lean")));
            let demand = format!(
                r#"import Use
open ArmBlock.Link
example := combined (worker:=Laser.Portable.mainEntry) (by linked_layout) Cascade.same
theorem demand : direct = {direct} ∧ via = {} := by decide +kernel
#print axioms demand
"#,
                !direct
            );
            log.push_str(&compile(&t, "Observe", &demand));
            for key in [
                "Cascade.observed",
                "Cascade.feeds",
                "combined",
                "demand",
                "ArmBlock.Link.checkedStep",
                "ArmBlock.Link.mirrored",
            ] {
                assert!(log.contains(&format!("'{key}' depends on axioms")), "{log}");
            }
            t.run("./control", &[], true);
        }
    }
    // Both calls and the exact second setup remain present. The final
    // result sometimes agrees even though the caller ignores the cell.
    let wrong = APP.replace("ldr w0,[slot,#0]\n\t\tadd x1", "mov x0,second\n\t\tadd x1");
    let body = ASM.replace("ldr w0,[x2,#0]\n    add x1", "mov x0,x3\n    add x1");
    let image = inspect(&t, &wrong, &body, true, true);
    replay(&t, &image);
    let log = compile(&t, "Ignored", include_str!("Ignored.lean"));
    let missing = include_str!("../../../entry/Continue.lean").replace("import Carry", "");
    let error = super::super::lean(&t, "Missing", &missing, false);
    assert!(
        error.contains("unknown namespace `Laser.Portable`"),
        "{error}"
    );
    assert!(log.contains("'ignored' depends on axioms"), "{log}");
}

#[test]
fn caller_gaps() {
    let Some(t) = fixture() else { return };
    for (op, body) in [
        ("orr x1,x1,x3,lsl #32", "orr x1,x1,x3,lsl #32"),
        ("csel x1,x3,x3,ls", "csel x1,x3,x3,ls"),
    ] {
        let err = inspect(
            &t,
            &APP.replace("mov x1,second", op),
            &ASM.replace("mov x1,x3", body),
            false,
            false,
        );
        assert!(err.contains("unsupported caller instruction"), "{err}");
    }
    for body in [
        ASM.replacen("bl _gold_clamp", "b _gold_parity", 1),
        ASM.replace("add x2,x2,#4", "add x2,x2,#0"),
        ASM.replace("ldp x29,x30", "ldp x29,x9"),
    ] {
        let err = inspect(&t, APP, &body, true, false);
        assert!(err.contains("caller.checked"), "{err}");
    }
}
