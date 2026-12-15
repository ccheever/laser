impl StyleProps {
    fn ks_commit_rows(&mut self, plan: [u64; 16], patch: Option<&Self>) {
        let from = |index| StyleMask {
            words: plan[index..index + 4].try_into().unwrap(),
        };
        self.copy_rows(&StyleProps::default(), from(0));
        if let Some(other) = patch {
            self.copy_rows(other, from(4));
        }
        self.mask = from(8);
        self.written = from(12);
    }

    pub fn apply_patch(&mut self, patch: &StyleProps) {
        let mut plan = [0; 16];
        assert!(laser_style::ks_style_props_apply_patch(
            &self.mask.words,
            &self.written.words,
            &patch.mask.words,
            &patch.written.words,
            &mut plan
        )
        .unwrap());
        self.ks_commit_rows(plan, Some(patch));
    }

    pub fn clear(&mut self, mask: StyleMask) {
        let mut plan = [0; 16];
        assert!(laser_style::ks_style_props_clear(
            &self.mask.words,
            &self.written.words,
            &mask.words,
            &mut plan
        )
        .unwrap());
        self.ks_commit_rows(plan, None);
    }

    pub fn cleared_mask(&self, mask: StyleMask, written: bool) -> StyleMask {
        let mut changed = StyleMask::EMPTY;
        assert!(laser_style::ks_style_props_cleared_mask(
            &self.mask.words,
            &self.written.words,
            &mask.words,
            written,
            &mut changed.words
        )
        .unwrap());
        changed
    }

    pub fn clear_authored(&mut self, cleared: StyleMask, authored: bool) {
        let mut plan = [0; 16];
        assert!(laser_style::ks_style_props_clear_authored(
            &self.mask.words,
            &self.written.words,
            &cleared.words,
            authored,
            &mut plan
        )
        .unwrap());
        self.ks_commit_rows(plan, None);
    }
}
