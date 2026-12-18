//! @ref LLP 0049.017.000#revision — two static calls to one provider
//! must stay distinguishable even when rebinding makes them identical.
use super::{LASER, Trial, build, fs};

#[test]
fn open_calls_needs_a_checked_caller() {
    let t = Trial::new("open-options");
    for flags in [
        &["build", "entry.lsrk", "--open-calls"][..],
        &[
            "test",
            "entry.lsrk",
            "--open-calls",
            "--prove-asm",
            "--emit-caller",
            "entry.any",
        ],
        &[
            "build",
            "entry.lsrk",
            "--open-calls=entry.any",
            "--prove-asm",
            "--emit-caller",
            "entry.any",
        ],
    ] {
        assert!(t.run(LASER, flags, false).contains("--open-calls requires"));
    }
}

#[test]
fn open_calls_preserves_sites_and_artifacts() {
    let t = Trial::new("open-score");
    t.write(
        "patch.lsrk",
        include_str!("../../../../examples/crossing/triples/ochre/selected/patch.lsrk"),
    );
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/triples/ochre/selected/client.lsrk"),
    );
    let mut flags = vec![
        "--prove-asm",
        "--asm-only",
        "patch.product",
        "--emit-caller",
        "entry.score,patch.plain",
    ];
    let closed = build(&t, "closed", &flags);
    assert!(!closed.contains("open_calls"));
    flags.push("--open-calls");
    let opened = build(&t, "opened", &flags);
    for suffix in ["lib.a", "entry.portable.lsrw", "patch.portable.lsrw"] {
        assert_eq!(
            fs::read(t.0.join("opened").join(suffix)).unwrap(),
            fs::read(t.0.join("closed").join(suffix)).unwrap()
        );
    }
    for i in 0..2 {
        assert!(opened.contains(&format!(
            r#""field":"site{i}","provider":"patch.plain","lowered_span":"#
        )));
    }
    let s = fs::read_to_string(t.0.join("opened/caller.lean")).unwrap();
    assert!(s.contains("Open.M_entry.F_score.binding"));
    assert!(s.contains("Open.M_patch.F_plain.binding"));
    assert!(s.contains("def invoke_turn0 (run : Calls)"));
    assert!(s.contains("run.site0 (BitVec.ofNat 64"));
    // The closed theorem cannot distinguish two uses of plain. Replay
    // the independent specification, then exchange only the open sites.
    let proof = include_str!("../../../../examples/crossing/composition/Score.lean.in")
        .replace("M_client.", "M_entry.");
    let check = |text: &str, ok| {
        t.write("Score.lean", &format!("{text}{proof}"));
        let output = std::process::Command::new("lean")
            .env(
                "ELAN_TOOLCHAIN",
                include_str!("../../../../lean/LaserCheck/lean-toolchain").trim(),
            )
            .args(["-j2", "-DwarningAsError=true", "Score.lean"])
            .current_dir(&t.0)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.success(), ok, "{log}");
        if ok {
            assert!(log.contains("Triples.correct' depends") && !log.contains("sorryAx"));
        } else {
            assert!(
                log.contains("unsolved goals")
                    && log.contains("r (List.take 3 x)")
                    && log.contains("h (List.drop 3 x)"),
                "{log}"
            );
        }
    };
    check(&s, true);
    let swapped = s
        .replacen("run.site0 ", "run.temp ", 1)
        .replacen("run.site1 ", "run.site0 ", 1)
        .replacen("run.temp ", "run.site1 ", 1);
    check(&swapped, false);
    let patch = fs::read_to_string(t.0.join("patch.lsrk")).unwrap();
    t.write(
        "patch.lsrk",
        &patch
            .replace("fn product(", "pub fn product(")
            .replace("block inline", "block"),
    );
    flags[4] = "patch.product";
    let diagnostic = build(&t, "fail", &flags);
    assert!(
        diagnostic.contains("--open-calls needs an ordinary caller"),
        "{diagnostic}"
    );
    flags.push("--open-calls");
    assert!(build(&t, "fail", &flags).contains("duplicate"));
}
