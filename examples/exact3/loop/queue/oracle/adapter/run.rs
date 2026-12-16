fn timing(phase: &mut Instant, v: &mut QueueVerdict, tag: u32) {
    v.phase_seconds
        .insert(render(tag, &[]), phase.elapsed().as_secs_f64());
    *phase = Instant::now();
}

fn verify(gate: &GateReport, view: &Path, tree: &str, timeout: u64) -> Result<(), String> {
    let v = &gate.verdict;
    let interruption = gate.interruption().unwrap_or_default();
    let unchecked = v
        .checks
        .as_ref()
        .map_or(&[][..], |c| c.unchecked.as_slice());
    let worktree = v.tree.as_deref().unwrap_or_default();
    let index = gate.index.as_str();
    let tag = k::lo_queue_verify(
        v.passed,
        v.checks.is_some(),
        !unchecked.is_empty(),
        v.not_run.is_some(),
        !v.failures.is_empty(),
        interruption.as_bytes(),
        worktree.as_bytes(),
        index.as_bytes(),
        tree.as_bytes(),
    )
    .unwrap();
    Err(match tag {
        0 => return Ok(()),
        1 => interruption.into(),
        70 | 73 => render(tag, &[]),
        71 => render(tag, &[&unchecked.join(", ")]),
        72 => render(tag, &[v.not_run.as_deref().unwrap()]),
        74 | 75 => {
            let actual = [worktree, index][tag as usize - 74];
            let paths = crate::gate::tree_difference(
                view,
                tree,
                actual,
                Some(Instant::now() + Duration::from_secs(timeout)),
            );
            render(tag, &[actual, tree, &paths])
        }
        _ => unreachable!(),
    })
}

fn run(
    options: &SubmitOptions,
    mode: Mode,
    mut run_gate: impl FnMut(&GateOptions, &str, bool, Option<&str>, bool) -> GateReport,
) -> QueueVerdict {
    let started = Instant::now();
    let (operation, tip) = match mode {
        Mode::Submit => (1, false),
        Mode::Check {
            use_tip_message,
            admission,
        } => (2 + admission as u32, use_tip_message),
    };
    let input = options_input(options, tip);
    let mut state = [0; 35];
    let mut bytes = [0; 112];
    let mut reply = [0u64; 6];
    let mut action = 0;
    let mut v = QueueVerdict::default();
    let mut refusals = vec![];
    let mut denied = vec![];
    let mut error = String::new();
    let mut interrupts = None;
    let mut lease = None;
    let mut temp = None;
    let mut deny = None;
    let mut main = String::new();
    let mut submitted = String::new();
    let mut base = String::new();
    let mut tree = String::new();
    let mut message = options.message.clone();
    let mut changes = String::new();
    let mut candidate = String::new();
    let mut common = PathBuf::new();
    let mut root = PathBuf::new();
    let mut cache = PathBuf::new();
    let mut view = PathBuf::new();
    let mut record = PathBuf::new();
    let mut start = started;
    let mut phase = started;
    loop {
        let op =
            k::lo_queue_step(action, operation, &input, &mut state, &mut bytes, &reply).unwrap();
        if op == 0 {
            break;
        }
        let pc = state[4] as u32;
        let timeout = state[6];
        let mut result = 0;
        let effect = (|| -> Result<(), String> {
            match pc {
                1 => {
                    interrupts =
                        Some(Interrupts::new().map_err(|e| render(78, &[&e.to_string()]))?);
                    start = Instant::now();
                }
                2 => {
                    deny = options
                        .deny
                        .as_ref()
                        .map(std::path::absolute)
                        .transpose()
                        .map_err(|e| render(79, &[&e.to_string()]))?
                }
                3 | 12 => {
                    if pc == 3 {
                        if state[18] & 1 != 0 {
                            refusals.push(render(60, &[]));
                        }
                        if state[18] & 2 != 0 {
                            refusals.push(render(61, &[]));
                        }
                    }
                    if pc == 12 || state[17] == 0 {
                        if k::lo_queue_trim(message.as_bytes()).unwrap() as u32 == 0 {
                            refusals.push(render(62, &[]));
                        } else {
                            refusals.extend(
                                crate::checks::submission_message(&message, deny.as_deref()).err(),
                            );
                        }
                    }
                }
                4 => root = options.root.canonicalize().map_err(|e| e.to_string())?,
                5 => common = invoke(&root, pc, &[])?.into(),
                6 => {
                    lease = Some(Lease::acquire(
                        &common.join(render(57, &[])),
                        Duration::from_secs(timeout),
                    )?)
                }
                7 => main = invoke(&root, pc, &[])?,
                8 => {
                    if k::lo_queue_checked_out(invoke(&root, pc, &[])?.as_bytes()).unwrap() {
                        refusals.push(render(63, &[]));
                    }
                }
                9 => {
                    invoke(&root, pc, &[&options.branch])?;
                }
                10 => submitted = invoke(&root, pc, &[&options.branch])?,
                11 => message = invoke(&root, pc, &[&submitted])?,
                13 => {
                    base = invoke(&root, pc, &[&main, &submitted])?;
                    phase = Instant::now();
                }
                14 => {
                    changes = invoke(&root, pc, &[&base, &submitted])?;
                    if changes.is_empty() {
                        return Err(render(64, &[]));
                    }
                }
                15 => {
                    let mut git = Command::new("git");
                    git.current_dir(&root)
                        .env(render(89, &[]), &main)
                        .args(args(pc, &[&main, &submitted])?);
                    let merged = crate::process::run_until(git, || false, false)?;
                    if merged.code == Some(1) {
                        result = 1;
                        refusals.push(render(65, &[trimmed(&merged.log, true)]));
                        v.checks_not_run = args(84, &[])?;
                        timing(&mut phase, &mut v, 90);
                    } else if !merged.success {
                        return Err(render(66, &[trimmed(&merged.log, true)]));
                    } else {
                        let n = k::lo_queue_tree(merged.log.as_bytes()).unwrap();
                        if n == u32::MAX {
                            return Err(render(67, &[]));
                        }
                        tree = merged.log[..n as usize].into();
                    }
                }
                16 => union(
                    &root,
                    &changes,
                    [&base, &main, &submitted, &tree],
                    &mut refusals,
                )?,
                17 => {
                    if paths(0, &changes).next().is_some() {
                        let bound =
                            REPLAY_PATHS.in_revision(&root, &tree, true, &Default::default(), None);
                        if let Err(e) = bound.and_then(|(path, s)| replay_bounds(path, &s)) {
                            if !refusals.contains(&e) {
                                refusals.push(e);
                            }
                        }
                    }
                    timing(&mut phase, &mut v, 90);
                }
                18 => authorize(
                    &root,
                    &main,
                    &tree,
                    &submitted,
                    &options.owner,
                    &mut v.authorized_rows,
                    &mut denied,
                    &mut refusals,
                )?,
                19 | 36 | 40 | 42 => interrupts.as_ref().unwrap().check()?,
                20 => {
                    if state[30] == 0 {
                        refusals.extend(denied.iter().map(|d| render(68, &[d])));
                    }
                }
                21 => {
                    timing(&mut phase, &mut v, 91);
                    candidate = invoke(&root, pc, &[&tree, &main, &message])?;
                    phase = Instant::now();
                }
                22 => fs::create_dir_all(&options.cache).map_err(|e| e.to_string())?,
                23 => cache = options.cache.canonicalize().map_err(|e| e.to_string())?,
                24 => {
                    let t = tempfile::tempdir_in(&cache).map_err(|e| e.to_string())?;
                    view = t.path().join(render(59, &[]));
                    temp = Some(t);
                }
                25 => {
                    let path = common.to_string_lossy();
                    let mut scratch = vec![0; 8 + path.len()];
                    view = cache.join(text(|dst| {
                        k::lo_queue_directory(path.as_bytes(), &mut scratch, dst)
                    }));
                    result = view.join(".git").exists() as u64;
                }
                26 => result = view.exists() as u64,
                27 => {
                    invoke(&view, pc, &[&candidate])?;
                }
                28 => {
                    invoke(&view, pc, &[])?;
                }
                29 => fs::remove_dir_all(&view).map_err(|e| e.to_string())?,
                30 => fs::create_dir_all(view.parent().unwrap()).map_err(|e| e.to_string())?,
                31 => {
                    invoke(
                        &root,
                        pc,
                        &[view.to_str().ok_or_else(|| render(86, &[]))?, &candidate],
                    )?;
                }
                32 => {
                    timing(&mut phase, &mut v, 92);
                    let o = GateOptions {
                        root: view.clone(),
                        base: main.clone(),
                        cache: cache.clone(),
                        build_budget: Duration::from_secs(state[5]),
                        budget: Duration::from_secs(timeout),
                        deny: deny.take(),
                        all: false,
                        remeasure: None,
                        build_files: crate::gate::BUILD_FILES,
                    };
                    let gate = run_gate(
                        &o,
                        &submitted,
                        state[16] != 1,
                        summary(&refusals).as_deref(),
                        state[16] == 3,
                    );
                    timing(&mut phase, &mut v, 93);
                    v.budget_misses = gate.verdict.budget_misses.clone();
                    v.cost = gate.verdict.cost.clone();
                    v.gate = Some(gate);
                }
                33 => verify(v.gate.as_ref().unwrap(), &view, &tree, timeout)?,
                34 | 35 => {
                    invoke(&root, 34, &[view.to_str().unwrap()])?;
                }
                37 => lease.as_ref().unwrap().check()?,
                38 => {
                    let dir = cache.join(render(58, &[]));
                    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    record = dir.join(render(56, &[&candidate]));
                }
                39 => {
                    use std::io::Write;
                    let fields = serde_json::json!([
                        v.authorized_rows,
                        v.budget_misses,
                        v.cost,
                        v.gate,
                        std::env::consts::ARCH,
                        std::env::consts::OS,
                        denied,
                        options.owner,
                        options.owner_override,
                        main,
                        v.phase_seconds,
                        candidate,
                        submitted
                    ]);
                    let mut values = Vec::new();
                    let mut spans = vec![];
                    for field in fields.as_array().unwrap() {
                        let at = values.len();
                        serde_json::to_writer(&mut values, field).map_err(|e| e.to_string())?;
                        spans.push(((at as u64) << 32) | (values.len() - at) as u64);
                    }
                    let wall = start.elapsed().as_millis() as u64;
                    let body = text(|dst| k::lo_queue_record(&values, &spans, wall, dst));
                    let mut file = tempfile::NamedTempFile::new_in(record.parent().unwrap())
                        .map_err(|e| e.to_string())?;
                    file.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
                    file.flush().map_err(|e| e.to_string())?;
                    file.persist(&record).map_err(|e| e.to_string())?;
                    phase = Instant::now();
                }
                41 => {
                    let output = Command::new("git")
                        .current_dir(&root)
                        .args(args(pc, &[&candidate, &main])?)
                        .output()
                        .map_err(|e| render(77, &[&e.to_string()]))?;
                    if !output.status.success() {
                        result = 1;
                        return Err(render(
                            77,
                            &[trimmed(&String::from_utf8_lossy(&output.stderr), true)],
                        ));
                    }
                    timing(&mut phase, &mut v, 94);
                }
                43 => {
                    let _ = fs::remove_file(&record);
                }
                45 => refusals.push(std::mem::take(&mut error)),
                46 => {
                    let _ = temp.take().unwrap().keep();
                    v.cleanup = Some(Cleanup {
                        worktree: view.clone(),
                        reason: std::mem::take(&mut error),
                    });
                }
                47 => drop(temp.take()),
                48 => drop(lease.take()),
                49 => drop(interrupts.take()),
                _ => unreachable!("queue request {pc}"),
            }
            Ok(())
        })();
        let failed = effect.is_err();
        if let Err(e) = effect {
            error = e;
        }
        reply = [
            state[1],
            result | ((!refusals.is_empty() as u64) << 8),
            failed as u64,
            state[2],
            state[3],
            0,
        ];
        action = 1;
    }
    assert_eq!(state[12], 112);
    let row = |i: usize| u64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap());
    v.schema = row(0) as u32;
    v.passed = row(1) != 0;
    if row(4) == 0 {
        v.landed = Some(candidate);
    }
    if row(5) == 0 {
        v.qualification = Some(record.to_string_lossy().into());
    }
    if row(10) == 0 {
        v.gate_not_run = summary(&refusals);
    }
    v.failures = refusals
        .into_iter()
        .map(|reason| Finding {
            unit: render(87, &[]),
            append: None,
            command: render(80 + operation, &[&options.branch, &options.owner]),
            reason: if k::lo_queue_kind(reason.as_bytes()).unwrap() != 0 {
                reason
            } else {
                render(80, &[&reason])
            },
        })
        .collect();
    v.wall_ms = started.elapsed().as_millis() as u64;
    v
}
