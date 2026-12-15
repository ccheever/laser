// These are the same functions called by the staged SDK and inspection
// drivers. The Rust oracle also calls the raw ABI independently.
pub(crate) fn jdk_release(release: &str) -> bool {
    crate::ffi::at_jdk(release.as_bytes()).unwrap()
}
pub(crate) fn std_name(name: &std::ffi::OsStr) -> bool {
    crate::ffi::at_std(name.as_encoded_bytes()).unwrap()
}
pub(crate) fn signed_scheme(report: &str) -> bool {
    crate::ffi::at_scheme(report.as_bytes()).unwrap()
}
pub(crate) fn product_badge(output: &str, product: u32) -> u32 {
    crate::ffi::at_badging(output.as_bytes(), product).unwrap()
}
pub(crate) fn shader_marker(bytes: &[u8]) -> u32 {
    crate::ffi::at_wgsl(bytes).unwrap()
}
