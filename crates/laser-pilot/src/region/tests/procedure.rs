//! @ref LLP 0047.010.004#revision — exercise the signature separately
//! from the existing register placement checks.
use super::*;

const SPEC: &str = include_str!("../../../../../examples/direct/placement/shared.lsrk");
const PAIR: &str = include_str!("../../../../../examples/direct/placement/shared.lsrm");
const HIGH: &str = "eor x.high, x.low, x.high";

fn reject(m: &IrModule, body: &str, reason: &str) {
    assert_ne!(body, PAIR);
    let e = Region::parse(m, body).err().expect("unexpected acceptance");
    assert!(e.contains(reason), "expected {reason:?}, got {e:?}\n{body}");
}

#[test]
fn shared_procedure_has_two_real_calls_and_one_return_word() {
    let m = checked(SPEC);
    let mut g = good(&m, PAIR);
    let words = g.call_image().unwrap();
    assert_eq!(words.len(), 19);
    let at = g.call_map().unwrap();
    assert_eq!(&at[3..6], &[16, 17, 18]);
    assert_eq!(&at[14..17], &[16, 17, 18]);
    assert_eq!(words[0], 0xb50000e4);
    for (save, bl) in [(1, 0x9400000e), (9, 0x94000006)] {
        assert_eq!(words[save..save + 3], [0xaa1e03f1, bl, 0xaa1103fe]);
    }
    assert_eq!(words[16..], [0xca010000, 0xca010001, 0xd65f03c0]);
    let (proof, leaf) = g
        .direct_caller("checkPair", crate::region::trial::LIMIT)
        .unwrap();
    assert_eq!(leaf.words, words);
    assert_eq!(leaf.assembly.matches("bl Lpc16\n").count(), 2);
    assert!(proof.contains("∧ Private.valid layout allocation image linkedImage graph"));
    assert!(g.arm64_trial().is_err());
    let sites = &g.report.instructions;
    assert_eq!(sites.len(), 22);
    assert_eq!((sites[3].line, sites[14].line), (10, 10));
    assert_eq!((sites[1].line, sites[12].line), (16, 23));
    for args in [
        "2 3 1 5 0 => 0",
        "2 3 4 5 1 => 6",
        "2 3 18446744073709551615 5 0 => 2",
    ] {
        assert!(g.replay(args, 100).unwrap());
    }
    assert_eq!(g.procedure_visits(), [(2, 2), (10, 1)]);
    assert!(good(&checked(INITIAL), SCAN).call_image().is_none());
}

#[test]
fn results_owe_a_write_and_the_exact_ordered_identity() {
    let m = checked(SPEC);
    reject(
        &m,
        &PAIR.replacen("-> x.low, x.high", "-> x.high, x.low", 1),
        "ordered procedure results",
    );
    // An aliased placement previously used in a dead interval has the
    // right physical number but is still a different result.
    let alias = PAIR
        .replace("place high", "place old = x1\n  place high")
        .replace("bind x.high", "bind x.old")
        .replace(
            "cbnz x4",
            "orr x9, x.old, x.old\n    orr x.high, x9, x9\n    cbnz x4",
        );
    good(&m, &alias);
    reject(
        &m,
        &alias.replacen("-> x.low, x.high", "-> x.low, x.old", 1),
        "ordered procedure results",
    );
    reject(
        &m,
        &PAIR.replace(HIGH, &format!("cbz x.low, skip\n    {HIGH}\n  skip:")),
        "missing fresh result",
    );
    reject(
        &m,
        &PAIR.replace("edit x.low", "out x.low"),
        "undeclared read",
    );
    reject(
        &m,
        &PAIR.replace("edit x.high", "edit x.high, in x1"),
        "overlapping procedure register",
    );
    reject(
        &m,
        &PAIR.replace(HIGH, "eor x.high, x.low, x3"),
        "undeclared read",
    );
    reject(&m, &PAIR.replace(HIGH, "mov x17, #0"), "line 11:");
}

fn extra(role: &str, op: &str) -> String {
    PAIR.replace("edit x.high):", &format!("edit x.high, {role}):"))
        .replace(
            HIGH,
            &format!("{HIGH}\n    cbz x.low, skip\n    {op}\n  skip:"),
        )
}

#[test]
fn one_cold_clobber_conflicts_at_just_one_of_the_two_returns() {
    let m = checked(SPEC);
    good(&m, &extra("scratch x9", "lsr w9, w.low, #1"));
    reject(
        &m,
        &extra("scratch x2", "lsr w2, w.low, #1"),
        "clobbers live x2",
    );
    reject(
        &m,
        &extra("scratch v4", "movi v4.16b, #0"),
        "clobbers live v4",
    );
    reject(
        &m,
        &extra("scratch v4", "ins v4.d[1], x.low"),
        "undeclared read",
    );
    let flags = extra("scratch nzcv", "cmp w.low, w.high")
        .replace("cbnz x4, second", "cmp w4, w4\n    cbnz x4, second")
        .replace(
            "add x6, x.low, x2",
            "b.eq pass\n    mov x2, #0\n  pass:\n    add x6, x.low, x2",
        );
    reject(&m, &flags, "clobbers live Z");
}

#[test]
fn local_flow_is_closed_forward_and_register_only() {
    let m = checked(SPEC);
    for (bad, why) in [
        ("ret", "expected a register"),
        ("call pair -> x.low, x.high", "expected a register"),
        ("again:\n    cbnz x.low, again", "forward local"),
        ("cbnz x.low, second", "unknown label"),
        ("ldr x.high, [x2]", "register-only"),
    ] {
        reject(&m, &PAIR.replace(HIGH, bad), why);
    }
    reject(
        &m,
        &PAIR.replace("cbnz x4, second", "cbnz x4, __proc0_inside"),
        "reserved",
    );
    reject(
        &m,
        &PAIR.replace("call pair", "call missing"),
        "unknown proc",
    );
    reject(
        &m,
        &PAIR.replace("  end", "  end\n  proc pair(edit x.low):\n  end"),
        "duplicate proc",
    );
    let cut = PAIR.split("    umov").next().unwrap();
    reject(&m, cut, "following continuation");
}

// Text expansion also counts labels and declarations. The separate
// graph cap must bind before any physical branch is relocated.
#[test]
fn private_call_word_limit_precedes_relocation() {
    let m = checked(SPEC);
    let body = PAIR.replace("cbnz x4, second", "tbnz x4, #0, second");
    let padded = |n| {
        body.replacen(
            "    call pair",
            &format!("{}    call pair", "    mov x9, #0\n".repeat(n)),
            1,
        )
    };
    let g = good(&m, &padded(4096 - 22));
    assert_eq!(g.call_image().unwrap().len(), 4096 - 3);
    reject(&m, &padded(4096 - 21), "4096 words");
}
