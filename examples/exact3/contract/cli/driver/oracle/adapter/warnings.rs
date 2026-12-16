/// Rank a diagnostic.
pub fn warning_rank(warning: &CompileError) -> u8 {
    cli_k::cli_warning_rank(warning.id.as_bytes(), warning.message.as_bytes())
        .unwrap()
        .try_into()
        .unwrap()
}
/// Check the host restriction.
pub fn web_only(warning: &CompileError) -> bool {
    cli_k::cli_web_only(warning.id.as_bytes(), warning.message.as_bytes()).unwrap()
}
/// Check information-only IDs.
pub fn information(warning: &CompileError) -> bool {
    cli_k::cli_information(warning.id.as_bytes()).unwrap()
}
/// Classify a displayed warning.
pub fn web_only_said(said: &str) -> bool {
    cli_k::cli_web_only_said(said.as_bytes()).unwrap()
}
/// Render the collapsed warning.
pub fn web_only_line(first: &str, count: usize) -> String {
    let mut dst = vec![0; first.len() + 210];
    let len = cli_k::cli_web_only_line(first.as_bytes(), count as u64, &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
