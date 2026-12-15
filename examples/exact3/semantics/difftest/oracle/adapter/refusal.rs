pub fn refusal_class(reason: &str) -> &'static str {
    census::CLASSES[dt_ffi::dt_refusal_class(reason.as_bytes()).unwrap() as usize]
}
