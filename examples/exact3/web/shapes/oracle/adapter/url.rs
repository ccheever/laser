
pub fn allowed(raw: &str) -> bool {
    let mut refusal = vec![0; raw.len()];
    let result = k::ct_admit_url_scheme(raw.as_bytes(), 0, &[], &[], &mut refusal).unwrap();
    assert!(result >> 32 <= 5);
    result >> 32 == 0
}
