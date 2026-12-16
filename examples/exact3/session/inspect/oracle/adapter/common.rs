use inspect_k::ffi as k;
#[path = "parts.rs"]
mod parts;

fn inspect_string(render: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    parts::render(render)
        .and_then(|v| String::from_utf8(v).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| e)
}
