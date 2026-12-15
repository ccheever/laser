// The input of each predicate is a compiled plan. Preserve all bindings,
// node membership, theme names and values before the Rust filters run.
fn observe_dials(plan: &Plan, line: impl Fn(usize) -> usize) {
    use std::io::Write;
    let bindings = plan
        .bindings
        .iter()
        .map(|b| (b.kind as u8, b.id))
        .collect::<Vec<_>>();
    let mut nodes = Vec::new();
    for (site, n) in plan.nodes.iter().enumerate() {
        for id in n.bindings.iter() {
            let b = plan.binding(id);
            nodes.push((site, b.kind as u8, b.id, line(site)));
        }
    }
    let theme = plan
        .theme
        .iter()
        .map(|t| (plan.str(t.name), plan.str(t.value)))
        .collect::<Vec<_>>();
    let props = [
        StyleId::TextColor,
        StyleId::BorderRadiusTopLeft,
        StyleId::BorderRadiusTopRight,
        StyleId::BorderRadiusBottomLeft,
        StyleId::BorderRadiusBottomRight,
    ];
    let declarations = plan
        .bindings
        .iter()
        .filter(|b| b.kind == BindingKind::Style && props.iter().any(|id| *id as u16 == b.id))
        .count();
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::path::Path::new(&std::env::var("TMPDIR").unwrap()).join("dials.jsonl"))
        .unwrap();
    writeln!(
        out,
        "{}",
        serde_json::json!([
            bindings,
            nodes,
            theme,
            rows(plan),
            declarations,
            no_declarations(plan),
            authored_declarations(plan)
        ])
    )
    .unwrap();
}

#[test]
fn harvest_styles_vectors_dials() {
    starter_inherits_without_declarations_and_authored_dials_restore_them();
    seeded_inherited_accent_literal_roundness_zero_and_ignored_authorship_are_refused();
}
