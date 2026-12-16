// Supply binding facts from the stock plan and its linked style parser.
// Keep per-alternative observations separate from the three fixture answers.
fn facts(plan: &exact_plan::Plan, links: exact_core_plan::Links) -> String {
    use exact_core_plan::{Declaration, GUARD_CALLS, BOUND_STYLE};
    let unit = links.styles.unwrap();
    let mut rows = Vec::new();
    for b in plan.bindings.iter() {
        let style = b.kind == exact_plan::BindingKind::Style;
        let font = style && b.id == exact_schema::StyleId::FontSize as u16;
        let literal = exact_core_plan::literal_value(plan, &b);
        let closed = exact_core_plan::binding_closed_values(plan, &b, |_| Some(())).is_some();
        let forms = style.then(|| exact_core_plan::guarded_forms::<GUARD_CALLS>(plan, &b, unit.parse)).flatten();
        let names = |d: &Declaration| matches!(d, Declaration::Set(v) if v.named_font().is_some());
        let parsed = literal.as_ref().filter(|_| style).and_then(|v| (unit.parse)(plan, &b, v));
        let named = parsed.as_ref().is_some_and(names);
        let alternatives: Vec<_> = forms.iter().flatten().map(|(_, d)| u8::from(names(d))).collect();
        rows.push(format!("{},{},{},{},{},{},{},{}", u8::from(style), u8::from(font),
            u8::from(literal.is_some()), u8::from(closed), u8::from(forms.is_some()),
            u8::from(parsed.is_some()), u8::from(named),
            alternatives.iter().map(u8::to_string).collect::<String>()));
    }
    format!("{}\t{}\t{}\t{}\t{}\t{}", links.selection(), links.product.is_some(),
            unit.bind.is_some(), BOUND_STYLE, GUARD_CALLS, rows.join(";"))
}
