/// Test-only projection of inaccessible input events for the green tree builder.
pub fn captured_events(s: &str) -> Vec<[u32; 4]> {
    parser::parse_cst_events(s)
        .1
        .into_iter()
        .map(|e| [e.start_raw, e.end_raw, e.kind as u32, e.seq])
        .collect()
}
