fn presentation(v: &V) -> Vec<StackPresentation> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|x| match x.as_u64().unwrap() {
            0 => StackPresentation::Push,
            1 => StackPresentation::Sheet,
            2 => StackPresentation::FullScreen,
            3 => StackPresentation::ModalOnCompact,
            _ => panic!(),
        })
        .collect()
}

fn state(q: &V) -> Router {
    if q["router"].is_null() {
        Router::default()
    } else {
        serde_json::from_value(q["router"].clone()).unwrap()
    }
}

fn run(t: &Table, q: &V) -> V {
    let mut r = state(q);
    let mut trace = vec![];
    let checked = if q["indexed"] == true || q["checked"] == true {
        match CheckedTable::new(t.clone(), q["indexed"] == true) {
            Ok(c) => Some(c),
            Err(e) => return json!(e),
        }
    } else {
        None
    };
    for step in q["steps"].as_array().unwrap() {
        let a = step["arg"].as_str().unwrap_or("");
        let v = step["verb"].as_str().unwrap();
        let result = match v {
            "launch" | "launch_rooted" if checked.is_some() => {
                checked.as_ref().unwrap().launch(a, v == "launch_rooted")
            }
            "launch" => Router::launch(t, a),
            "launch_rooted" => Router::launch_rooted(t, a),
            "root" => root(t, r, a),
            "open" => open(t, r, a),
            "reset" => reset(t, r, a),
            "push" => push(t, r, a),
            "replace" => replace(t, r, a),
            "replace_entity" => replace_entity(
                t,
                r,
                a,
                &step["queries"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>(),
            ),
            "select" => select(t, r, a),
            "go" => go(t, r, a),
            "back" => back(t, r),
            "dismiss_group" => dismiss_group(t, r, step["arg"].as_u64().unwrap()),
            "dismiss" => dismiss(
                t,
                r,
                &presentation(&step["presentations"]),
                if step["width"].as_u64().unwrap() < 600 {
                    WidthClass::Compact
                } else {
                    WidthClass::Regular
                },
            ),
            _ => panic!("{v}"),
        };
        trace.push(json!(result));
        r = result.0;
    }
    V::Array(trace)
}
