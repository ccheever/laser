impl InheritedStyle {
    pub fn new(from: &StyleProps) -> Self {
        let mut ids = [0; 63];
        let count = laser_style::ks_inherited_style_new(&mut ids).unwrap();
        /* locals */
        for &id in &ids[..count as usize] {
            match StyleId::from_bit(id.into()).unwrap() {
                /* load */
                _ => unreachable!(),
            }
        }
        Self { /* publish */ }
    }
    pub fn copy_rows(&mut self, from: &StyleProps, mask: StyleMask) {
        let mut ids = [0; 63];
        let count = laser_style::ks_inherited_style_copy_rows(&mask.words, &mut ids).unwrap();
        for &id in &ids[..count as usize] {
            match StyleId::from_bit(id.into()).unwrap() {
                /* copy */
                _ => unreachable!(),
            }
        }
    }
    pub fn changed_mask(&self, other: &Self) -> StyleMask {
        let mut diff = 0u64;
        /* compare */
        let mut changed = StyleMask::EMPTY;
        assert!(laser_style::ks_inherited_style_changed_mask(diff, &mut changed.words).unwrap());
        changed
    }
}
