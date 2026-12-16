impl StyleProps {
    pub fn changed_mask(&self, patch: &StyleProps) -> StyleMask {
        let mut pending = StyleMask::EMPTY;
        let mut changed = StyleMask::EMPTY;
        assert!(laser_style::ks_style_props_changed_mask(
            &self.mask.words,
            &self.written.words,
            &patch.mask.words,
            &patch.written.words,
            &mut changed.words,
            &mut pending.words
        )
        .unwrap());
        let mut present = StyleMask::EMPTY;
        let mut different = StyleMask::EMPTY;
        for id in pending.iter() {
            let right = patch.relative.get(id);
            if right.is_some() {
                present.set(id);
            }
            if !crate::style::relative::k_relative_same(id, self.relative.get(id), &right) {
                different.set(id);
            }
        }
        assert!(laser_style::ks_style_props_changed_relative(
            &present.words,
            &different.words,
            &mut changed.words,
            &mut pending.words
        )
        .unwrap());
        let mut values = StyleMask::EMPTY;
        for id in pending.iter() {
            if self.get(id) != patch.get(id) {
                values.set(id);
            }
        }
        assert!(laser_style::ks_style_props_changed_values(
            &pending.words,
            &values.words,
            &mut changed.words
        )
        .unwrap());
        changed
    }
}
