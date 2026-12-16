use contract_syntax::Step;

pub fn push(step: &Step, text: &mut Vec<u8>, rows: &mut Vec<u32>) {
    let (tag, selector, method) = match step {
        Step::Size { .. } => (2, "", None),
        Step::Epoch { .. } => (3, "", None),
        Step::TimeZone { .. } => (4, "", None),
        Step::At { .. } => (5, "", None),
        Step::Locale { .. } => (6, "", None),
        Step::Prefer { name, .. } => (7, name.as_str(), None),
        Step::BeforeData { .. } => (8, "", None),
        Step::AnswerFetch { prefix, method, .. } => (9, prefix.as_str(), method.as_deref()),
        Step::FailFetch { prefix, .. } => (10, prefix.as_str(), None),
        Step::FailCall { source, .. } => (11, source.as_str(), None),
        Step::Fresh { .. } => (14, "", None),
        Step::Seed { .. } => (15, "", None),
        _ => (0, "", None),
    };
    rows.extend([tag, text.len().try_into().unwrap()]);
    text.extend_from_slice(selector.as_bytes());
    rows.push(text.len().try_into().unwrap());
    rows.push(method.map_or(u32::MAX, |m| {
        text.extend_from_slice(m.as_bytes());
        text.len().try_into().unwrap()
    }));
}
