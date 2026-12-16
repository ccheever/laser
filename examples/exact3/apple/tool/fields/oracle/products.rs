#[test]
fn capture_fields_products() {
    let button = {
        // BUTTON
        fixture
    };
    let slop = {
        // SLOP
        fixture
    };
    let window = {
        // WINDOW
        fixture
    };
    for case in [button,slop,window] {
        println!("VECTOR {}",json!(["product","fixture",case]));
    }
    // CASES
    let names=cases.iter().map(|c|c["name"].as_str().unwrap()).collect::<Vec<_>>();
    let notes=super::super::notes::case_names();
    let table:toml::Value=toml::from_str(include_str!("../../../awaited.toml")).unwrap();
    let mut queries:Vec<_>=table.get("failure").and_then(toml::Value::as_array).into_iter()
        .flatten().map(|v|v["case"].as_str().unwrap().to_owned()).collect();
    queries.extend([names[0].into(),"scene-clip-hit-reader".into(),format!("notes/{}",notes[0]),
                    "missing".into(),"notes/no such step".into()]);
    let mut expected=Vec::new();
    for q in &queries {
        let name=q.as_str();
        let ok= // PREDICATE
        ;
        expected.push(ok);
    }
    println!("VECTOR {}",json!(["product","awaited",names,notes,queries,expected]));
    fn check_clock(bytes:&[u8]) {
        // CLOCK
    }
    fn identity(record:&Value,seed:&str) -> Result<()> {
        // IDENTITY
        Ok(())
    }
    let old=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    for text in ["", "x _exact_clock_shown_identifiers\r\n", " _exact_clock_shown_identifiers",
                 "a _exact_clock_shown_identifiers2", "# Dead Stripped Symbols:\nx _exact_clock_shown_identifiers",
                 "a _exact_clock_shown_identifiers\n# Dead Stripped Symbols:"] {
        let ok=std::panic::catch_unwind(||check_clock(text.as_bytes())).is_ok();
        println!("VECTOR {}",json!(["product","map",text,ok]));
    }
    for seed in ["","uses-identifier-as-node"] {
        let message="first-read-identity: read 42 instead of scene node 17";
        for errors in [json!([]),json!([{"diagnostic":message}]),json!([{"diagnostic":"wrong"}]),
                       json!([{"diagnostic":message},{}]),Value::Null] {
            let record=json!({"fixtures":[{"failures":errors}]});
            let ok=std::panic::catch_unwind(||identity(&record,seed)).is_ok_and(|r|r.is_ok());
            println!("VECTOR {}",json!(["product","identity",seed,record,ok]));
        }
    }
    std::panic::set_hook(old);
}
