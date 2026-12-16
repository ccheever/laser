impl WideMark {
    pub(super) fn visit(&mut self, p: &super::marks::Projection) {
        assert!(k::ks_visit_rows(
            &p.item,
            &p.colors,
            &p.boxes,
            &p.glyphs,
            &p.filters,
            &p.layers,
            &p.ranges,
            &p.stops,
            &mut self.0
        )
        .unwrap())
    }
    pub fn color(&mut self, c: ColorValue) {
        let (tag, bits) = super::marks::packed(c);
        assert!(k::ks_colors_visit(&[tag], &[bits], &mut self.0).unwrap());
    }
    pub fn slot(&mut self, id: u16) {
        assert!(k::ks_wide_mark(id.into(), &mut self.0).unwrap())
    }
    pub fn slots(&self) -> Vec<u16> {
        let mut v = vec![0; WIDE_CAP];
        let n = k::ks_wide_slots(&self.0, &mut v).unwrap();
        v[..n as usize].iter().map(|&x| x as u16).collect()
    }
    pub fn union(&mut self, other: &WideMark) {
        assert!(k::ks_wide_union(&other.0, &mut self.0).unwrap())
    }
}
