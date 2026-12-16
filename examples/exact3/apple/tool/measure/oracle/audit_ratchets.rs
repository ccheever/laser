pub fn audit(){
    let _=parse_device_limits("[hello]\nexecutable_bytes=16384\nbundle_bytes=4096").unwrap();
    println!("{} {:?}",component_step(1024),byte_debt(Some(10),true,20));
    let mut evidence=json!({"hello":{"executable_bytes":1,"bundle_bytes":1,"ledger":{(ledger::UNOWNED):1}}});
    let result=check(&mut evidence,&["hello"]).map_err(String::from);
    println!("{result:?} {evidence}");
    recording::audit();
}
