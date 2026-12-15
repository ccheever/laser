use port_canvas::ffi;
impl Default for Font {
    fn default() -> Self {
        let mut out = vec![0; 64];
        let n = ffi::canvas_default_font(&mut out).unwrap();
        unpack(out, n).unwrap()
    }
}
impl Font {
    fn render(&self, families: bool) -> String {
        let mut data = vec![self.style, self.caps];
        data.extend(self.weight.to_le_bytes());
        data.extend(self.stretch.to_le_bytes());
        data.extend(self.size.to_le_bytes());
        data.extend((u32::try_from(self.families.len()).expect("length exceeds u32")).to_le_bytes());
        for family in &self.families {
            data.extend((u32::try_from(family.len()).expect("length exceeds u32")).to_le_bytes());
            data.extend(family.as_bytes());
        }
        let mut out = vec![0; data.len() * 2 + 80];
        let size = ffi::canvas_serialize_font(&data, families, &mut out).unwrap();
        out.truncate(size as usize);
        String::from_utf8(out).unwrap()
    }
    /// CSS shorthand.
    pub fn serialize(&self) -> String {
        self.render(false)
    }
    /// Comma-separated names.
    pub fn family_list(&self) -> String {
        self.render(true)
    }
}
/// Read CSS length.
pub fn length_px(t: &str, allow_percent: bool) -> Option<f64> {
    let v = ffi::canvas_length_px(t.as_bytes(), allow_percent).unwrap();
    (!v.is_nan()).then_some(v)
}
/// Read CSS font.
pub fn parse(input: &str) -> Option<Font> {
    let mut out = vec![0; 5 * input.len() + 64];
    let size = ffi::canvas_parse_font(input.as_bytes(), &mut out).unwrap();
    unpack(out, size)
}
fn unpack(mut out: Vec<u8>, size: u32) -> Option<Font> {
    if size == 0 {
        return None;
    }
    out.truncate(size as usize);
    let number = |i| f64::from_le_bytes(out[i..i + 8].try_into().unwrap());
    let word = |i| u32::from_le_bytes(out[i..i + 4].try_into().unwrap());
    let mut i = 24;
    let families = (0..word(20))
        .map(|_| {
            let n = word(i) as usize;
            i += 4 + n;
            String::from_utf8(out[i - n..i].to_vec()).unwrap()
        })
        .collect();
    Some(Font {
        style: out[0],
        caps: out[1],
        weight: u16::from_le_bytes([out[2], out[3]]),
        stretch: number(4),
        size: number(12),
        families,
    })
}
impl TextEngine for Estimate {
    fn measure(&self, r: &TextRun<'_>) -> RawMetrics {
        let mut dst = [0.; 11];
        assert!(ffi::canvas_measure(
            r.text.as_bytes(),
            r.font.size,
            r.letter_spacing,
            r.word_spacing,
            &mut dst
        )
        .unwrap());
        RawMetrics::from_slice(&dst)
    }
}
/// Return baseline offset.
pub fn baseline_shift(r: &RawMetrics, b: u8) -> f64 {
    ffi::canvas_baseline_shift(&r.to_array(), b as u32).unwrap()
}
/// Return horizontal offset fraction.
pub fn align_fraction(a: u8, rtl: bool) -> f64 {
    ffi::canvas_align_fraction(a as u32, rtl).unwrap()
}
/// Compute aligned metrics.
pub fn metrics(raw: &RawMetrics, align: u8, baseline: u8, rtl: bool) -> TextMetrics {
    let mut a = [0.; 12];
    assert!(
        ffi::canvas_metrics(&raw.to_array(), align.into(), baseline.into(), rtl, &mut a).unwrap()
    );
    let [width, actual_bounding_box_left, actual_bounding_box_right, font_bounding_box_ascent, font_bounding_box_descent, actual_bounding_box_ascent, actual_bounding_box_descent, em_height_ascent, em_height_descent, hanging_baseline, alphabetic_baseline, ideographic_baseline] =
        a;
    TextMetrics {
        width,
        actual_bounding_box_left,
        actual_bounding_box_right,
        font_bounding_box_ascent,
        font_bounding_box_descent,
        actual_bounding_box_ascent,
        actual_bounding_box_descent,
        em_height_ascent,
        em_height_descent,
        hanging_baseline,
        alphabetic_baseline,
        ideographic_baseline,
    }
}
/// Prepare a run.
pub fn prepare(text: &str) -> String {
    let mut out = vec![0; text.len()];
    assert!(ffi::canvas_prepare_text(text.as_bytes(), &mut out).unwrap());
    String::from_utf8(out).unwrap()
}
