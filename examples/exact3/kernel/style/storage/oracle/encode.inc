    pub fn encode_overlaid(&self, mask: StyleMask, written: StyleMask, patch: &StyleProps, w: &mut Writer) {
        let mut steps = [0; 256];
        let count = laser_style::ks_style_props_encode_overlaid(&mask.words, &patch.mask.words, &mut steps).unwrap();
        self.k_write_steps(mask, written, patch, w, &steps[..count as usize]);
    }
    fn k_write_steps(&self, mask: StyleMask, written: StyleMask, patch: &StyleProps, w: &mut Writer, steps: &[u32]) {
        w.style_mask(mask);
        w.style_mask(written);
        for &step in steps {
            let source = [self, patch][(step >> 8) as usize];
            let id = StyleId::from_bit(step & 255).unwrap();
            /* fields */
        }
    }
