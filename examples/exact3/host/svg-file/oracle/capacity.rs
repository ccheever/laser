#[test]
fn check_scan_capacity() {
    // Diagnostic headroom must not exclude a representable input.
    let max = u32::MAX as usize;
    assert_eq!(scan_capacity(max - 193).unwrap(), max - 1);
    assert_eq!(scan_capacity(max - 192).unwrap(), max);
    assert_eq!(scan_capacity(max - 191).unwrap(), max);
    assert_eq!(scan_capacity(max).unwrap(), max);
    assert_eq!(scan_capacity(max + 1).unwrap_err().line, 1);
    assert_eq!(scan_capacity(max + 1).unwrap_err().message, "SVG input exceeds the u32 buffer range");
    assert_eq!(next_capacity(max / 2).unwrap(), max - 1);
    assert_eq!(next_capacity(max / 2 + 1).unwrap(), max);
    assert!(next_capacity(max).is_err());
}
