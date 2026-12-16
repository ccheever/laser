// Append only to the reference timings module in an isolated test checkout.
#[test]
fn lo_replay_examples() {
    use serde_json::json;
    let mut out=Vec::new();
    for path in DATA.into_iter().chain([
        "copied/", "copied/.toml", "copied/a.toml","copied/a/b.toml", "loop/tables/units.toml",
        "loop/tables/units/x.toml","loop/tables/units/.toml","loop/tables/units/a/b.toml",
        "loop/src/hourly.rs","loop/src/hourly/artifacts.rs","loop/src/hourly/artifacts/workspaces.rs",
        "loop/src/hourly/layout.rs","loop/src/hourly/subset.rs","loop/src/hourly/replay.rs",
        "loop/src/hourly/schedule.rs",AUDIT_SOURCE,"loop/src/gate.rs","loop/src/units.rs",
        "loop/src/pieces.rs","piece-table/src/lib.rs","Cargo.toml","x/Cargo.lock","Cargo.lock/",""
    ]) {
        out.push(json!(["paths",path,is_data(path) as u8+2*unit_file(path) as u8+4*changes_replay_input(path) as u8]));
    }
    for i in [0,1,9,10,12,10000,usize::MAX]{
        out.push(json!(["early_target",i.to_string(),super::layout::early_target(i)]));
    }
    let record=|t:&Timing|json!([t.command,t.build_prepare,t.seconds.to_bits().to_string(),
                                 t.build_seconds.to_bits().to_string(),t.evidence as u8]);
    let mut samples=vec![String::new(),"\n".into(),"{}".into(),"null".into(),"[".into(),
        r#"["x",null,1,2]"#.into(),r#"["x","",1,2,"measured"]"#.into(),
        r#"{"command":"a","seconds":1,"build_seconds":2,"command":"b"}"#.into(),
        r#"{"command":"a","seconds":1,"build_seconds":2,"x":1}"#.into(),
        r#"{"command":"a","seconds":1,"build_seconds":2,"evidence":"bad"}"#.into(),
        r#"{"command":"a","seconds":1e309,"build_seconds":2}"#.into(),
        r#"{"command":"a","seconds":"1","build_seconds":2}"#.into(),
        r#"{"command":1,"seconds":1,"build_seconds":2}"#.into(),
        r#"{"command":"a","seconds":1,"build_seconds":2} x"#.into()];
    let mut seed=0x9a397129u32;
    for i in 0..48 {
        let mut s=String::new();
        for j in 0..=i%6 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut t=Timing {
                command:["ab","a","b","\n🥝é","a",""][seed as usize%6].into(),
                build_prepare:match (seed>>10)%4 {0=>Some("".into()),1=>Some("fn\"".into()),_=>None},
                seconds:[0.,-0.,-0.01,86400.,86400.1,0.0001,0.0625][i%7],
                build_seconds:if i%11==10 {86401.} else {j as f64},
                evidence:if seed&8!=0 {Evidence::Measured} else {Evidence::Apportioned},
            };
            if j!=0 {t.seconds=(seed%1024) as f64/8.;}
            s+=&serde_json::to_string(&t).unwrap();
            s+=if seed&1==0 {"\r\n"} else {"\n"};
        }
        samples.push(s);
    }
    for s in samples {
        let mut visits=0;
        let answer=Timings::parse(&s,||visits+=1)
            .map(|idx|idx.values().map(record).collect::<Vec<_>>());
        out.push(json!(["parse",s,visits,answer]));
    }
    std::fs::write(std::env::var_os("REPLAY_EXAMPLES").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();
}
