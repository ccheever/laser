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

// @ref LLP 0049.015.000#revision — adjacency follows use order,
// including through nested substitutions and the v31 to v0 boundary.
#[test]
fn table_formals_and_physical_uses() {
    let src = "op gather(edit x, in b, in i, in a):
tbx x.8b, {a.16b, b.16b}, i.8b
end
op outer(in lo, in order, edit dst, in hi):
use gather dst, hi, order, lo
end";
    let mut lib = crate::region::program::Library::default();
    let mut lines = src.lines().enumerate();
    while let Some((line, header)) = lines.next() {
        lib.define(line, header.strip_prefix("op ").unwrap(), &mut lines)
            .unwrap();
    }
    let mut alias = "use gather dst, x, y, x\nend".lines().enumerate();
    assert!(
        lib.define(0, "repeat(edit dst, in x, in y):", &mut alias)
            .unwrap_err()
            .contains("cyclic table")
    );
    let (d, text) = lib.expand("outer v31, v4, v2, v0", 0).unwrap();
    assert_eq!(text, ["tbx v2.8b, {v31.16b, v0.16b}, v4.8b"]);
    assert_eq!((d.inputs, d.outputs), (0x80000015, 4));
    assert!(lib.expand("outer v31, v0, v2, v0", 0).is_ok());
    for args in [
        "v0, v4, v2, v0",
        "v31, v4, v2, v1",
        "v7, v4, v2, v8",
        "v31, v2, v2, v0",
    ] {
        assert!(lib.expand(&format!("outer {args}"), 0).is_err());
    }
    let m = checked(SOURCE);
    for (lines, reason) in [
        (
            "op bad(out x, in a):\ntbx x.8b, {a.16b}, a.8b",
            "read-before-write",
        ),
        (
            "op bad(edit x, in a):\ntbl x.8b, {a.16b}, a.8b",
            "read-before-write",
        ),
        (
            "op bad(out x, in a):\ntbl x.8b, {a.16b, x.16b}, a.8b",
            "read-before-write",
        ),
        (
            "op bad(out x, in a, in b):\ntbl x.8b, {a.16b, b.16b}, a.8b\ntbl x.8b, {b.16b, a.16b}, x.8b",
            "cyclic table",
        ),
        (
            "op bad(out x, in a):\ntbl x.8b, {a.16b, a.16b}, a.8b",
            "cyclic table",
        ),
        (
            "op bad(out x, in a, in b, in c):\ntbl x.8b, {a.16b, b.16b}, c.8b\ntbl x.8b, {a.16b, c.16b}, b.8b",
            "conflicting table",
        ),
        (
            "op bad(out x, in a):\ntbl x.8b, {v0.16b}, a.8b",
            "unknown vector formal",
        ),
    ] {
        reject(
            &m,
            &ORIGINAL.replace("  returns", &format!("{lines}\nend\n  returns")),
            reason,
        );
    }
    for op in [
        "tbx v2.16b, {v0.16b}, v1.16b",
        "tbl v2.16b, {v31.16b, v0.16b}, v1.16b",
    ] {
        let source = STAGES.replacen(
            "    use channels v2, v3, v0, v1",
            &format!("    {op}\n    use channels v2, v3, v0, v1"),
            1,
        );
        assert!(
            !Region::parse(&m, &source)
                .unwrap()
                .report
                .diagnostics
                .is_empty()
        );
    }
}

#[test]
fn table_chain_uses_all_24_formals() {
    let mut lib = crate::region::program::Library::default();
    let mut child = "tbl x.16b, {x.16b, y.16b}, x.16b\nend".lines().enumerate();
    lib.define(0, "join(edit x, in y):", &mut child).unwrap();
    let args = (0..24)
        .rev()
        .map(|i| format!("{} a{i}", if i == 23 { "in" } else { "edit" }))
        .collect::<Vec<_>>();
    let body = (0..23)
        .map(|i| format!("use join a{i}, a{}\n", i + 1))
        .collect::<String>()
        + "end";
    lib.define(
        0,
        &format!("all({}):", args.join(", ")),
        &mut body.lines().enumerate(),
    )
    .unwrap();
    let regs = (0..24)
        .rev()
        .map(|i| format!("v{}", (i + 16) % 32))
        .collect::<Vec<_>>();
    let (d, words) = lib.expand(&format!("all {}", regs.join(", ")), 0).unwrap();
    assert_eq!(words[15], "tbl v31.16b, {v31.16b, v0.16b}, v31.16b");
    assert_eq!((d.inputs, d.outputs), (0xffff00ff, 0xffff007f));
    let mut bad = "use join left, shared\nuse join right, shared\nend"
        .lines()
        .enumerate();
    assert!(
        lib.define(0, "conflict(edit left, edit right, in shared):", &mut bad)
            .unwrap_err()
            .contains("conflicting table")
    );
    let mut cycle = "use join left, right\nuse join right, left\nend"
        .lines()
        .enumerate();
    assert!(
        lib.define(0, "cycle(edit left, edit right):", &mut cycle)
            .unwrap_err()
            .contains("cyclic table")
    );
}
