//! @ref LLP 0048.004#revision — compare physical sites and expose
//! definition, substitution and placement errors before trial assembly.
use super::*;

const SOURCE: &str = include_str!("../../../../../examples/direct/stereo/stereo.lsrk");
const STAGES: &str = include_str!("../../../../../examples/direct/stereo/stages.lsrm");
const FOLDED: &str = include_str!("../../../../../examples/direct/stereo/folded.lsrm");
const ORIGINAL: &str = include_str!("../../../../../examples/direct/stereo/stereo.lsrm");

fn reject(m: &IrModule, text: &str, why: &str) {
    let Some(err) = Region::parse(m, text).err() else {
        panic!("accepted {why}")
    };
    assert!(err.contains(why), "{why}: {err}");
}

#[test]
fn nested_uses_flatten_before_label_assignment() {
    let m = checked(SOURCE);
    let a = good(&m, ORIGINAL);
    let b = good(&m, FOLDED);
    let words = |g: &Region| g.code.iter().map(|i| i.word).collect::<Vec<_>>();
    assert_eq!(words(&a), words(&b));
    assert_eq!(b.programs.len(), 2);
    for p in &b.programs {
        assert_eq!((p.inputs, p.outputs, p.expected.len()), (0xf0, 3, 4));
    }
    let graph = good(&m, STAGES);
    let mut flat = Vec::new();
    for site in graph
        .report
        .instructions
        .iter()
        .filter(|s| s.text.starts_with("use channels"))
    {
        flat.push(site.expanded.as_deref().unwrap());
    }
    assert_eq!(flat.len(), 4);
    assert!(flat[0].contains("v2.8h, v0.8h"));
    assert!(flat[1].contains("v3.8h, v1.8h"));
    let changed = STAGES.replace("shadd d.", "srhadd d.");
    let diff = words(&graph)
        .into_iter()
        .zip(words(&good(&m, &changed)))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(diff, 6);
    let bad = STAGES.replace("preserve x2", "preserve v2");
    assert!(!Region::parse(&m, &bad).is_ok_and(|g| g.report.diagnostics.is_empty()));
}

#[test]
fn reject_hidden_or_mistyped_program_effects() {
    let m = checked(SOURCE);
    for (old, new, why) in [
        (
            "use channels v2, v3, v0",
            "use channels v2, v3, v2",
            "overlapping writable formal a",
        ),
        (
            "use exchange a, x",
            "use exchange a, a",
            "overlapping writable formal d",
        ),
        ("use mean v2, v0", "use mean v8, v0", "unsupported register"),
        (
            "use mean v2, v0",
            "use mean v2, v2",
            "overlapping writable formal d",
        ),
        ("use mean v2, v0", "use mean v2", "wrong register count"),
        (
            "shadd d.8h, x.8h, d.8h",
            "shadd d.8h, x.8h, x.8h",
            "formal d",
        ),
        (
            "shadd d.8h, x.8h, d.8h",
            "shadd x.8h, x.8h, d.8h",
            "write effect",
        ),
        ("op mean(edit d", "op mean(out d", "read-before-write"),
        (
            "shadd d.8h, x.8h, d.8h",
            "shadd d.8h, v4.8h, d.8h",
            "unknown vector formal",
        ),
        ("use exchange a, x", "use channels a, b, x, y", "earlier op"),
        ("op channels", "op exchange", "duplicate op"),
        ("use mean v2, v0", "use mean q2, v0", "bare vector register"),
    ] {
        reject(&m, &STAGES.replacen(old, new, 1), why);
    }
    reject(
        &m,
        &FOLDED.replace("    shrn l.4h, lo.4s, #2\n", ""),
        "formal l",
    );
    for (op, why) in [
        ("op unused(out a):\nend", "empty op"),
        (
            "op unused(out a):\nret\nend",
            "expected a vector instruction",
        ),
        ("op unused(out a):\nldr a.8h, [x0]\nend", "invalid"),
        ("op unused(out x, in x):\nend", "duplicate formal"),
        ("op unused(edit a):\nmovi a.16b, #0\nend", "formal a"),
    ] {
        reject(
            &m,
            &STAGES.replace("  returns", &format!("  {op}\n  returns")),
            why,
        );
    }
}

#[test]
fn expansion_cost_is_bounded_before_copying() {
    let m = checked(SOURCE);
    let mut defs = String::from("op p0(edit x):\nshadd x.8h, x.8h, x.8h\nend\n");
    for i in 1..=12 {
        let j = i - 1;
        defs.push_str(&format!("op p{i}(edit x):\nuse p{j} x\nuse p{j} x\nend\n"));
    }
    reject(
        &m,
        &ORIGINAL.replace("  returns", &format!("{defs}  returns")),
        "op expansion exceeds",
    );
    let small = &defs[..defs.find("op p11(").unwrap()];
    let text = ORIGINAL
        .replace("  returns", &format!("{small}  returns"))
        .replace("  done:", &format!("{}  done:", "use p10 v0\n".repeat(4)));
    reject(&m, &text, "region expansion exceeds");
}

#[test]
fn aliased_inputs_and_a_skipped_definition() {
    let m = checked(SOURCE);
    let from = STAGES.replacen(
        "use channels v2, v3, v0, v1",
        "use channels v2, v3, v0, v0",
        1,
    );
    let g = good(&m, &from);
    assert_eq!(g.programs[0].inputs, 1);
    assert_eq!(g.programs[0].outputs, 12);
    assert!(g.report.entry.iter().any(|s| s.starts_with("perm d.")));
    let skipped = STAGES
        .replacen("  side:\n", "  side:\n    cbz x2, skip\n", 1)
        .replacen("    use channels", "  skip:\n    use channels", 1);
    let missed = Region::parse(&m, &skipped).unwrap();
    assert!(
        missed
            .report
            .diagnostics
            .iter()
            .any(|s| s.contains("undefined") && s.contains("v0")),
        "{:?}",
        missed.report.diagnostics
    );
}
