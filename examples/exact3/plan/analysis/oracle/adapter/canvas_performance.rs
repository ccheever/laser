pub fn validate(p: &exact_plan::Plan, t: exact_plan::TypesId) -> Result<(), String> {
    let d = super::call(super::pa_values, 0, &super::wire::pack(p, t.0));
    if d.is_empty() {
        Ok(())
    } else {
        Err(String::from_utf8(d).unwrap())
    }
}
