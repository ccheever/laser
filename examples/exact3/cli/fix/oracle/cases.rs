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
}
