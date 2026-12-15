#[test]
fn check_scan_capacity() {
    // Exercise both overflow directions without making multi-gigabyte allocations.
    let max = u32::MAX as usize;
    assert_eq!(scan_capacity(max - 192).unwrap(), max);
    assert_eq!(scan_capacity(max - 191).unwrap_err().line, 1);
    assert_eq!(scan_capacity(max + 1).unwrap_err().message, "SVG input exceeds the u32 buffer range");
}
