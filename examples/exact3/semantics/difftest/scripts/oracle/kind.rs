fn delivered_kind(kind: &str) -> bool {
    crate::dt_ffi::dt_script_kind(kind.as_bytes()).unwrap()
}
