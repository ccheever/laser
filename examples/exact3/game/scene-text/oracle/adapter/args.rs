    let Some(total) = args.iter().try_fold(0usize, |n,arg| n.checked_add(arg.len())) else {
        eprintln!("{USAGE}");
        return 2;
    };
    let (Ok(bytes), Ok(_)) = (u32::try_from(total), u32::try_from(args.len())) else {
        eprintln!("{USAGE}");
        return 2;
    };
    if args.len()==1 && st_k::st_args(args[0].as_bytes(),&[bytes],true,&mut [0;7]).unwrap()==1{
