fn to_diag_fix(cwd: &Path, fix: &contract::DiagnosticFix) -> Fix {
    let mut b = Loan::new();
    let mut files = Vec::new();
    let mut size = 3;
    for f in &fix.files {
        let mut changes = Vec::new();
        for r in &f.replacements {
            let text = b.string(&r.text);
            changes.push(b.next());
            b.0.extend((r.start as u64).to_le_bytes());
            b.0.extend((r.end as u64).to_le_bytes());
            b.words(&[text]);
        }
        size += 3 * (1 + changes.len());
        let path = b.string(&rel_display(cwd, &f.file));
        let revision = b.string(&f.revision);
        let edits = b.list(&changes);
        files.push(b.words(&[path, revision, edits]));
    }
    let row = k::XcliDiagnosticEdit {
        title: b.string(&fix.title),
        applicability: fix.applicability as u32,
        files: b.list(&files),
    };
    let mut dst = vec![0; size];
    let n = k::xcli_diagnostic_edit(row, &b.0, &mut dst).unwrap();
    let mut words = dst[..n as usize].iter().copied();
    let mut next = || words.next().unwrap();
    let title = b.text(next());
    let applicability = match next() {
        0 => Applicability::MachineApplicable,
        1 => Applicability::PossiblyWrong,
        2 => Applicability::None,
        _ => unreachable!(),
    };
    let mut files = Vec::new();
    for _ in 0..next() {
        let file = b.text(next());
        let revision = b.text(next());
        let mut replacements = Vec::new();
        for _ in 0..next() {
            replacements.push(Replacement {
                start: next() as usize,
                end: next() as usize,
                text: b.text(next()),
            });
        }
        files.push(FileEdit {
            file,
            revision,
            replacements,
        });
    }
    assert!(words.next().is_none());
    Fix::edit(title, applicability, files)
}

fn plan_ops(platform: u32, origin: bool) -> [u32; 5] {
    let row = k::XcliAdmissionPlan {
        platform,
        plan: 1,
        source_map: 2,
        is_origin: origin.into(),
    };
    let mut ops = [0; 5];
    assert!(k::xcli_admission_plan(row, &mut ops).unwrap());
    ops
}
