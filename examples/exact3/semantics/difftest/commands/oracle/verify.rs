    let mut text=Vec::new();
    let mut ends=Vec::new();
    for a in args {
        text.extend(a.as_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    let mut c=[0;8];
    let status=contract_difftest::dt_ffi::dt_cli_verify(&text,&ends,&mut c).unwrap();
    let argument=|| &args[(status>>32) as usize];
    match status as u32 {
        0=>{},
        1=>return Err(format!("verify needs a file\n{USAGE}")),
        2=>return Err(format!("unknown argument {}\n{USAGE}",argument())),
        3=>return Err("--prove needs a module name".into()),
        4=>return Err(format!("{} needs a number",argument())),
        5=>return Err(format!("{} needs an unsigned integer",argument())),
        _=>unreachable!(),
    }
    let file=PathBuf::from(&args[c[0] as usize-1]);
    let options=contract_difftest::verify::Options {
        types:c[2]&1!=0, runner_only:c[2]&2!=0,
        prove:(c[1]!=0).then(||args[c[1] as usize-1].clone()),
        walks:c[3] as usize,steps:c[4] as usize,walk_seed:(c[7]!=0).then_some(c[5]),confirm:c[6] as usize,
    };
