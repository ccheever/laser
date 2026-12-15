fn ks_keywords(schema: &Schema) -> Vec<u8> {
    let mut out = Vec::new();
    for row in &schema.styles {
        match &row.keywords {
            None => out.extend(u32::MAX.to_le_bytes()),
            Some(s) => {
                out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                out.extend(s.as_bytes());
            }
        }
    }
    out
}
