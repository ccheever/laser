
// R9 variant only (oracle/adapter/build.py with GV_R9 set): each K entry
// can be made to return early, and every entry reached is logged.
fn r9_skip(entry: &str) -> bool {
    if let Ok(log) = std::env::var("GV_LOG") {
        use std::io::Write;
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .and_then(|mut f| writeln!(f, "{entry}"));
    }
    std::env::var("GV_SKIP").is_ok_and(|s| s == entry)
}
pub fn r9_matches(a: &[u8], path: &[u8], op: u32) -> Result<bool, LaserError> {
    if r9_skip(&format!("matches{op}")) {
        return Ok(false);
    }
    gv_matches(a, path, op)
}
pub fn r9_is_number(s: &[u8]) -> Result<bool, LaserError> {
    if r9_skip("is_number") {
        return Ok(false);
    }
    gv_is_number(s)
}
pub fn r9_scan(s: &[u8], dst: &mut [u32]) -> Result<u32, LaserError> {
    if r9_skip("scan") {
        return Ok(0);
    }
    gv_scan(s, dst)
}
