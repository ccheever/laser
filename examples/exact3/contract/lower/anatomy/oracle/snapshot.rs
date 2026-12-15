fn snapshot_cases() {
    use contract_lower::anatomy::slot::{SlotChains, check_slots};
    let data = serde_json::json!([
        {"library":false,"name":"Ignored","chain":[{"rows":[["hidden","true"]]}]},
        {"library":true,"name":"One","chain":[{"tag":"column","rows":[["hidden"," true "]],"tokens":["alias","alias"]}]},
        {"library":true,"name":"Two","chain":[{"tag":"row","rows":[["width","0px"],["bogus",null]],"tokens":["base"]}]},
        {"library":true,"name":"Three","chain":[{"tag":"input","rows":[["inert","true"]]}]},
        {"library":"true","name":"Skipped"}
    ]);
    let chains = SlotChains::from_ir(&data);
    let mut fold = graph();
    let mut t = fold.tokens[0].clone();
    t.name = "alias".into();
    t.names = vec!["mid".into()];
    t.bases.clear();
    fold.tokens = vec![t.clone()];
    t.name = "mid".into();
    t.names = vec!["alias".into()];
    t.bases = vec!["base".into()];
    fold.tokens.push(t);
    let names = ["true", "alias", "mid", "base", "0px", "bogus"];
    for mask in 0..64 {
        let touched: Vec<_> = names
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, n)| *n)
            .collect();
        let got = check_slots(&fold, None, &chains, &touched);
        let expected: Vec<_> = got
            .iter()
            .map(|e| {
                ["One", "Two", "Three"]
                    .iter()
                    .position(|n| e.message.contains(&format!("in `{n}`")))
                    .unwrap()
            })
            .collect();
        println!("snapshot\t{mask}\t{expected:?}");
    }
}
