fn wait_for_simctl(
    child: &mut Child,
    stage: &str,
    limit: Duration,
) -> Result<std::process::ExitStatus> {
    let start = Instant::now();
    let mut job = [0u64; 18];
    job[0] = 1;
    job[12] = child.id().into();
    job[17] = limit.as_nanos().try_into().unwrap();
    let mut done = Vec::new();
    let mut errors = [String::new(), String::new(), String::new()];
    let mut exited = None;
    loop {
        let now = start.elapsed().as_nanos().try_into().unwrap();
        assert_eq!(device_ffi::at_simctl_wait(&mut job, &done, now).unwrap(), 0);
        if job[8] != 0 {
            return match job[4] {
                0 => Ok(exited.unwrap()),
                1 => Err(Failure::environment(format!(
                    "simctl {stage} exceeded its {limit:?} deadline; inspect CoreSimulator"
                ))),
                2 => Err(format!("inspect simctl {stage}: {}", errors[0]).into()),
                3 => Err(format!("stop stalled simctl {stage}: {}", errors[1]).into()),
                4 => Err(format!("reap simctl {stage}: {}", errors[2]).into()),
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
