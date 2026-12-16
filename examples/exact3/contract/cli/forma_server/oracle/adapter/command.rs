    let mut ids = [0; 2];
    let packed = packet(0,0,&args.iter().map(String::as_str).collect::<Vec<_>>());
    let tag=crate::fs_ffi::cli_forma_run(&packed,&mut ids).unwrap();
    match tag {
        1|2 => {
            println!("{USAGE}");
            return ExitCode::from(if tag==1 {0} else {2});
        }
        3=>{eprintln!("{USAGE}");return ExitCode::from(2);}
        4=>{eprintln!("usage: contract forma serve --stdio <app dir>");return ExitCode::from(2);}
        5=>return crate::forma_serve::run(PathBuf::from(&args[ids[0] as usize])),
        6=>return crate::forma_import::plan_alone(&args[1..]),
        7=>return crate::forma_import_css::run(&args[2..]),
        8=>return crate::forma_import::run(&args[1..]),
        9=>return crate::forma_gen::run(&args[1..]),
        10=>return crate::forma_export::run(&args[1..]),
        11..=14=>{},
        _=>panic!("invalid command packet"),
    }
    let input=args[ids[0] as usize].clone();
    let option=args.get(ids[1] as usize);
