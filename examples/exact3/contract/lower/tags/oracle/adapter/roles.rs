pub(crate) fn check(value: &contract_syntax::Expr) -> Result<(), crate::LowerError> {
    let (text, nodes, spans) = crate::tags::project(value);
    let mut message = vec![0; text.len() + 192];
    let result = cl_ffi::cl_roles_check(&text, &nodes, &mut message).unwrap();
    crate::tags::record("roles");
    if result == 0 {
        return Ok(());
    }
    assert_ne!(result, u64::MAX);
    message.truncate(result as u32 as usize);
    crate::err(
        ROLE_ID,
        String::from_utf8(message).unwrap(),
        spans[(result >> 32) as usize],
    )
}
