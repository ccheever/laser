use exact_session_host::selection::Place;
#[cfg(not(adapted))]
include!("stock_recorded.rs");
#[cfg(adapted)]
include!("choice_projection.rs");
#[cfg(adapted)]
include!("recorded_adapter.rs");

fn recorded_cases(duplicate: &str, original: &str, header: &str) {
    let computed = "component App\n  state key = \"target\"\n  view\n    column\n      text \"A\" testId=key\n      text \"B\" testId=\"target\" opacity=1\n";
    let dynamic = "component App\n  state key = \"target\"\n  view\n    text \"A\" testId=key\n";
    let invalid = "component App\n  view\n    text \"unfinished";
    for (text, property, next) in [
        (duplicate, "opacity", "0.5"),
        (original, "gap", "16.00"),
        (header, "font-size", "20px"),
        (computed, "opacity", "0.5"),
        (dynamic, "opacity", "0.5"),
        (invalid, "opacity", "0.5"),
    ] {
        let id = "target";
        let result = apply(text, id, property, next).map_err(|why| why.message().to_owned());
        let file = match parse(text) {
            Ok(f) => f,
            Err(why) => {
                let error = contract_syntax::parse(text).unwrap_err();
                println!(
                    "{}",
                    serde_json::json!(["record_parse", text, error.message, why.message(), result])
                );
                continue;
            }
        };
        let mut rows = Targets::default();
        rows.read(Path::new("app.contract"), &file, id);
        let mut kinds = vec![1; rows.literal.len()];
        kinds.resize(kinds.len() + rows.computed.len(), 0);
        rows.computed.clear();
        let selection = rows
            .only(id, |p| p.display().to_string())
            .map(|r| edit_span_words(r.head))
            .map_err(|e| e.message().to_owned());
        println!(
            "{}",
            serde_json::json!([
                "record_choice",
                text,
                id,
                kinds,
                selection,
                property,
                next,
                result
            ])
        );
        let mut offsets = vec![0, text.len() as u32, u32::MAX];
        if let Some(at) = text.find('é') {
            offsets.push(at as u32 + 1);
        }
        for node in nodes(&file) {
            let at = node.span();
            offsets.push(offset(text, at).try_into().unwrap());
        }
        let words = edit_node_words(&file);
        for start in offsets {
            let place = Place {
                file: "app.contract".into(),
                start,
                end: start,
            };
            let change = StyleChange::Set(next.to_owned());
            let found = declaration_at(text, &file, &place);
            let row = found.map_or(0, |head| {
                nodes(&file).position(|n| n.span() == head).unwrap() + 1
            });
            let outcome =
                replay_at(text, &place, id, property, &change).map_err(|e| e.message().to_owned());
            println!(
                "{}",
                serde_json::json!([
                    "record_at",
                    text,
                    words,
                    start,
                    row,
                    found.map(edit_span_words),
                    id,
                    property,
                    next,
                    outcome
                ])
            );
        }
    }
}
