#[test]
fn web_data_oracle() {
    let mut lines = Vec::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture/data/app.contract");
    let mut plans = vec![contract::compile_path(&fixture).unwrap()];
    for src in include_str!("cases.txt").split("\n---\n") {
        plans.push(contract::compile(src).unwrap_or_else(|e| panic!("{src}: {e}")));
    }
    for plan in &plans {
        let bytes: String = plan.code.iter().map(|b|format!("{b:02x}")).collect();
        let rows = entry_rows(plan);
        let known = match Entry::new(plan) {
            Ok(entry) => serde_json::json!([0,entry.known,entry.names]),
            Err(e) => {
                let tag = if e.id=="web.rust-bake-plan" {1}
                    else if e.detail.starts_with("Arguments") {2}
                    else if e.detail.starts_with("The source") {3}
                    else if e.detail.starts_with("An app mutation") {4}
                    else {panic!("{e:?}")};
                serde_json::json!([tag,[],e])
            }
        };
        let reads: Vec<_> = resource_steps(plan).unwrap().iter()
            .flat_map(|s|[s.pc as u32,s.op as u32,s.args[0] as u32]).collect();
        lines.push(serde_json::json!([bytes,rows,known,reads]).to_string());
    }
    std::fs::write(std::env::var("WEB_OUTPUT").unwrap(), lines.join("\n")+"\n").unwrap();
}
