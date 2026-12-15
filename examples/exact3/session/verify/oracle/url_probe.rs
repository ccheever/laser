pub fn oracle_location(
    p: &Plan,
    r: &Router,
    c: &Router,
) -> Result<(String, Option<(String, String)>), String> {
    let projection = Projection::new(p)?;
    let a = projection.location("/", r)?;
    let b = projection.location("/", c)?;
    Ok((a.key(), a.assertion(&b, "nav").map(|a| (a.path, a.value))))
}
pub fn oracle_test(inputs: &[String], path: &str, value: &str) -> Result<String, String> {
    test_contract(
        inputs,
        &Assertion {
            path: path.into(),
            value: value.into(),
        },
    )
}
