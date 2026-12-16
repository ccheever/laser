fn migration_text(dst: &mut Vec<u8>, s: &str) {
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s.as_bytes())
}

fn migration_outcome(d: &[u8]) -> Outcome {
    let mut reader = Reader(d);
    match reader.num() {
        0 => {
            let id = exact_diag::catalog::find(&reader.text()).unwrap().id;
            let out = Outcome::refused(vec![Diagnostic::new(id, reader.text())]);
            assert!(reader.0.is_empty());
            out
        }
        1 => {
            let size = reader.num();
            Outcome::new(
                serde_json::from_slice(reader.take(size)).unwrap(),
                std::str::from_utf8(reader.0).unwrap().to_owned(),
            )
        }
        _ => unreachable!(),
    }
}

// Retain one session and its policy for the duration of a walk. The
// list, current file and completion are immutable across a K retry.
fn migration_driver(
    req: &Request,
    mut trace: impl FnMut(&[u32; 8], u32, u32, bool, &str, &str, &[u8], i64),
) -> Outcome {
    let prior = req.flag("from-exact2");
    let inventory = req.flag("stability-inventory");
    let project = req.cwd.join(req.target.as_deref().unwrap_or("."));
    let root = project.to_string_lossy();
    let mut st = [0; 8];
    let mut lines = vec![0; 2048];
    let mut d = vec![0; 4096];
    let mut file = "";
    let mut path = PathBuf::new();
    let mut source = String::new();
    let mut data = Vec::new();
    let mut policy = None;
    let mut session = None;
    let mut files = k::xcli_files_begin().unwrap();
    let mut names = Vec::new();
    let mut ends = Vec::new();
    let mut loan = k::CliCompileSession::default();
    let mut walk = [0u32; 2];
    let mut reply = 0;
    loop {
        let [listed, clipped] = walk;
        let cut = clipped != 0;
        let op = k::xcli_migrate(
            inventory,
            prior,
            reply,
            listed,
            cut,
            root.as_bytes(),
            file.as_bytes(),
            source.as_bytes(),
            &data,
            &mut st,
            &mut lines,
            &mut d,
        )
        .unwrap();
        if op == -1 {
            assert!(lines.len() < u32::MAX as usize);
            lines.resize(lines.len().saturating_mul(2).min(u32::MAX as usize), 0);
            assert!(d.len() < u32::MAX as usize);
            d.resize(d.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        trace(&st, reply, listed, cut, file, &source, &data, op);
        data.clear();
        reply = 0;
        match op {
            0 => return migration_outcome(&d[..st[7] as usize]),
            1 => match contract::WorkspacePolicy::new(&project, st[5] as usize, usize::MAX) {
                Ok(p) => policy = Some(p),
                Err(e) => {
                    reply = 1;
                    data = e.to_string().into_bytes()
                }
            },
            2 => {
                for issue in contract::Manifest::authored_diagnostics(policy.as_ref().unwrap()) {
                    migration_text(&mut data, &issue.pointer);
                    migration_text(&mut data, &issue.remedy)
                }
            }
            3 => {
                let p = policy.as_ref().unwrap();
                match p.list_contract_files(None, usize::MAX, st[6] as usize, usize::MAX) {
                    Ok((_, paths, truncated)) => {
                        file = "";
                        ends.resize(paths.len(),0);
                        for path in paths {
                            while !k::xcli_files_push(&mut files, &mut ends, &mut names, path.as_bytes()).unwrap() {
                                assert!(names.len() < u32::MAX as usize);
                                names.resize(names.len().saturating_mul(2).clamp(256, u32::MAX as usize), 0);
                            }
                        }
                        if k::xcli_migration_open(&mut loan, files.count, truncated, &mut walk).unwrap() {
                            assert_eq!((loan.workspace_policy, loan.cache, loan.contract_overlays), (1, 2, 3));
                            session = Some(contract::CompileSession::with_workspace_policy(policy.take().unwrap()));
                        }
                    }
                    Err(e) => {
                        reply = 1;
                        data = e.to_string().into_bytes()
                    }
                }
            }
            4 => {
                let span = k::xcli_files_select(files, &ends, st[2]).unwrap();
                assert!(span.found);
                file = std::str::from_utf8(&names[span.first as usize..span.end as usize]).unwrap();
                let p = session.as_ref().unwrap().workspace_policy().unwrap();
                match p.read_relative_file(file, p.max_file_bytes()) {
                    Ok((full, _, text)) => {
                        path = full;
                        source = text;
                    }
                    Err(e) => {
                        reply = 1;
                        data = e.to_string().into_bytes()
                    }
                }
            }
            5 => match session
                .as_mut()
                .unwrap()
                .migrate_path_source(&path, &source)
            {
                Ok(after) => data = after.into_bytes(),
                Err(errors) => {
                    reply = 2;
                    for e in errors {
                        data.extend(e.span.line.to_le_bytes());
                        data.extend(e.span.col.to_le_bytes());
                        migration_text(&mut data, &e.message)
                    }
                }
            },
            _ => unreachable!(),
        }
    }
}
pub fn migrate(request: &Request) -> Outcome {
    migration_driver(request, |_, _, _, _, _, _, _, _| {})
}
