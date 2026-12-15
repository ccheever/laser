// The two declaration cases take a compiled Plan, unlike the binding
// writers. The fixture helpers and case bodies are extracted by stage.py.
fn capture_types(plan: &exact_plan::Plan, exports: Option<&[String]>, mode: u32, answer: &str) {
    let p = super::fe_view::view(plan, &[], exports, |body| plan.read_code(body).0);
    let file = std::path::PathBuf::from(std::env::var_os("FE_CAPTURE").unwrap());
    std::fs::write(
        file.join(format!("types-{mode}.json")),
        serde_json::to_vec(&("forma_gen", mode, p, 1, answer)).unwrap(),
    )
    .unwrap();
}

#[test]
fn capture_fe_types() {
    the_types_carry_a_colour_token_union();
    contract_types_follows_exports();
}
