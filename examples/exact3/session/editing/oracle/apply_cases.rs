include!("apply_inputs.rs");
#[cfg(not(adapted))]
include!("stock_apply.rs");
#[cfg(adapted)]
include!("apply_adapter.rs");

fn apply_case(text: &str, property: &str, value: Option<&str>, expect: Option<&str>) {
    let file = contract_syntax::parse(text).unwrap();
    let head = test_ids(&file)
        .find(|(_, a)| matches!(&a.value,Expr::Str(s,_) if s=="target"))
        .unwrap()
        .0;
    let change = value.map_or(StyleChange::Remove, StyleChange::Set);
    let response = apply_to(
        text,
        file.clone(),
        head,
        "target",
        property,
        change,
        None,
        expect.map(|s| ("app.contract", s)),
    );
    let outcome = match response {
        Ok((after, diff, at, cut)) => {
            serde_json::json!([1, after, diff, edit_span_words(at), cut.start, cut.end])
        }
        Err(why) => {
            let diag = why.diagnostic();
            serde_json::json!([
                2,
                why.message(),
                diag.id,
                diag.range.as_ref().map(|r| [r.start, r.end])
            ])
        }
    };
    let all = edit_node_words(&file);
    let (index, Node::Element { attrs, .. }) = nodes(&file)
        .enumerate()
        .find(|(_, node)| node.span() == head)
        .unwrap()
    else {
        unreachable!()
    };
    let (rows, names) = edit_attr_words(&file, attrs);
    let selected = attrs.iter().position(|a| a.written && a.name == property);
    let mut tag = 0;
    let mut spans = Vec::new();
    if let Some(i) = selected {
        let attr = &attrs[i];
        tag = edit_tags(&attr.value)[0];
        spans = edit_extents(&file, attr);
    }
    let Some(contract_lower::tags::AttrTarget::Styles(styles)) =
        contract_lower::style_names::lookup(property)
    else {
        unreachable!()
    };
    let token = value.map(|v| literal(property, styles, v).unwrap());
    println!(
        "{}",
        serde_json::json!([
            "apply",
            text,
            property,
            token,
            expect,
            edit_span_words(head),
            all,
            index + 1,
            rows,
            names,
            selected.map(|i| i + 1),
            tag,
            spans,
            outcome
        ])
    );
}
