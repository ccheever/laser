// Appended to a scratch copy of vocab.rs. The private helpers are the
// original Rust implementations. Only this oracle serializes the inputs.
pub fn documentation() -> serde_json::Value {
    let mut concepts = Vec::new();
    for c in concepts::concepts() {
        concepts.push((c.name, c.title, c.names.join(", "), c.answer));
    }
    let mut parts = Vec::new();
    for (name, _) in card::part_calls() {
        let p = part(&name).unwrap();
        parts.push((name, p.about, p.call.unwrap(), p.props.join("\t")));
    }
    let mut positional: Vec<_> = contract_lower::vocab::tags()
        .into_iter()
        .filter_map(|(n,t)| t.positional.map(|_| n))
        .collect();
    positional.sort_unstable();
    serde_json::json!({
        "CLI_RECIPES":recipes::RECIPES, "CLI_PATTERNS":recipes::PATTERNS,
        "CLI_V_ALIASES":recipes::alias_pairs(), "CLI_V_CONCEPTS":concepts,
        "CLI_V_PARTS":parts, "CLI_V_POS":positional,
        "CLI_V_SYMBOLS":exact_kernel_style::generated::SYMBOL_ROLES,
        "CLI_V_INTRO":card::intro(),
        "CLI_V_OPS":card::help_tail(),
        "sections":card::projected()
    })
}
