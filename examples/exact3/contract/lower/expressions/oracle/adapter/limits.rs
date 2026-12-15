pub(crate) fn field_operand(index: usize, field: &str, span: Span) -> Result<u16, LowerError> {
    let result = cl_ffi::cl_expr_field_operand(index as u64).unwrap();
    u16::try_from(result).map_err(|_| LowerError {
        id: crate::OPERAND_LIMIT,
        message: format!("field `{field}` is at index {index} of its record, past 65535, the last a field read addresses: move it and the fields after it into a nested shape"),
        span,
    })
}
pub(crate) fn members(count: usize, span: Span) -> Result<u32, LowerError> {
    u32::try_from(cl_ffi::cl_expr_members(count as u64).unwrap()).map_err(|_| LowerError {
        id: crate::OPERAND_LIMIT,
        message: format!("this lists {count} members, past the 4294967295 one instruction carries: build the list from data instead"),
        span,
    })
}
