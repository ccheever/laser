    let result=cl_ffi::cl_next_local((*locals).into()).unwrap();
    *locals=u16::try_from(result & 0xffffffff).expect("local count");
    u16::try_from(result>>32).map_err(|_| LowerError {
        id: OPERAND_LIMIT,
        message: crate::expr::limit_message(3,0,""),
        span,
    })
}
