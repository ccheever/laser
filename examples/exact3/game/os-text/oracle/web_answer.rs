
pub fn packet() -> (usize, Option<Vec<u8>>) {
    let bridge = WebOsTextBridge::new();
    let mut size = 0;
    let bytes = bridge.call_into_scratch(|buf| {
        size = buf.len();
        buf[..3].copy_from_slice(b"one");
        3
    });
    (size, bytes)
}
