pub(crate) fn field_operand(index: usize, field: &str, span: Span) -> Result<u16, LowerError> {
    let result = cl_ffi::cl_expr_field_operand(index as u64).unwrap();
    u16::try_from(result).map_err(|_| LowerError {
        id: crate::OPERAND_LIMIT,
        message: crate::expr::limit_message(0,index,field),
        span,
    })
}
pub(crate) fn members(count: usize, span: Span) -> Result<u32, LowerError> {
    u32::try_from(cl_ffi::cl_expr_members(count as u64).unwrap()).map_err(|_| LowerError {
        id: crate::OPERAND_LIMIT,
        message: crate::expr::limit_message(1,count,""),
        span,
    })
}

pub(crate) fn limit_message(kind:u32,count:usize,field:&str)->String {
    let mut dst=vec![0;field.len()+192];
    let len=cl_ffi::cl_expr_limit_message(kind,count as u64,field.as_bytes(),&mut dst).unwrap();
    assert_ne!(len,u32::MAX);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
