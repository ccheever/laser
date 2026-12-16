use super::apple_trace as reference;
pub fn message(id: &str, kind: usize) -> String {
    [
        reference::refresh_command,
        reference::orphan,
        reference::stale,
    ][kind](id)
}

pub fn inspect(bytes: &[u8]) -> Result<(String, Vec<String>), String> {
    let rows = reference::parse(bytes)?;
    let hashes = rows.iter().map(|r| r.recording()).collect();
    Ok((serde_json::to_string_pretty(&rows).unwrap(), hashes))
}
