impl Measured {
    pub fn snapshot(&self, v: &mut Vec<u32>) {
        v.extend([
            self.length.to_bits(),
            self.closed as u32,
            u32::try_from(self.pieces.len()).unwrap(),
            u32::try_from(self.chords.len()).unwrap(),
        ]);
        for p in self.pieces.all() {
            let (kind, a, b, c, d) = match *p {
                Piece::Line([a, b]) => (1, a, b, b, b),
                Piece::Quad([a, b, c]) => (2, a, b, c, c),
                Piece::Cubic([a, b, c, d]) => (3, a, b, c, d),
            };
            v.push(kind);
            v.extend([a, b, c, d].into_iter().flatten().map(f32::to_bits));
        }
        for c in self.chords.all() {
            v.extend([c.distance.to_bits(), c.piece, c.t]);
        }
    }
    pub fn contours(
        cursor: Cursor<'_, PathVerb>,
        t: Transform,
        m: &mut Meter,
    ) -> Result<Held<Self>, Exhausted> {
        let left = m.left.0;
        let r = Self::stock_contours(cursor, t, m)?;
        let mut dst = vec![];
        for p in r.all() {
            p.snapshot(&mut dst);
        }
        crate::observe::save(
            2,
            &[],
            crate::observe::encode(cursor.items, t),
            false,
            false,
            [0.; 3],
            left,
            m,
            (0, dst),
        );
        Ok(r)
    }
}
impl Walk<'_> {
    pub fn locate(&mut self, d: f32, m: &mut Meter) -> Result<Option<(Chord, f32)>, Exhausted> {
        let left = m.left.0;
        let work = m.work;
        let visits = m.visits;
        let r = self.stock_locate(d, m)?;
        if let Some((c, t)) = r {
            let mut src = vec![
                self.length.to_bits(),
                0,
                0,
                u32::try_from(self.chords.items.len()).unwrap(),
            ];
            for chord in self.chords.items {
                src.extend([chord.distance.to_bits(), chord.piece, chord.t]);
            }
            let mut delta = Meter::new(m.left);
            delta.work = m.work - work;
            delta.visits = m.visits - visits;
            crate::observe::save(
                3,
                &[],
                src,
                false,
                false,
                [d.into(), 0., 0.],
                left,
                &delta,
                (0, vec![c.piece, t.to_bits()]),
            );
        }
        Ok(r)
    }
}
impl Walk<'_> {
    pub fn segment(
        &mut self,
        start: f32,
        stop: f32,
        t: Transform,
        m: &mut Meter,
    ) -> Result<Vec<Point>, Exhausted> {
        let left = m.left.0;
        let mut src = t.0.map(f32::to_bits).to_vec();
        let data = Measured {
            length: self.length,
            closed: false,
            ends: None,
            pieces: Held::paid(self.pieces.items.iter().copied(), |x| x),
            chords: Held::paid(self.chords.items.iter().copied(), |x| x),
        };
        data.snapshot(&mut src);
        let got = self.stock_segment(start, stop, t, m)?;
        let dst = got.iter().flatten().map(|x| x.to_bits()).collect();
        crate::observe::save(
            4,
            &[],
            src,
            false,
            false,
            [start.into(), stop.into(), 0.],
            left,
            m,
            (0, dst),
        );
        Ok(got)
    }
}
pub(crate) fn tidy(pts: &mut Vec<Point>, t: Transform) {
    let mut src = t.0.map(f32::to_bits).to_vec();
    src.extend(pts.iter().flatten().map(|x| x.to_bits()));
    stock_tidy(pts, t);
    let dst = pts.iter().flatten().map(|x| x.to_bits()).collect();
    crate::observe::save(
        5,
        &[],
        src,
        false,
        false,
        [0.; 3],
        0,
        &Meter::new(exact_gpu_painter::Allowance(0)),
        (0, dst),
    );
}
