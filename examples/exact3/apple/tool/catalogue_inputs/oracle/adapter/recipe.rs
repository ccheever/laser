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
    let result=command.current_dir(workspace).args(args).output();
    let (accepted,detail,stdout,stderr)=match &result {
        Err(e)=>(false,e.to_string(),&[][..],&[][..]),
        Ok(o)=>(o.status.success(),o.status.to_string(),o.stdout.as_slice(),o.stderr.as_slice()),
    };
    let argv=args.join("\0");
    let mut kind=[0];
    let message=ci::write(|dst|ci::at_catalogue_completion(result.is_ok(),accepted,
        program.as_bytes(),argv.as_bytes(),detail.as_bytes(),stdout,stderr,&mut kind,dst));
    match kind[0] {
        1=>Ok(result.unwrap()),
        2=>Err(Failure::environment(message)),
        3=>Err(Failure::Internal(message)),
        _=>panic!("missing command completion"),
    }
}
