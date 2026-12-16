use style as k;
fn main() {
    // Use real boundary lengths as numeric inputs, without materializing
    // multi-gigabyte buffers. No slice here has a forged length.
    for extent in [u32::MAX / 2 + 1, u32::MAX - 1, u32::MAX] {
        let mut state = [0u64; 14];
        state[9] = u64::from(extent);
        let room = k::ks_wide_room(8, extent, &state).unwrap();
        assert_eq!(room.bytes, u64::from(extent) * 2 + 2);
        assert_eq!(k::ks_profile_read(extent, &[1, 0]).unwrap(), 0);
        let mut cursors = [0, extent, 0];
        let mut frames = [k::KsProfileFrame::default(); 2];
        let mut pool = [91];
        let guard = k::ks_scope_open(
            7, b"a", b"", &[], &mut cursors, &mut frames, &mut pool, &mut [],
        ).unwrap();
        assert_eq!(guard.previous, u32::MAX);
        assert_eq!(cursors, [0, extent, 0]);
        assert_eq!(pool, [91]);
    }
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
