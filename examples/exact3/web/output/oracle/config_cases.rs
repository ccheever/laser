fn config_cases() {
    for flags in 0..4 {
        let mut cfg=exact_delivery::DeliveryBootstrap {
            domain:"d".into(),channel:"c".into(),origin:"o".into(),root_version:u64::MAX,
            root_text:"x\n\"".into(),targets_seq_floor:1,time_floor:2,target:"t".into(),
            runtime_abi:3,plan_format:4,schema_version:5,
            grants:["g".to_owned(),"h".to_owned()].into(),
            linked_capabilities:["l".to_owned()].into(),min_schema_version:None,embedded_bundle_id:None,
        };
        if flags&1!=0 { cfg.min_schema_version=Some(6); }
        if flags&2!=0 { cfg.embedded_bundle_id=Some("b".into()); }
        println!("config {flags} {}",hex(&serde_json::to_vec(&cfg).unwrap()));
    }
}
