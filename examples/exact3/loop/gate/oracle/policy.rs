#[test]
fn lo_gate_policy() {
    let mut rows = Vec::new();
    for secs in [0,29,30,31,299,300,301,u64::MAX] {
        for ns in [0,1,999999999] {
            let d = Duration::new(secs,ns);
            rows.push(serde_json::json!(["discovery",secs,ns,discovery_allowance(d).as_nanos() as u64]));
        }
    }
    for reason in ["", "interrupted", "interrupted:", "interrupted: detail", "xinterrupted:"] {
        let mut r = GateReport::default();
        r.verdict.failures.push(Finding { unit:String::new(),command:String::new(),reason:reason.into(),append:None });
        rows.push(serde_json::json!(["interrupted",reason,r.interruption().is_some()]));
    }
    rows.push(serde_json::json!(["build_files",BUILD_FILES]));
    for limit in [0,1,2,3,usize::MAX] {
        for count in [0,1,2,3] {
            let dir=tempfile::tempdir().unwrap();
            let deps=dir.path().join("debug/deps");
            fs::create_dir_all(&deps).unwrap();
            for i in 0..count {
                fs::write(deps.join(i.to_string()),b"x").unwrap();
            }
            let mut callbacks=0;
            let max=deps_files_with(dir.path(),limit,Instant::now()+Duration::from_secs(5),|_|callbacks+=1).unwrap();
            rows.push(serde_json::json!(["deps",limit,count,max,callbacks,deps.exists()]));
        }
    }
    let fixture = include_str!("tests/budgets.rs");
    let busy = fixture.split("for (cpu, wall, success, passes) in [").nth(1).unwrap();
    let mut cases=Vec::new();
    for line in busy.split("] {").next().unwrap().trim().lines() {
        let mut fields = line.trim().trim_start_matches('(').split(", ");
        cases.push((fields.next().unwrap().parse::<u64>().unwrap(),
                    fields.next().unwrap().parse::<u64>().unwrap(),
                    fields.next().unwrap().parse::<bool>().unwrap()));
    }
    cases.extend([(200,200,true),(0,0,true),(5000,120000,true),(5001,1,true),(5125,0,true)]);
    for (cpu,wall,success) in cases {
        let repo=crate::tests::Repo::new();
        repo.write_units("---\ncheck = 'true # measured'\ngate = true\npackage = \"leaf\"\nbudget_ms = 200\n");
        repo.commit();
        repo.write("leaf/edit.txt","changed\n");
        let mut opts=repo.options();
        opts.budget=Duration::from_secs(300);
        let mut calls=0;
        let v=gate_with(&opts,|_,_,_| {
            calls+=1;
            Ok(Output{success,elapsed_ms:wall,cpu_ms:cpu,..Output::default()})
        });
        let time=&v.unit_times[0];
        let class = match v.failures.first().map(|f| f.reason.as_str()) {
            None=>0,
            Some(s) if s.starts_with("unit-failed:")=>4,
            Some(s) if s.contains("both readings exceed")=>5,
            Some(s) if s.contains("120000 ms wall")=>1,
            other=>panic!("{other:?}"),
        };
        rows.push(serde_json::json!(["busy",cpu,wall,success,calls,class,
            v.budget_misses.len(),v.passed,time.test_seconds.to_bits(),
            time.estimated_waiting_ms,time.measured_ms,repo.receipts()]));
    }
    fs::write(std::env::var("LO_GATE_POLICY").unwrap(),serde_json::to_string_pretty(&rows).unwrap()+"\n").unwrap();
}
