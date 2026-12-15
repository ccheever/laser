pub fn observe_cut(d: &Dash, s: &Stroke, left: usize) -> Result<Centreline, Refusal> {
    d.centreline(s, &mut Meter::new(Allowance(left)))
}
impl Dash {
    pub fn new(lengths: impl Iterator<Item = f64>) -> Option<Self> {
        let raw: Vec<_> = lengths.collect();
        let mut dash = Self::stock_new(raw.iter().copied())?;
        dash.raw = raw;
        Some(dash)
    }
    fn centreline(&self, s: &Stroke, m: &mut Meter) -> Result<Centreline, Refusal> {
        let left = m.left.0;
        let r = self.stock_centreline(s, m);
        let got = crate::observe::answer(r.as_ref().map(|c| (&c.runs[..], &c.dots[..])));
        let (credit, answer) = crate::observe::stock(&self.raw, s, left);
        assert_eq!(credit, m.left.0);
        assert_eq!(answer, got);
        crate::observe::save(
            0,
            &self.raw,
            crate::observe::encode(s.path.verbs(), s.matrix),
            s.caps,
            s.rectangle,
            [s.shift[0], s.shift[1], s.offset],
            left,
            m,
            answer,
        );
        r
    }
    fn cuts(
        &self,
        paths: &Held<Measured>,
        rectangle: bool,
        offset: f64,
        frame: Frame,
        m: &mut Meter,
    ) -> Result<Cuts, Refusal> {
        let left = m.left.0;
        let r = self.stock_cuts(paths, rectangle, offset, frame, m);
        let mut src = frame.matrix.0.map(f32::to_bits).to_vec();
        for p in paths.all() {
            p.snapshot(&mut src);
        }
        let answer = crate::observe::answer(r.as_ref().map(|c| (&c.runs[..], &c.dots[..])));
        crate::observe::save(
            1,
            &self.raw,
            src,
            frame.caps,
            rectangle,
            [frame.shift[0], frame.shift[1], offset],
            left,
            m,
            answer,
        );
        r
    }
}
