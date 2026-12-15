
#[test]
fn at_ci_probe_jobs(){
    let n=std::thread::available_parallelism().unwrap().get();
    assert_eq!(recipe_runner::job_limit().unwrap(),n.min(std::env::var("CARGO_BUILD_JOBS").unwrap().parse().unwrap()));
    assert_eq!(recipe_runner::jobs_for(4,"0").unwrap_err().to_string(),"set CARGO_BUILD_JOBS to a nonzero integer or default");
}

#[test]
fn at_ci_probe_snapshot(){
    let mut snapshot=Snapshot::default();
    snapshot.watch(&root().join("Cargo.toml")).unwrap();
    snapshot.verify().unwrap();
}

#[test]
fn at_ci_probe_walk(){
    let deps=Vec::new();
    let nodes=BTreeMap::from([("pkg",&deps)]);
    assert_eq!(catalogue_walk("pkg",&nodes).unwrap(),vec!["pkg"]);
}

#[test]
fn at_ci_probe_output() {
    let args = strings(&["  visible  "]);
    let result = run_recipe_command(&root(), Command::new("/bin/echo"), "/bin/echo", &args);
    assert_eq!(result.unwrap(), "visible");
}
