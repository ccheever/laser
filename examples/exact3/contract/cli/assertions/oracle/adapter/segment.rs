fn validate_segment(raw: &str) -> Result<(), &'static str> {
    match cli_k::cli_validate_segment(raw.as_bytes()).unwrap() {
        0 => Ok(()),
        1 => Err("path segment cannot be empty"),
        2 => Err("path segment cannot be `.` or `..`"),
        3 => Err("path segment cannot contain `/`, `\\`, `?`, `#`, or NUL"),
        4 => Err("path segment cannot contain ASCII control characters"),
        5 => Err("path segment cannot be a dot segment"),
        code => panic!("segment ABI {code}"),
    }
}
