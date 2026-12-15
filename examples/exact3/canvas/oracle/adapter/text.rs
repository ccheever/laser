use port_canvas::ffi;
fn spacing(v: &str) -> Option<Spacing> {
    // JS spelling needs at most 32 bytes plus the complete unit suffix.
    let mut out = vec![0; v.len().checked_add(32).expect("spacing length")];
    let mut coeff = [0.; 2];
    let n = ffi::canvas_spacing(v.as_bytes(), &mut coeff, &mut out).unwrap();
    (n > 0).then(|| Spacing {
        text: String::from_utf8(out[..n as usize].to_vec()).unwrap(),
        px: coeff[0],
        em: coeff[1],
    })
}

impl Inner {
    fn rtl(&self) -> bool {
        ffi::canvas_rtl(self.state.text.direction.into(), self.env.rtl).unwrap()
    }

    fn measure_raw(&self, text: &str) -> RawMetrics {
        let t = &self.state.text;
        let mut raw = [0.; 11];
        let mut spacing = [0.; 2];
        let request = ffi::canvas_measure_begin(
            text.as_bytes(),
            t.font.size,
            t.letter_spacing.px,
            t.letter_spacing.em,
            t.word_spacing.px,
            t.word_spacing.em,
            self.env.text.is_some(),
            &mut spacing,
            &mut raw,
        )
        .unwrap();
        match request {
            1 => RawMetrics::from_slice(&raw),
            2 => self.env.text.as_ref().unwrap().measure(&TextRun {
                font: &t.font,
                text,
                rtl: self.rtl(),
                letter_spacing: spacing[0],
                word_spacing: spacing[1],
                kerning: t.kerning,
            }),
            _ => unreachable!(),
        }
    }

    fn send_font(&mut self) {
        let t = &self.state.text;
        let f = &t.font;
        let attrs = [
            f.size,
            f.weight.into(),
            f.style.into(),
            f.stretch,
            f.caps.into(),
            t.kerning.into(),
            t.rendering.into(),
            t.letter_spacing.px,
            t.letter_spacing.em,
            t.word_spacing.px,
            t.word_spacing.em,
        ];
        let names = f.family_list();
        let mut rec = vec![0.; 9 + names.len()];
        let n = ffi::canvas_font_command(
            &attrs,
            names.as_bytes(),
            self.state.font_sent.as_deref().unwrap_or_default(),
            &mut rec,
        )
        .unwrap();
        assert!(n >= 0);
        if n > 0 {
            rec.truncate(n as usize);
            self.op(Op::Font, &rec);
            self.state.font_sent = Some(Arc::from(rec));
        }
    }

    fn draw_text(&mut self, op: Op, text: &str, x: f64, y: f64, max_width: Option<f64>) {
        let m = max_width.unwrap_or_default();
        if !ffi::canvas_text_drawable(x, y, m, max_width.is_some(), self.paints()).unwrap() {
            return;
        }
        let text = font::prepare(text);
        let raw = self.measure_raw(&text);
        let t = &self.state.text;
        let mut rec = vec![0.; 4];
        assert!(ffi::canvas_position(
            &raw.to_array(),
            x,
            y,
            m,
            max_width.is_some(),
            self.rtl(),
            t.align.into(),
            t.baseline.into(),
            &mut rec,
        )
        .unwrap());
        self.send_font();
        text_operands(&text, &mut rec);
        self.op(op, &rec);
    }
}
