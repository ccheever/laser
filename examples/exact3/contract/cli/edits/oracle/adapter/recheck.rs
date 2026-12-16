pub fn check_and_fix_path(path:&Path)->Result<(CheckReport,usize),String>{
    let mut state=[0;2];
    loop {
        let report=check_path(path);
        if cli_k::machine::cli_check_and_fix_path(0,report.ok,0,&mut state).unwrap()==1{
            let n=apply_machine_fixes(&report)?;
            if cli_k::machine::cli_check_and_fix_path(1,false,n as u64,&mut state).unwrap()==2{
                continue;
            }
        }
        return Ok((report,state[1].try_into().unwrap()));
    }
}
