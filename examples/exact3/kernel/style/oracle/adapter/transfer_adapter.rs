    pub fn copy_rows(&mut self, from: &StyleProps, mask: StyleMask) {
        self.k_copy_values(from, mask);
        self.relative.copy(&from.relative, mask);
    }

    pub(crate) fn k_copy_values(&mut self, from: &StyleProps, mask: StyleMask) {
        let mut ids = [0; 256];
        let mut next = StyleMask::EMPTY;
        let count = laser_style::ks_style_props_copy_rows(
            &self.mask.words, &mask.words,
            &StyleMask::rare().words, &StyleMask::cold().words,
            self.rare.is_initial(), from.rare.is_initial(),
            self.cold.is_initial(), from.cold.is_initial(),
            &mut ids, &mut next.words,
        ).unwrap();
        for &id in &ids[..usize::try_from(count).unwrap()] {
            match StyleId::from_bit(id).unwrap() {
                /* fields */
            }
        }
        self.mask = next;
    }
