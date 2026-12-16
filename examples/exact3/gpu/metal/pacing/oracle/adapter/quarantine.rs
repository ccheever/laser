// The byte ABI takes a u32 length. Overlap by one less than the marker
// length so the K predicate also sees markers crossing a loan boundary.
fn quarantine(mut bytes: &[u8], limit: usize) -> bool {
    loop {
        let n = bytes.len().min(limit);
        if gm_pacing_device::gm_pacing_quarantine(&bytes[..n]).unwrap() {
            return true;
        }
        if n == bytes.len() { return false; }
        bytes = &bytes[n - 16..];
    }
}
