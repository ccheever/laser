pub(super) fn target(simulator:bool)->&'static str {
    match ci::write(|dst|ci::at_catalogue_target(simulator,dst)).as_str(){
        "aarch64-apple-ios"=>"aarch64-apple-ios",
        "aarch64-apple-ios-sim"=>"aarch64-apple-ios-sim",
        _=>panic!("unknown target"),
    }
}

pub(super) fn declared_build_environment(name:&str)->bool{
    ci::at_catalogue_declared(name.as_bytes()).unwrap()
}

pub(super) fn run_recipe_command(workspace:&Path, command:std::process::Command, program:&str, args:&[String])->Result<String>{
    let output=run_recipe_output(workspace,command,program,args)?;
    Ok(ci::write(|dst|ci::at_catalogue_output(&output.stdout,dst)))
}

fn run_recipe_output(workspace:&Path,mut command:std::process::Command,program:&str,args:&[String])->Result<std::process::Output>{
    let message=|kind,detail:&str,stdout:&[u8],stderr:&[u8]|{
        let argv=args.join("\0");
        ci::write(|dst|ci::at_catalogue_command(kind,program.as_bytes(),argv.as_bytes(),detail.as_bytes(),stdout,stderr,dst))
    };
    match command.current_dir(workspace).args(args).output(){
        Err(e)=>Err(Failure::environment(message(1,&e.to_string(),&[],&[]))),
        Ok(output) if !output.status.success()=>Err(Failure::Internal(message(2,&output.status.to_string(),&output.stdout,&output.stderr))),
        Ok(output)=>Ok(output),
    }
}
