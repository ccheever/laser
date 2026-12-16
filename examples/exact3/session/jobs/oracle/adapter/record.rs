// Borrow only the strings selected by the K visitor. Unknown subtrees
// never need to be encoded, copied or visited.
fn decode_record(root: &serde_json::Value) -> Option<Record> {
    use serde_json::Value;
    fn visit<'a>(
        v: &'a Value,
        key: &str,
        parent: u32,
        index: usize,
        row: &mut k::SesJobsEdit,
        slots: &mut [Option<&'a str>; 5],
    ) -> Option<()> {
        let (kind, n) = match v {
            Value::Null => (0, 0),
            Value::String(_) => (1, 0),
            Value::Object(m) => (2, m.len()),
            Value::Array(a) => (3, a.len()),
            _ => (4, 0),
        };
        // All known keys have at most nine bytes. Preserve a tenth to
        // distinguish a longer key even when the whole input exceeds u32.
        let key = &key.as_bytes()[..key.len().min(10)];
        let action = k::ses_jobs_field(
            std::slice::from_mut(row),
            parent,
            index.min(4) as u32,
            kind,
            n.min(4) as u32,
            key,
        )
        .unwrap();
        match action {
            0 => {}
            1..=3 => match v {
                Value::Object(m) => {
                    for (k, child) in m {
                        visit(child, k, action, 0, row, slots)?;
                    }
                }
                Value::Array(a) => {
                    for (i, child) in a.iter().enumerate() {
                        visit(child, "", action, i, row, slots)?;
                    }
                }
                _ => return None,
            },
            4..=8 => slots[(action - 4) as usize] = Some(v.as_str()?),
            _ => return None,
        }
        Some(())
    }
    let mut row = k::SesJobsEdit::default();
    let mut slots = [None; 5];
    visit(root, "", 0, 0, &mut row, &mut slots)?;
    let [target, property, value, bounds, step] = slots;
    match k::ses_jobs_edit(row).unwrap() {
        1 => Some(Record::SetStyle {
            test_id: target?.into(),
            property: property?.into(),
            value: value.map_or(StyleChange::Remove, |s| StyleChange::Set(s.into())),
        }),
        2 => Some(Record::SetToken {
            name: target?.into(),
            value: value?.into(),
            range: bounds.map(|s| exact_session_host::DialRange {
                bounds: s.into(),
                step: step.map(Into::into),
            }),
        }),
        _ => None,
    }
}
