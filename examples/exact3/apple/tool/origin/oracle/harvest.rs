#[test]
fn harvest_origin_vectors() {
    use serde_json::json;
    let mut rows = Vec::new();
    let app = root().join("contract/tests/fixtures/account");
    let (_, candidate) = origin::compile_for_build(
        &app.join("app.contract"), origin::Target::Standalone(&app, false), false,
        |errors| contract::format_compile_errors(&errors).into()).unwrap();
    for account in [false,true] {
        let origin = candidate.as_ref().filter(|_| account);
        assert_eq!(origin.is_some(),account);
        for enabled in [false,true] {
            rows.push(json!(["transport", enabled, account, account_origin::transport(enabled, origin)]));
        }
    }
    fs::write(std::env::var_os("ORIGIN_VECTORS").unwrap(), serde_json::to_vec(&rows).unwrap()).unwrap();
}
