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
    let token = fields.lend(&text, false);
    let n = k::slice_message(false, b"", token.as_bytes(), b"", b"", 0, &mut frame).unwrap();
    let start = b"passes: flip it to holds = true; it awaited ";
    let end = b"";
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
