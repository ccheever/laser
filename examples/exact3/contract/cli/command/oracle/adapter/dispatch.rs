    let argv: Vec<u8> = args.iter().flat_map(|arg| arg.bytes().chain([0])).collect();
    let mut job = [0; 10];
    let action = k_dispatch::cli_main(&argv, &mut job).unwrap();
    assert!(action >= 0);
    if action != 0 {
        let mut buf = vec![0; 4096];
        let n = k_usage::cli_command_usage(job[8], action as u32, &mut buf).unwrap();
        assert!(n >= 0);
        let message = std::str::from_utf8(&buf[..n as usize]).unwrap();
        if job[0] == 1 {
            print!("{message}");
        } else {
            eprint!("{message}");
        }
        return ExitCode::from(job[1] as u8);
    }
    let tail = std::str::from_utf8(&argv[job[9] as usize..]).unwrap();
    let get = |slot: usize| (job[slot] != u32::MAX).then(||
        tail[job[slot] as usize..].split_once('\0').unwrap().0);
    let flags = job[2];
    match job[8] {
