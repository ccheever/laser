//! @ref LLP 0049.019.004#one-proof-for-generated-blocks
//! Inspect two independently assembled schedules. Never run either image.
use super::{LASER, Trial, setup};

const BODY: &str = include_str!("../hit-blocks.lsrm");
const CONTROL: &str = include_str!("../../gold/asm.S");
const TOOLCHAIN: &str = include_str!("../../../../../lean/LaserCheck/lean-toolchain");

fn compile(t: &Trial, name: &str, source: &str) -> String {
    let file = format!("{name}.lean");
    t.write(&file, source);
    let log = t.run(
        "env",
        &[
            &format!("ELAN_TOOLCHAIN={}", TOOLCHAIN.trim()),
            "LEAN_PATH=.",
            "lean",
            "-j2",
            "-DwarningAsError=true",
            "-o",
            &format!("{name}.olean"),
            &file,
        ],
        true,
    );
    for line in log.lines().filter(|l| l.contains("depends on axioms")) {
        for axiom in line
            .split_once('[')
            .unwrap()
            .1
            .trim_end_matches(']')
            .split(", ")
        {
            assert!(
                matches!(axiom, "propext" | "Classical.choice" | "Quot.sound"),
                "{line}"
            );
        }
    }
    log
}

fn link(t: &Trial, control: &str) {
    t.write("control.S", control);
    t.write("main.c", "int main(void) {return 0;}");
    t.run("clang", &["main.c", "control.S", "-o", "control"], true);
}

fn image(t: &Trial, body: &str, ok: bool) -> String {
    t.write("body.lsrm", body);
    t.run(
        LASER,
        &[
            "query",
            "entry",
            "line.lsrk",
            "body.lsrm",
            "--symbol-prefix",
            "gold_",
            "--require-linked-entries",
            "control",
            "--proof-input",
        ],
        ok,
    )
}

#[test]
fn one_continuation_for_two_linked_searches() {
    let Some(t) = setup() else { return };
    // The proof frame is handwritten. Make declaration drift visible.
    assert_eq!(
        BODY.lines().nth(1).unwrap().trim(),
        "clobber x0, x2, x5, x6, x7, x8, x10, v0, v1, v2, nzcv"
    );
    for (name, source) in [
        ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
        ("Frame", include_str!("../../../entry/Frame.lean")),
        ("Prefix", include_str!("../Prefix.lean")),
        ("Window", include_str!("Window.lean")),
        ("Shape", include_str!("Shape.lean")),
        ("Dispatch", include_str!("Dispatch.lean")),
        ("Tail", include_str!("Tail.lean")),
        ("Tiny", include_str!("Tiny.lean")),
        ("Hit", include_str!("Hit.lean")),
    ] {
        compile(&t, name, source);
    }

    // Only independent loads move. LDUR still needs the new x7.
    let early = BODY
        .replace(
            "\t\t\tadd next,line,#(4<<k)\n\t\t\tcomptime if k>12:",
            "\t\t\tcomptime if k>12:\n\t\t\t\tadd next,line,#(4<<k)",
        )
        .replace(
            "ldr end,[line,#((4<<k)-4)]",
            "ldr end,[line,#((4<<k)-4)]\n\t\t\t\tadd next,line,#(4<<k)",
        );
    let assembly = CONTROL
        .replace(
            "    add x7, x0, #(4<<\\k)\n.if \\k > 12",
            ".if \\k > 12\n    add x7, x0, #(4<<\\k)",
        )
        .replace(
            "    ldr w8, [x0,#((4<<\\k)-4)]",
            "    ldr w8, [x0,#((4<<\\k)-4)]\n    add x7, x0, #(4<<\\k)",
        );
    link(&t, CONTROL);
    let ordinary = image(&t, BODY, true);
    assert!(image(&t, &early, false).contains("differs at word 46"));
    link(&t, &assembly);
    let changed = image(&t, &early, true);
    for (input, order) in [(ordinary, "near"), (changed, "early")] {
        compile(&t, "Image", &input);
        let log = compile(&t, "Linked", include_str!("Linked.lean"));
        assert!(log.contains("'boundedHit' depends on axioms"), "{log}");
        // Require the kernel to see the requested order at all ten sites.
        // Compare decoded words independently of labels and proof metadata.
        let schedule = format!(
            "\nexample : (List.range 10).all (fun j => matchesAt words (82-4*j) \
             (stepCode .{order} (2^(j+3)))) = true := by decide +kernel\n"
        );
        compile(
            &t,
            "Examples",
            &format!("{}{schedule}", include_str!("Examples.lean")),
        );
    }

    // MOVZ W0,#0,LSL #16 has the same effect as MOVZ W0,#0. Exact
    // byte comparison must refuse it even though the layout proof passes.
    link(
        &t,
        &CONTROL.replace(
            "LhitDone:\n    str w2, [x4]\n    mov w0, #0",
            "LhitDone:\n    str w2, [x4]\n    .long 0x52a00000",
        ),
    );
    assert!(image(&t, BODY, false).contains("differs at word 95"));
}
