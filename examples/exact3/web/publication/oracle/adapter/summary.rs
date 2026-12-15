    let mut ids = Vec::new();
    let mut ends = Vec::new();
    let mut errors = Vec::new();
    for d in &outcome.findings {
        ids.extend_from_slice(d.id.as_bytes());
        ends.push(ids.len().try_into().unwrap());
        errors.push(u8::from(d.severity == exact_diag::Severity::Error));
    }
    let text = crate::embed_build::render(|dst| {
        publication::web_publication_summary(&ids, &ends, &errors, dst).unwrap()
    });
    if !text.is_empty() {
        outcome.text = text;
    }
