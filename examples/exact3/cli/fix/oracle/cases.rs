// The caller appends this driver to a byte-for-byte copy of the test
// file so it can use the private RNG, record and outcome constructors.
pub fn samples(mut emit: impl FnMut(&[Item], &[&Diagnostic])) {
    let owned = records();
    let records: Vec<&Diagnostic> = owned.iter().collect();
    let fix = Fix::edit("e", Applicability::MachineApplicable, vec![]);
    let edit = FileEdit {
        file: "f".into(),
        revision: "sha256:0".into(),
        replacements: vec![],
    };
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for _ in 0..2000 {
        let n = rng.below(10);
        let mut items: Vec<Item> = (0..n)
            .map(|_| {
                let file = rng.below(3);
                let spelling = ["", "./"][rng.below(2)];
                Item {
                    record: rng.below(records.len()),
                    fix: &fix,
                    edit: &edit,
                    file: File {
                        written: format!("{spelling}f{file}"),
                        identity: PathBuf::from(format!("/f{file}")),
                    },
                    outcome: outcome(&mut rng, file),
                }
            })
            .collect();
        emit(&items, &records);
        rng.shuffle(&mut items);
        emit(&items, &records);
    }
    let mut items = vec![];
    for (path, identity, revision, count) in [
        ("first", "/a/x", "x", 0),
        ("./x", "/a//./x/", "x", 0),
        ("x", "/a/x", "y", 0),
        ("other", "/a/x", "x", 1u64 << 35),
        ("relative", "./x", "x", 0),
        ("x", "x", "x", 0),
        ("é \n\"", "a/../x", "x", 0),
    ] {
        items.push(Item {
            record: 0,
            fix: &fix,
            edit: &edit,
            file: File {
                written: path.into(),
                identity: identity.into(),
            },
            outcome: Outcome::Applied(Written {
                revision: revision.into(),
                bytes: count,
            }),
        });
    }
    emit(&items, &records);
    for (id, detail) in [
        (ids::FIX_STALE_REVISION, "old"),
        (ids::FIX_STALE_REVISION, "new"),
        (ids::FIX_NOT_MACHINE_APPLICABLE, "new"),
        (ids::FIX_EDIT_INVALID, "\n\"é"),
        (ids::FIX_IO_FAILED, "new"),
    ] {
        items.push(Item {
            record: 1,
            fix: &fix,
            edit: &edit,
            file: File {
                written: "x".into(),
                identity: "/a/x".into(),
            },
            outcome: Outcome::Skipped(Reason {
                id,
                detail: detail.into(),
            }),
        });
    }
    emit(&items, &records);

    let help = |level| Fix::command("help", level, ["exact", "help"]);
    let one = Diagnostic::new(ids::FIX_UNREPAIRED, "a")
        .fix(help(Applicability::None))
        .fix(Fix::command(
            "v",
            Applicability::MachineApplicable,
            ["exact", "version"],
        ));
    let two = Diagnostic::new(ids::FIX_UNREPAIRED, "b")
        .fix(help(Applicability::None))
        .fix(help(Applicability::PossiblyWrong));
    emit(&[], &[&one, &two]);
    let more = Diagnostic::new(ids::FIX_UNREPAIRED, "c")
        .fix(fix.clone())
        .fix(Fix::command(
            "later",
            Applicability::None,
            ["exact", "help"],
        ))
        .fix(Fix::command("args", Applicability::None, ["exact help"]))
        .fix(Fix::command("repeat", Applicability::None, ["exact help"]));
    emit(&[], &[&one, &more, &two]);
    let other = Fix::edit("e", Applicability::MachineApplicable, vec![edit.clone()]);
    let different = Fix::edit("different", Applicability::MachineApplicable, vec![]);
    let stale = FileEdit {
        revision: "old".into(),
        ..edit.clone()
    };
    let mut cases = vec![];
    for step in [&fix, &fix, &other, &different] {
        cases.push(Item {
            record: 0,
            fix: step,
            edit: &edit,
            file: File {
                written: "a".into(),
                identity: "/a".into(),
            },
            outcome: Outcome::Skipped(Reason {
                id: ids::FIX_NOT_MACHINE_APPLICABLE,
                detail: "detail".into(),
            }),
        });
    }
    for revision in [&stale, &edit] {
        cases.push(Item {
            record: 0,
            fix: &fix,
            edit: revision,
            file: File {
                written: "b".into(),
                identity: "/b".into(),
            },
            outcome: Outcome::Skipped(Reason {
                id: ids::FIX_STALE_REVISION,
                detail: "old".into(),
            }),
        });
        emit(&cases, &[&one, &more]);
    }
    for name in [
        "/a/x", "/a/z", "/a/..", "/a/y", "/a/.b", "/a/b", "/a", "/c", "/.", "/z", "/",
    ] {
        cases.push(Item {
            record: 0,
            fix: &fix,
            edit: &edit,
            file: File {
                written: name.into(),
                identity: name.into(),
            },
            outcome: Outcome::Applied(Written {
                revision: "ok".into(),
                bytes: 0,
            }),
        });
    }
    emit(&cases, &records);
}
