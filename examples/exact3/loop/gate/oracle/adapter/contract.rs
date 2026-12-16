#[test]
fn lo_gate_contract() {
    assert_eq!(build_command("cargo test --doc").as_deref(),Some("cargo test --no-run"));
    assert!(prepare_part_only_builds("env A=1 cargo build"));
    let mut unit=Unit::default();
    unit.check="true".into();
    assert_eq!(text(&unit),"true");
    assert_eq!(discovery_allowance(Duration::ZERO), Duration::from_secs(30));
    unit.budget_ms=Some(4);
    let mut queue=lo_order(&[&unit]);
    assert_eq!(lo_pending(&mut queue,1,0),1);
    let miss=BudgetMiss{unit:"row".into(), observed_ms:4, measured_ms:1, budget_ms:1,
        deps_files:0,confirmation:None};
    assert!(miss.stale_declaration());
    let mut report=GateReport::default();
    report.verdict.failures.push(finding(&unit,"interrupted: stop".into()));
    assert_eq!(report.interruption(),Some("interrupted: stop"));
    assert_eq!(relative_diagnostic("/tmp/name",&()),"<path>");
    assert_eq!(lo_abi::lo_gate_reason(b"x",b"machine-limit:",false).unwrap(),1);
    assert!(lo_abi::lo_gate_passed(false,false,false,false,false,false).unwrap());
    assert!(lo_abi::lo_gate_save(false,false,false).unwrap());
    assert!(lo_abi::lo_gate_qualify(true,false,false,true,false,false).unwrap());
    assert!(lo_abi::lo_gate_keep(b"gate-x.json").unwrap());
    let mut files=[0;24];
    for i in 0..8 {files[i*3]=7-i as u64;}
    assert_eq!(lo_removals(b"",&files),vec![7]);
    let mut other=Unit::default();
    other.id="absent".into();
    assert_eq!(lo_unreported(&report.verdict,&[&unit,&other]),vec![1]);
    assert_eq!(lo_abi::lo_gate_receipt(true,true,false,true).unwrap(),1);
    assert!(lo_abi::lo_gate_load(4,3).unwrap());
    let mut cost=[0;7];
    assert_eq!(lo_abi::lo_gate_debit(&mut cost,10,8,1f64.to_bits(),false,true,true,false,false,true).unwrap(),5);
    assert_eq!(cost,[0.01f64.to_bits(),2,0,8,10,0,1]);
    assert_eq!(lo_abi::lo_gate_judge(1,120001,1,1,false,false,false,false,false).unwrap(),2305);
    let mut message=[0;64];
    let n=lo_abi::lo_gate_message(4,false,false,0,0,0,0,0,0,0,0,b"",b"",b"",&mut message).unwrap();
    assert_eq!(&message[..n as usize],b"unit-failed: command exited nonzero:");
    let root=tempfile::tempdir().unwrap();
    let (lease,live)=private_index(root.path(),Instant::now()+Duration::from_secs(1)).unwrap();
    drop(live);
    drop(lease);
    let deps=root.path().join("debug/deps");
    fs::create_dir_all(&deps).unwrap();
    fs::write(deps.join("one"),b"").unwrap();
    assert_eq!(deps_files(root.path(),1,Instant::now()).unwrap(),1);
}
