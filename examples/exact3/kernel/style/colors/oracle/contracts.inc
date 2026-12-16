use style as k;
fn main() {
    let mut table = k::KsColorTable::default();
    for count in [0, 2] {
        table.count = count;
        let mut tags = [0];
        let mut payloads = [0];
        let bits = &mut payloads[..usize::from(count != 0)];
        let wire = k::ks_colors_publish_wire(
            3, 0, 0, b"", b"", &mut [], &mut table, &mut tags, bits,
        );
        assert!(matches!(wire, Err(k::LaserError::ContractViolation)));
        let paint = k::KsBorderPaint::default();
        let border = k::ks_colors_publish_border(&paint, 0, 0, &mut table, &mut tags, bits);
        assert!(matches!(border, Err(k::LaserError::ContractViolation)));
        let read = k::ks_colors_read_paint(table, &tags, bits, 0, &[], false);
        assert!(matches!(read, Err(k::LaserError::ContractViolation)));
    }
}
