// The original simulator helpers selected by fixtures.py have no device or socket effects.
mod simulator_inputs {
    use super::*;
    use exact_delivery::encode_hex;
    include!("sim.inc");
}
mod sign_in_inputs {
    use super::*;
    use exact_apple_tool::ledger;
    include!("sign.inc");
}

fn more() {
    let row = r#"{"reason":"compiler-artifact","profile":"extra","target":{"name":"exact_apple_delivery","kind":"lib"},"other":{"name":"wrong"},"filenames":["a.a"]}"#;
    catalogue::REPLY.with(|s| s.replace(row.to_owned()));
    let archive = delivery::target_archive("ios-simulator").unwrap();
    let config = simulator_inputs::config();
    let mut assets = vec![];
    for plan in [
        simulator_inputs::plan("Hello sequence 2"),
        simulator_inputs::plan("Hello sequence 1"),
        b"a plan that does not decode".to_vec(),
        simulator_inputs::plan("Hello forged"),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let exls = exact_loader::exls::encode_for_plan(&plan);
        delivery::record(temp.path(), Some(b"{}"), "hello.plan", &plan, None, exls.as_deref()).unwrap();
        let answer = fs::read(temp.path().join("delivery-assets.json")).unwrap();
        assets.push(json!([true,"hello.plan",plan,null,exls,answer]));
    }
    println!("{}", json!({
        "archives":[["delivery",row,archive]],"recipes":[],
        "maps":sign_in_inputs::maps(),"assets":assets,
        "build":{"configs":[config],"errors":[],"stages":[]}
    }));
}
