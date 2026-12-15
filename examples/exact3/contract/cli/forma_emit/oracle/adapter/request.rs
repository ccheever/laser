    let refusal = crate::fe::text(crate::fe::ffi::cli_plan, &request_fields(request,design));
    if !refusal.is_empty() {
        return Err(bad(&refusal));
    }
