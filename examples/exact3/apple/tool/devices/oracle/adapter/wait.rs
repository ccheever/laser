#[cfg(test)]
fn wait_for_simctl(
    child: &mut Child,
    stage: &str,
    limit: Duration,
) -> Result<std::process::ExitStatus> {
    wait_command(child, stage, limit, &mut [0; 27])
}

fn wait_command(
    child: &mut Child,
    stage: &str,
    limit: Duration,
    job: &mut [u64; 27],
) -> Result<std::process::ExitStatus> {
    let start = Instant::now();
    assert!(device_ffi::at_devices_spawn(
        job,
        1,
        0,
        limit.as_nanos().try_into().unwrap(),
        &[0, 1, 2, 3]
    )
    .unwrap());
    let mut done = Vec::new();
    let mut errors = [String::new(), String::new(), String::new()];
    let mut exited = None;
    loop {
        let now = start.elapsed().as_nanos().try_into().unwrap();
        assert_eq!(device_ffi::at_simctl_wait(job, &done, now).unwrap(), 0);
        if job[8] != 0 {
            let code = exited
                .as_ref()
                .and_then(std::process::ExitStatus::code)
                .unwrap_or(-1);
            let phase = device_ffi::at_devices_capture(job, 1, code, 0).unwrap();
            assert_eq!(phase, if job[4] == 0 { 2 } else { 0 });
            return match job[4] {
                0 => Ok(exited.unwrap()),
                1 => Err(Failure::environment(message(
                    1,
                    &[stage, &format!("{limit:?}")],
                ))),
                code @ 2..=4 => {
                    Err(message(code as u32, &[stage, &errors[code as usize - 2]]).into())
                }
                _ => Err("cancelled".into()),
            };
        }
        done.clear();
        done.extend_from_slice(&job[9..13]);
        done.resize(8, 0);
        let result = match (job[3], job[16]) {
            (22, 1) => child.try_wait().map(|status| {
                done[4] = status.is_some().into();
                exited = status;
            }),
            (25, 2) => Ok(std::thread::sleep(Duration::from_nanos(job[15]))),
            (23, 3) => child.kill(),
            (22, 4) => child.wait().map(drop),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            done[4] = (e.kind() == std::io::ErrorKind::InvalidInput).into();
            done[5] = 1;
            errors[match job[16] {
                1 => 0,
                3 => 1,
                _ => 2,
            }] = e.to_string();
        }
    }
}
