fn execute_unit(
    root: &Path,
    targets: &super::artifacts::Targets,
    unit: &Unit,
    platform: &str,
    limits: Limits,
    interrupts: &Interrupts,
) -> UnitRun {
    let build = timings::identity((), Some(unit)).1;
    let input = u64::from(build.is_some()).to_le_bytes();
    let mut state = [0; 24];
    let mut guard: Option<Guard> = None;
    let mut phase = "requirements";
    let mut check_bytes = None;
    let mut cleanup = None;
    let mut output = None;
    let mut interrupted = false;
    let until = Instant::now() + limits.prepare;
    let mut op = step(2, &input, &mut state, 0, 0, 0);
    while op != 0 {
        let mut result = 0;
        let effect: Result<(), String> = (|| {
            match state[4] {
                1 | 3 => interrupts.check()?,
                2 => {
                    if let Some(reason) = unit.missing_requirements(|cmd| {
                        run_unless(
                            shell_command(root, cmd),
                            || Instant::now() >= until,
                            || interrupts.check().err(),
                            true,
                        )
                    })? {
                        return Err(reason);
                    }
                }
                4 => {
                    phase = "build preparation";
                    let (g, o) = build_preparation(root, unit, build.unwrap(), until)?;
                    guard = Some(g);
                    result = (!o.success).into();
                    output = Some(Ok(o));
                }
                5 => {
                    let end = Instant::now() + limits.run;
                    output = Some(reading(targets, unit, |cmd, _, last| {
                        phase = if last { "check" } else { "preparation" };
                        let mut command = match &guard {
                            Some(g) => g.shell_command(cmd),
                            None => shell_command(root, cmd),
                        };
                        command.env(literal(3), platform);
                        observed(
                            command,
                            end,
                            || interrupts.check().err(),
                            |bytes| {
                                check_bytes = last.then(|| bytes.to_vec());
                            },
                        )
                    }));
                }
                6 => guard.take().unwrap().finish()?,
                7 => {
                    if let Some(dir) = std::env::var_os(crate::process::HOURLY_CHILD_GROUPS) {
                        crate::process::reap_child_groups(Path::new(&dir))?;
                    }
                }
                8 => interrupted = interrupts.check().is_err(),
                _ => unreachable!(),
            }
            Ok(())
        })();
        let failed = effect.is_err();
        if let Err(e) = effect {
            if state[4] >= 6 {
                cleanup = Some(e)
            } else {
                output = Some(Err(e))
            }
        }
        op = step(2, &input, &mut state, result, failed.into(), 0);
    }
    let mut run = classify_run(phase, unit, output.unwrap(), check_bytes, interrupted);
    if let Some(error) = cleanup {
        run.interrupted = true;
        run.unavailable = None;
        run.failure = Some(cleanup_reason(run.failure.as_deref(), &error));
    }
    run
}

fn build_shared(unit: &Unit) -> bool {
    if bypass("build") {
        return true;
    }
    let mut text = vec![];
    let words: Vec<_> = unit.exclusive.iter().map(|s| put(&mut text, s)).collect();
    ffi::lo_defects_build(&words, &text).unwrap() == 1
}

fn cleanup_reason(prior: Option<&str>, error: &str) -> String {
    if bypass("cleanup") {
        return String::new();
    }
    written(|dst| {
        ffi::lo_defects_cleanup(
            prior.unwrap_or("").as_bytes(),
            error.as_bytes(),
            prior.is_some(),
            dst,
        )
        .unwrap()
    })
}
#[cfg(test)]
#[test]
fn lo_adapter_contract() {
    let mut unit: Unit = toml::from_str("check='true'\ngate=false\n").unwrap();
    assert!(!build_shared(&unit));
    unit.exclusive.push("build-directory".into());
    assert!(build_shared(&unit));
    assert_eq!(cleanup_reason(None, "err"), "err");
    assert_eq!(cleanup_reason(Some("e"), "err"), "e; err");
}
