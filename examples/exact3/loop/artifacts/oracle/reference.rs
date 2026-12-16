// Scalar projection of the binding-contract fixtures. This module lives
// in the stock build. No generated binding participates in these answers.
fn binding_answers(dir:&Path) {
    let unit:crate::units::Unit=toml::from_str("check = 'cargo test'\ngate = false\n").unwrap();
    let policy=undeclared(&unit) as u32+2*shared_writer(&unit) as u32+4*guard_declared(&unit) as u32;
    let command="cargo test";
    let key=Plan::key(command,None).unwrap();
    let shell="env A=x true";
    let steps=steps(shell).unwrap();
    let used=steps.iter().map(|s|3+s.words.len()+s.assignments.len()).sum::<usize>();
    let len=shlex::split(shell).unwrap().iter().map(String::len).sum::<usize>();
    let mut output=Output{success:true,..Default::default()};
    let line="cargo test --lib";
    refuse_empty_tests(line,&mut output,true,&Targets::default());
    let evidence=needs_test_evidence(line) as u32+2*output.success as u32;
    let name="-pabc";
    let selected=option_values(&[name],"--package","-p")[0];
    let option=((name.len()-selected.len())<<32)|selected.len();
    let build="cargo build --offline";
    let cargo=parse(build).unwrap();
    let mut command_line=Command::new("cargo");
    {
        let command=&mut command_line;
// ARGV
    }
    let size=command_line.get_args().map(|a|4+a.len()).sum::<usize>();
    let flags=(Guard::is_private_workspace_build(build) as usize)*32;
    let metadata=selection(r#"{"packages":[]}"#,&cargo).unwrap();
    let invalid=serde_json::from_slice::<serde_json::Value>(&[]).unwrap_err().to_string();
    let docs="{}\npassed".lines().filter(|s|!s.starts_with('{')).map(|s|1+s.len()).sum::<usize>();
    let side=workspace_directory(Path::new("side"));
    let relative=relative_manifest("a/../Cargo.toml").unwrap();
    let resources=["cache:carrier"];
    let binary=products("{}","",&cargo).unwrap();
    let path=paths::reference_answer("target/debug/x");
    let named=vec!["le?*@1"];
    let excluded:Vec<&str>=vec![];
    let defaults="workspace_default_members";
    let metadata_value=serde_json::json!({"workspace_default_members":[]});
    let p=serde_json::json!({"id":"id","name":"leaf"});
    let package={
        let metadata=metadata_value;
// PACKAGE
        selected(&p)
    };
    // A few controls concern only transport, for example a spawn request
    // (12), an empty catalog, and a refused attempt to extend idle state.
    let values=serde_json::json!({
        "environment":environment::length(),"candidates":0,"assign":true,"extend":false,
        "paths":path,"private_targets":2,"package":package as u32,
        "metadata":metadata,"diagnostic":invalid.len(),"products":binary.0,
        "count":libtest_count("running 7 tests"),"relative":relative.as_os_str().len(),
        "directory":side.len(),"steps":(used<<32)|len,
        "chain":chained_bun_steps("bun test a && bun test b").unwrap().len(),
        "evidence":evidence,"refusal":output.log.len(),"publish":output.log.len(),
        "option":option,"parse":parse(command).is_some() as u32,"policy":policy,
        "key":key.len(),"plan":(flags<<32)|size,"cache":4*(resources.contains(&"cache:carrier") as u32),
        "identify":(Path::new("side")!=Path::new("")) as u32,
        "step":12,"script":format!("guard_root=$(pwd -P) || exit 125\n{PRIVATE_CARGO}\nenforce_private \"$@\"\nexec cargo \"$@\"").len(),
        "counts":true,"documentation":docs,"accumulate":1
    });
    std::fs::write(dir.join("binding_answers.json"),values.to_string()).unwrap();
}
