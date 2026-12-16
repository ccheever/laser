fn execute_unit(
    root: &Path,
    targets: &super::artifacts::Targets,
    unit: &Unit,
    platform: &str,
    limits: Limits,
    interrupts: &Interrupts,
    slot: &mut Loan,
) {
    let build = timings::identity((), Some(unit)).1;
    let input = u64::from(build.is_some()).to_le_bytes();
    let mut state = [0; 24];
    let mut guard: Option<Guard> = None;
    let mut phase = 0;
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
                    phase = 1;
                    let (g, o) = build_preparation(root, unit, build.unwrap(), until)?;
                    guard = Some(g);
                    result = (!o.success).into();
                    output = Some(Ok(o));
                }
                5 => {
                    let end = Instant::now() + limits.run;
                    output = Some(reading(targets, unit, |cmd, _, last| {
                        phase = 2 + u32::from(last);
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
    project_output(
        slot,
        phase,
        unit,
        output.unwrap(),
        check_bytes,
        interrupted,
        cleanup.as_deref(),
    );
}
fn project_output(
    slot: &mut Loan,
    phase: u32,
    unit: &Unit,
    output: Result<Output, String>,
    check_bytes: Option<Vec<u8>>,
    interrupted: bool,
    cleanup: Option<&str>,
) {
    let (flags, code, log) = match &output {
        Err(s) => (1, None, s.as_str()),
        Ok(o) => (
            2 * u32::from(o.timed_out) + 4 * u32::from(o.success),
            o.code,
            o.log.as_str(),
        ),
    };
    let flags = flags
        + 8 * u32::from(interrupted)
        + 16 * u32::from(code.is_some())
        + 32 * u32::from(unit.unavailable_exit.is_some())
        + 64 * u32::from(check_bytes.is_some());
    capture_output(
        slot,
        phase,
        flags,
        code.unwrap_or_default(),
        unit.unavailable_exit.unwrap_or_default(),
        log,
        check_bytes,
        cleanup,
    );
}

fn build_shared(unit: &Unit) -> bool {
    if bypass("build") {
        return true;
    }
    let mut text = vec![];
    let words: Vec<_> = unit.exclusive.iter().map(|s| put(&mut text, s)).collect();
    ffi::lo_defects_build(&words, &text).unwrap() == 1
}

#[cfg(test)]
#[test]
fn lo_adapter_contract() {
    assert_eq!(
        io_error(2, "p", "e"),
        "write defect record p: e; use a fresh --record file"
    );
    let mut unit: Unit = toml::from_str("check='true'\ngate=false\n").unwrap();
    assert!(!build_shared(&unit));
    unit.exclusive.push("build-directory".into());
    assert!(build_shared(&unit));
    let mut slot = Loan::default();
    capture_output(&mut slot, 3, 1, 0, 0, "e", None, Some("err"));
    assert_eq!(slot.payload, b"check: e; err");
    assert_eq!(slot.words[0], 3);
    capture_output(&mut slot, 3, 4, 0, 0, "", None, Some("err"));
    assert_eq!(slot.payload, b"err");
}
