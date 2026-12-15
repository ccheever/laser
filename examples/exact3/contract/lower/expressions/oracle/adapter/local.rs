    let result=cl_ffi::cl_next_local((*locals).into()).unwrap();
    *locals=result as u16;
    u16::try_from(result>>32).map_err(|_| LowerError {
        id: OPERAND_LIMIT,
        message: "this expression binds a local past the 65535 one action or view body holds at once: move part of it into an action or a shared function".into(),
        span,
    })
}
