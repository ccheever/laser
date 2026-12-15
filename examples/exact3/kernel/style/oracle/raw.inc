fn raw_generate(source: &[u8]) -> Option<Vec<u8>> {
    let schema = serde_json::from_slice::<Schema>(source).ok()?;
    Some(generate(&schema).into_bytes())
}
