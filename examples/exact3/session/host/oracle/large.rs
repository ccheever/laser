// Optional 64-bit boundary probe. Run one process at a time.
mod k {
    include!(env!("LANE_ABI"));
}
mod parts {
    use super::k;
    include!("adapter/parts.rs");
}
fn main() {
    let mut text = "x".repeat(1usize << 32);
    text.push_str("🌎@00000000");
    let mut fields = parts::Fields::default();
    let mut frame = [0; 128];
    let token = fields.lend(&text);
    let n = k::host_timing_json(token.as_bytes(), b"{}", 0.0, 0.0, &mut frame).unwrap();
    let start = b"{\"end\":0.0,\"ms\":0.0,\"stage\":\"";
    let end = b"\",\"work\":{}}\n";
    let frame = &frame[..usize::try_from(n).unwrap()];
    assert!(
        frame.starts_with(start) && frame.ends_with(end),
        "{frame:?}"
    );
    let result = fields.expand(frame);
    assert!(result.starts_with(start) && result.ends_with(end));
    assert!(result[start.len()..result.len() - end.len()] == *text.as_bytes());
    println!(
        "{} input bytes, {} output bytes, all equal",
        text.len(),
        result.len()
    );
}
