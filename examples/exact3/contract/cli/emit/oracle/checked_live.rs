// Run the same original symbols owner and alias builder on each arm.
pub(crate) fn emit_checked_cases() -> Vec<(Option<String>, Vec<Ty>)> {
    use contract_syntax::IdCarrier;
    let mut shapes = contract_types::Shapes::default();
    let number = Ty::Id("n".into(), IdCarrier::Number);
    let text = Ty::Id("s".into(), IdCarrier::String);
    let record_ty = Ty::Record("class".into());
    let tagged = Ty::TaggedEnum("wire-result".into());
    let mut cases = Vec::new();
    shapes.map.insert(
        "class".into(),
        vec![
            ("author-id".into(), number.clone()),
            ("owner".into(), text.clone()),
            (
                "tags".into(),
                Ty::List(Box::new(Ty::Enum(vec!["A".into(), "B".into()]))),
            ),
        ],
    );
    shapes.map.insert("class_".into(), vec![]);
    shapes.map.insert("wire-result".into(), vec![]);
    shapes.tagged_enums.insert(
        "wire-result".into(),
        vec![
            ("ok".into(), vec![("author".into(), record_ty.clone())]),
            ("err".into(), vec![("reason".into(), text.clone())]),
        ],
    );
    let names = aliases(&shapes, true);
    let owner = Checked {
        shapes: &shapes,
        aliases: &names,
    };
    let mut seen = Noted::default();
    for ty in [
        record_ty.clone(),
        record_ty,
        tagged,
        number,
        text,
        Ty::String,
        Ty::Enum(vec![]),
        Ty::BoundedList(Box::new(Ty::String), 4),
        Ty::Action(None),
        Ty::Unknown,
        Ty::Record("lost".into()),
        Ty::TaggedEnum("missing".into()),
    ] {
        cases.push((inline(&owner, &ty, &mut seen), seen.order.clone()));
        cases.push((record(&owner, &ty, &mut seen), seen.order.clone()));
    }
    assert_eq!(cases[0].0.as_deref(), Some("class__"));
    assert_eq!(cases[4].0.as_deref(), Some("wire_result"));
    assert_eq!(
        cases[5].0.as_deref(),
        Some("{ \"\": \"ok\" | \"err\"; \"\": class__; \"\": string }")
    );
    cases
}

// Vary the actual type-owner rows, preserving original field spellings
// and aliases. The generic callback sweep exercises a different API.
#[cfg(test)]
pub(crate) fn emit_checked_sample(i: u32) -> (u32, Option<String>, Vec<Ty>) {
    use contract_syntax::IdCarrier;
    let mut shapes = contract_types::Shapes::default();
    let name = format!("wire-{i}");
    let nested = Ty::Record("class".into());
    let mut aliases = Aliases::new();
    aliases.insert("class".into(), "class_".into());
    if i % 3 != 0 {
        aliases.insert(name.clone(), format!("Wire{i}"));
    }
    shapes.map.insert("class".into(), vec![]);
    let key = format!("f-{i}");
    let val = match i % 13 {
        0 => Ty::Number,
        1 => Ty::Bool,
        2 => Ty::Unit,
        3 => Ty::String,
        4 => Ty::Id(key.clone(), IdCarrier::Number),
        5 => Ty::Id(key.clone(), IdCarrier::String),
        6 => Ty::Enum(vec![key.clone(), "\u{2028}\"".into()]),
        7 => Ty::Option(Box::new(nested.clone())),
        8 => Ty::List(Box::new(Ty::Option(Box::new(nested.clone())))),
        9 => Ty::BoundedList(Box::new(Ty::Bool), i),
        10 => Ty::Unknown,
        11 => Ty::Action(None),
        _ => Ty::Record("unbound".into()),
    };
    let fields = vec![
        ("before".into(), nested.clone()),
        (key, val),
        ("again".into(), nested),
    ];
    let ty = if i % 2 == 0 {
        shapes.tagged_enums.insert(
            name.clone(),
            vec![("ok".into(), fields), ("empty".into(), vec![])],
        );
        Ty::TaggedEnum(name)
    } else {
        shapes.map.insert(name.clone(), fields);
        Ty::Record(name)
    };
    let owner = Checked {
        shapes: &shapes,
        aliases: &aliases,
    };
    let mut seen = Noted::default();
    let value = if i % 5 == 0 {
        inline(&owner, &ty, &mut seen)
    } else {
        record(&owner, &ty, &mut seen)
    };
    (i, value, seen.order)
}
