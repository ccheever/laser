    let argv: Vec<u8> = args.iter().flat_map(|arg| arg.bytes().chain([0])).collect();
    let mut job = [0; 10];
    let action = k_dispatch::cli_main(&argv, &mut job).unwrap();
    assert!(action >= 0);
    if action != 0 {
        let mut buf = vec![0; 4096];
        let n = k_usage::cli_command_usage(job[8], action as u32, &mut buf).unwrap();
        assert!(n >= 0);
        let message = std::str::from_utf8(&buf[..n as usize]).unwrap();
        if action == 1 || action == 3 {
            print!("{message}");
        } else {
            eprint!("{message}");
        }
        return ExitCode::from(if action == 1 {0} else {2});
    }
    match job[8] {
