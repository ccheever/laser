pub fn validate_permanent_field_numbers(c: &Collection<'_>) -> Result<(), DescriptorError> {
    shape_digest_by_field_number(c).map(drop)
}
pub fn shape_digest_by_field_number(c: &Collection<'_>) -> Result<u64, DescriptorError> {
    let data: Vec<_> = c
        .fields
        .iter()
        .flat_map(|f| {
            [
                f.number,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]
        })
        .collect();
    let mut h = vec![0; data.len() * 2 + 16];
    let digest = ca_boundary::ffi::ca_digest_fields(c.id, &data, &mut h).unwrap();
    match h[1] {
        0 => Ok(digest),
        103 => Err(DescriptorError::DuplicateField(h[2] as u32, h[3] as u32)),
        _ => unreachable!(),
    }
}
