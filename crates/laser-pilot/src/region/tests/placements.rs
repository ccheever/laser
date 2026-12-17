//! @ref LLP 0047.010.003#revision — detect changes in register identity
//! even when ordinary definite assignment still succeeds.
use super::*;

const K: &str = include_str!("../../../../../examples/direct/placement/decode.lsrk");
const BODY: &str = include_str!("../../../../../examples/direct/placement/decode.lsrm");

fn reject(m: &IrModule, text: &str, why: &str) {
    let e = Region::parse(m, text)
        .err()
        .expect("accepted bad placement");
    assert!(e.contains(why), "{why}: {e}");
}

#[test]
fn relocation_changes_only_the_three_operand_sites() {
    let m = checked(K);
    let old = good(&m, BODY);
    let mut moved = good(&m, &BODY.replace("carry = x2", "carry = x9"));
    assert_eq!(old.code.len(), 15);
    assert_eq!(moved.code.len(), 15);
    for (pc, (a, b)) in old.code.iter().zip(&moved.code).enumerate() {
        let change = match pc {
            2 | 8 => 2 ^ 9,
            7 => (2 ^ 9) * 33,
            _ => 0,
        };
        assert_eq!(a.word ^ b.word, change, "{pc}");
    }
    assert!(
        moved.report.instructions[5]
            .required_names
            .contains(&"carry in x9".into())
    );
    assert_eq!(
        moved.report.instructions[7].expanded.as_deref(),
        Some("eor x9, x9, x5")
    );
    let case = "[1,3,0,7] => 0 [1,2,0,7]";
    assert!(moved.replay(case, 500).unwrap());
    let mut reuse = good(&m, &BODY.replace("status = x4", "status = x2"));
    assert!(reuse.replay(case, 500).unwrap());
    // A wrong assignment to the right cell still needs an oracle.
    let mut wrong = good(&m, &BODY.replace("eor ", "orr "));
    assert!(wrong.replay(case, 500).unwrap_err().contains("Pilot"));
}

#[test]
fn fail_on_a_single_bad_predecessor_latch_or_exit() {
    let m = checked(K);
    let text = BODY.replace("carry = x2", "carry = x9");
    for (before, after, why) in [
        ("bind x.cursor", "bind x0", "entry supplies raw x0"),
        ("mov x.status, #0", "mov x4, #0", "writes raw x4"),
        (
            "b.ne loop",
            "lsr w9, w.left, #0\n    b.ne loop",
            "writes raw x9",
        ),
        (
            "b.ne loop",
            "b.eq done\n    mov x9, #0\n    b loop",
            "writes raw x9",
        ),
        ("str x.carry", "str x9", "writes carry in x9"),
        (
            "cbz x.word, fail",
            "cbz x.word, fail\n    cbnz x.word, keep\n    mov x9, #0\n  keep:",
            "writes raw x9",
        ),
        ("eor x.carry, x.carry", "eor x.carry, x9", "cannot mix"),
        (
            "eor x.carry, x.carry",
            "eor x.carry, x09",
            "invalid register",
        ),
        (
            "eor x.carry, x.carry",
            "eor x.carry, x+9",
            "invalid register",
        ),
        ("ldr x.word", "ldr x.lost", "undeclared placement"),
        ("place carry = x9", "place carry = w9", "xN or vN"),
        (
            "place carry = x9",
            "place carry = v9",
            "unsupported register",
        ),
        (
            "place carry = x9",
            "place carry = v24",
            "wrong register bank",
        ),
        (
            "place carry = x9",
            "place carry = x9\n  place carry = x7",
            "duplicate placement",
        ),
        (
            "place carry = x9",
            "place carry = x9\n  place ghost = x7",
            "unused placement",
        ),
    ] {
        reject(&m, &text.replace(before, after), why);
    }
}

#[test]
fn insert_needs_an_old_name_and_a_use_cannot_hide_scratch() {
    let m = checked(K);
    let base = BODY
        .replace("  returns", "  place pair = v31\n  returns")
        .replace(
            "    mov x.status, #1",
            "    movi v.pair.16b, #0\n    ins v.pair.d[1], x.left\n    mov x.status, #1",
        );
    good(&m, &base);
    reject(
        &m,
        &base.replace("movi v.pair", "movi v31"),
        "writes raw v31",
    );
    reject(
        &m,
        &base.replace("ins v.pair", "ins v31"),
        "writes pair in v31",
    );
    let call=base.replace("  returns","  op twice(out d, in a):\n    orr d.16b, a.16b, a.16b\n    orr d.16b, d.16b, a.16b\n  end\n  returns")
        .replace("    mov x.status, #1","    use twice v24, v.pair\n    mov x.status, #1");
    good(&m, &call);
    reject(&m, &call.replace("twice v24", "twice v31"), "cannot mix");
    reject(
        &m,
        &call.replace("orr d.16b, a.16b", "orr v31.16b, a.16b"),
        "formal",
    );
    let loads = base
        .replace("  returns", "  place first = v30\n  returns")
        .replace(
            "movi v.pair.16b, #0",
            "ld2 {v.first.8b, v.pair.8b}, [x.cursor]",
        );
    // Only inspect operand identity. The extra access isn't in the original contract.
    Region::parse(&m, &loads).unwrap();
    reject(&m, &loads.replace("v.pair.8b", "v31.8b"), "writes raw v31");
    assert!(Region::parse(&m, &loads.replace("v30", "v0")).is_err());
    assert!(
        Region::parse(
            &m,
            &loads.replace("ld2 {v.first.8b, v.pair.8b}", "ld1 {v.pair.d}[0]")
        )
        .is_err()
    );
}

#[test]
fn rowaddr_never_labels_the_implicit_base_as_a_destination() {
    let m = checked(
        &include_str!("../../../../../examples/direct/row_gather.lsrk")
            .replace("  validated links(data:)\n", ""),
    );
    let raw = include_str!("../../../../../examples/direct/row_gather.lsrm")
        .replace("  reuse fields", "  place addr = x3\n  place index = x2")
        .replace("w2,", "w.index,")
        .replace("x2,", "x.index,")
        .replace(
            "add x3, x0, x.index, lsl #2",
            "rowaddr x.addr, data, x.index in data",
        )
        .replace("w4, [x3]", "w4, [x.addr]");
    good(&m, &raw);
    reject(
        &m,
        &raw.replace("addr = x3", "addr = x0"),
        "distinct destination",
    );
    let named_base = raw.replace("bind x0", "place root = x0\n  bind x.root");
    reject(&m, &named_base, "entry supplies root in x0");
    good(
        &m,
        &named_base.replace(
            "rowaddr x.addr, data, x.index in data",
            "add x.addr, x.root, x.index, lsl #2",
        ),
    );
}
