fn dt_trials(route:u32,args:&[String])->Result<(u64,usize,usize,Vec<PathBuf>),String>{
    let mut job=[0u64;5];
    let mut dirs=Vec::new();
    let call=|op,arg:&[u8],job:&mut [u64]| {
        contract_difftest::dt_ffi::dt_cli_trial(route,op,arg,usize::BITS==32,job).unwrap()
    };
    assert_eq!(call(0,&[],&mut job),0);
    for a in args {
        match call(1,a.as_bytes(),&mut job) {
            0=>{},
            1=>dirs.push(PathBuf::from(a)),
            2=>return Err(format!("unknown argument {a}\n{USAGE}")),
            code=>{
                let option=["","--seed","--count","--batch"][job[3] as usize];
                let error=match code {
                    4=>"cannot parse integer from empty string",
                    5=>"invalid digit found in string",
                    6=>"number too large to fit in target type",
                    _=>unreachable!(),
                };
                return Err(format!("{option}: {error}"));
            }
        }
    }
    match call(2,&[],&mut job) {
        0=>{},
        3=>{
            let option=["","--seed","--count","--batch"][job[3] as usize];
            return Err(format!("{option} needs a value"));
        }
        7=>dirs.push(leanrun::project().join("corpus")),
        _=>unreachable!(),
    }
    Ok((job[0],job[1] as usize,job[2] as usize,dirs))
}
