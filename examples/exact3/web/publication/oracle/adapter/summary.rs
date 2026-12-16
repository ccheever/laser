    let mut ids = Vec::new();
    let mut ends = Vec::new();
    let mut errors = Vec::new();
    for d in &outcome.findings {
        ids.extend_from_slice(d.id.as_bytes());
        ends.push(ids.len().try_into().unwrap());
        errors.push(u8::from(d.severity == exact_diag::Severity::Error));
    }
    // All keys plus separator, colon and at most ten decimal digits per row.
    // Reserve once, as in the paired benchmark, to avoid repeating the sort.
    let capacity=ids.len().saturating_add(ends.len().saturating_mul(16)).min(u32::MAX as usize);
    let mut dst=vec![0; capacity];
    let n=publication::web_publication_summary(&ids, &ends, &errors, &mut dst).unwrap();
    dst.truncate(n.try_into().expect("invalid publication summary"));
    if !dst.is_empty() {
        outcome.text = String::from_utf8(dst).unwrap();
    }
