use laser_style as k;

fn project(
    own: &StyleProps,
    paragraph: bool,
    inherit: impl FnOnce(StyleMask, &mut dyn FnMut(&StyleProps, StyleMask)),
) -> [u64; 47] {
    let mut request = StyleMask::EMPTY;
    assert!(k::ks_from_style_rows_request(paragraph, &mut request.words).unwrap());
    let mut dst = [0; 47];
    assert!(k::ks_from_style_rows_take(paragraph, &[], &fields(own), &mut dst).unwrap());
    inherit(request, &mut |from, mask| {
        assert!(
            k::ks_from_style_rows_take(paragraph, &mask.words, &fields(from), &mut dst).unwrap()
        );
    });
    assert!(k::ks_from_style_rows_finish(paragraph, &mut dst).unwrap());
    dst
}

fn strut(v: &[u64; 47]) -> TextStyle {
    TextStyle {
        font_size: f32::from_bits(v[0] as u32),
        font_weight: v[1] as u16,
        font_style: crate::FontStyle::ALL[v[2] as usize],
        font_stretch: f32::from_bits(v[3] as u32),
        font_variations: crate::style::FontVariations::pt_rows(&v[23..23 + v[4] as usize]),
        font_optical_sizing: crate::FontOpticalSizing::ALL[v[5] as usize],
        font_family: v[6] as u16,
        line_height: (v[7] >> 32 != 0).then_some(f32::from_bits(v[7] as u32)),
        letter_spacing: f32::from_bits(v[8] as u32),
        font_variant_numeric: v[9] as u8,
        font_variant_ligatures: v[10] as u8,
        font_features: crate::style::FontFeatures::pt_rows(&v[31..31 + v[11] as usize]),
        bold_text: v[1] >> 32 != 0,
    }
}

impl FromStyleRows for TextStyle {
    fn from_style(s: &StyleProps) -> Self {
        Self::from_rows(s, |_, _| {})
    }
    fn from_rows(
        own: &StyleProps,
        inherit: impl FnOnce(StyleMask, &mut dyn FnMut(&StyleProps, StyleMask)),
    ) -> Self {
        strut(&project(own, false, inherit))
    }
}
impl FromStyleRows for Paragraph {
    fn from_style(s: &StyleProps) -> Self {
        Self::from_rows(s, |_, _| {})
    }
    fn from_rows(
        own: &StyleProps,
        inherit: impl FnOnce(StyleMask, &mut dyn FnMut(&StyleProps, StyleMask)),
    ) -> Self {
        let v = project(own, true, inherit);
        Self {
            markup: match v[14] >> 32 { 0 => Markup::None, _ => unreachable!() },
            strut: strut(&v),
            direction: crate::Direction::ALL[v[12] as usize],
            text_align: crate::TextAlign::ALL[v[13] as usize],
            line_clamp: v[14] as u32,
            text_overflow: crate::TextOverflow::ALL[v[15] as usize],
            overflow_wrap: OverflowWrap::ALL[v[16] as usize],
            white_space: WhiteSpace::ALL[v[17] as usize],
            text_wrap_style: crate::TextWrapStyle::ALL[v[18] as usize],
            text_indent: f32::from_bits(v[19] as u32),
            hyphens: crate::Hyphens::ALL[v[20] as usize],
            text_box_trim: TextBoxTrim::ALL[v[21] as usize],
            text_box_edge: crate::TextBoxEdge::ALL[v[22] as usize],
        }
    }
}

impl Default for Monospace {
    fn default() -> Self {
        let mut words = [0; 3];
        assert!(k::ks_pt_default_font(&mut words).unwrap());
        Self {
            advance_em: f32::from_bits(words[0]),
            line_height_em: f32::from_bits(words[1]),
            baseline_frac: f32::from_bits(words[2]),
        }
    }
}
impl Monospace {
    pub fn measure(
        &self,
        runs: &[TextRun<'_>],
        paragraph: &Paragraph,
        width: AxisOffer,
    ) -> TextMetrics {
        crate::pt::measure(self, runs, paragraph, width)
    }
}
