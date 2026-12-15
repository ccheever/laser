
#[test]
fn at_ci_probe_jobs(){
    let n=std::thread::available_parallelism().unwrap().get();
    assert_eq!(recipe_runner::job_limit().unwrap(),n.min(std::env::var("CARGO_BUILD_JOBS").unwrap().parse().unwrap()));
    assert_eq!(recipe_runner::jobs_for(4,"0").unwrap_err().to_string(),"set CARGO_BUILD_JOBS to a nonzero integer or default");
}

#[test]
fn at_ci_probe_snapshot(){
    let mut snapshot=Snapshot::default();
    let manifest=root().join("Cargo.toml");
    snapshot.watch(&manifest).unwrap();
    snapshot.watch(&root().join("./Cargo.toml")).unwrap();
    snapshot.watch(&root().join(".at_ci_absent_probe")).unwrap();
    assert_eq!(snapshot.watched(),2);
    assert!(snapshot.present().eq([manifest.as_path()]));
    snapshot.verify().unwrap();
}

#[test]
fn at_ci_probe_walk(){
    let edge=|pkg:&str,kind:&str| Dependency{name:pkg.into(),pkg:pkg.into(),
        dep_kinds:vec![Kind{kind:Some(kind.into()),target:None}]};
    let node=|id:&str,deps|Node{id:id.into(),deps,features:vec![]};
    let rows=[node("pkg", vec![edge("missing","dev"), edge("b","normal"), edge("a","build")]),
              node("a",vec![edge("pkg","normal")]), node("b",vec![])];
    let graph=CatalogueGraph::new(&rows);
    assert_eq!(graph.walk("pkg").unwrap(),vec!["pkg","a","b"]);
    assert!(graph.walk("absent").is_err());
}

#[test]
fn at_ci_probe_output() {
    let args = strings(&["  visible  "]);
    let result = run_recipe_command(&root(), Command::new("/bin/echo"), "/bin/echo", &args);
    assert_eq!(result.unwrap(), "visible");
}
