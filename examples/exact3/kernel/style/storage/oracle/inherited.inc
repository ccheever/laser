pub struct InheritedStyle {
    span: laser_style::KsInheritedStyle,
    rows: [laser_style::KsRowValue;63],
    /* children */
}
impl std::fmt::Debug for InheritedStyle {
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut builder=f.debug_struct("InheritedStyle");
        /* debug */
        builder.finish()
    }
}
impl InheritedStyle {
    fn project(from:&StyleProps, selection:StyleMask, dst:&mut [laser_style::KsRowValue]) -> laser_style::KsInheritedStyle {
        let mut raw = [0u64;256];
        for id in StyleId::ALL {
            let (word,present) = from.storage_word(id);
            raw[id.bit() as usize]=u64::from(word) | (u64::from(present)<<32);
        }
        for (id,v) in [(StyleId::Translate,from.translate),
                       (StyleId::TranslatePercent,from.translate_percent),
                       (StyleId::TranslateVelocity,from.translate_velocity)] {
            raw[id.bit() as usize]=u64::from(v.x.to_bits()) | (u64::from(v.y.to_bits())<<32);
        }
        let mut blocks=[laser_style::KsRows::default();4];
        let mut pool=[laser_style::KsRowValue::default();256];
        let style=laser_style::ks_storage_capture(&raw,&mut blocks,&mut pool).unwrap();
        let mut data=[0;520];
        let flags=[from.mask.words,from.written.words];
        let snapshot=laser_style::ks_storage_project(&style,&blocks,&pool,flags.as_flattened(),&mut data).unwrap();
        let view=laser_style::ks_storage_inherit(snapshot,&data,&selection.words,dst).unwrap();
        assert_eq!(view.count,63);
        view
    }
    pub fn new(from: &StyleProps) -> Self {
        let mut rows=[laser_style::KsRowValue::default();63];
        let span=Self::project(from,StyleMask::ALL,&mut rows);
        let mut ids = [0; 63];
        let count = laser_style::ks_inherited_style_new(&mut ids).unwrap();
        /* locals */
        for &id in &ids[..count as usize] {
            match StyleId::from_bit(id.into()).unwrap() {
                /* load */
                _ => (),
            }
        }
        Self { span,rows, /* publish */ }
    }
    pub fn copy_rows(&mut self, from: &StyleProps, mask: StyleMask) {
        self.span=Self::project(from,mask,&mut self.rows);
        let mut ids = [0; 63];
        let count = laser_style::ks_inherited_style_copy_rows(&mask.words, &mut ids).unwrap();
        for &id in &ids[..count as usize] {
            match StyleId::from_bit(id.into()).unwrap() {
                /* copy */
                _ => (),
            }
        }
    }
    fn loans(&self) -> ([laser_style::KsRows;63], Vec<u64>) {
        let mut words = StorageWords::default();
        let mut spans = [laser_style::KsRows::default();63];
        /* loans */
        (spans, words.0)
    }
    pub fn changed_mask(&self, other: &Self) -> StyleMask {
        let (a, lhs) = self.loans();
        let (b, rhs) = other.loans();
        let diff = laser_style::ks_storage_typed(
            self.span, other.span, &self.rows, &other.rows, &a, &b, &lhs, &rhs,
        ).unwrap();
        let mut changed = StyleMask::EMPTY;
        assert!(laser_style::ks_inherited_style_changed_mask(diff, &mut changed.words).unwrap());
        changed
    }
}
