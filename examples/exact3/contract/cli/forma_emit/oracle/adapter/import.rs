pub(crate) fn marks_only(request: &Value) -> bool {
    let [a, b, c, d] = mark_tags(request);
    crate::fe::ffi::cli_forma_marks_only(a, b, c, d).unwrap()
}

pub fn op_json(op: &Op) -> Value {
    let json = crate::fe::call(crate::fe::ffi::cli_op_json, &operation(op));
    serde_json::from_slice(&json).unwrap()
}
