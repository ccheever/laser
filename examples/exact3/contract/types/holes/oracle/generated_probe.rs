pub(crate) fn generated_probe(
    file: &File,
    types: &Types,
    key: &str,
    seed: u64,
) -> (String, String) {
    let mut holes = Default::default();
    let w = HoleWalker {
        file,
        types,
        holes: &mut holes,
    };
    let event = [
        "checked", "disabled", "input", "drag", "label", "style", key,
    ][(seed % 7) as usize];
    let attr = w.attr_expected("button", event).describe();
    let o = OutcomeSubject {
        name: key.into(),
        is_mutation: seed & 1 != 0,
        gate: None,
    };
    let p = MatchPattern::Variant {
        variant: ["Ok", "Failed", "Pending", key][((seed >> 3) % 4) as usize].into(),
        qualifier: None,
        bindings: vec![key.into()],
    };
    let s = w.bind_match_arm_scope(&Scope::default(), Some(&Ty::Number), Some(&o), &p);
    (
        attr,
        s.lookup(key)
            .map(|(_, t)| t.to_string())
            .unwrap_or_default(),
    )
}
