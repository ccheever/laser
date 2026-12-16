fn rendered(mut write: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut bytes = vec![0; 128];
    let n = write(&mut bytes) as usize;
    assert_ne!(n, usize::MAX);
    if n > bytes.len() {
        bytes.resize(n, 0);
        assert_eq!(write(&mut bytes) as usize, n);
    }
    bytes.truncate(n);
    String::from_utf8(bytes).unwrap()
}
pub fn color_css(out: &mut String, color: ColorValue) {
    color_text(out, color, ColorText::Css)
}
pub fn color_text(out: &mut String, color: ColorValue, mode: ColorText) {
    let [tag, a, b, c, d] = authored(color);
    let value = k::ks_color_pack(tag, a, b, c, d).unwrap();
    let reference = source_text(color, mode);
    out.push_str(&rendered(|dst| {
        k::ks_gradient_color_text(tag, value.bits, reference.as_bytes(), dst).unwrap()
    }))
}
fn formatted(layers: &[Gradient], mode: ColorText) -> String {
    let headers: Vec<_> = layers.iter().flat_map(layer_header).collect();
    let points: Vec<_> = layers.iter().flat_map(|g| positions(&g.stops)).collect();
    let mut colors = String::new();
    let lengths: Vec<_> = layers
        .iter()
        .flat_map(|g| &g.stops)
        .map(|s| {
            let first = colors.len();
            color_text(&mut colors, s.color, mode);
            (colors.len() - first) as u32
        })
        .collect();
    rendered(|dst| {
        k::ks_gradient_text(&headers, &points, &lengths, colors.as_bytes(), dst).unwrap()
    })
}
impl BackgroundImage {
    pub fn css(&self) -> String {
        formatted(&self.0, ColorText::Css)
    }
    pub fn wire(&self) -> String {
        formatted(&self.0, ColorText::Wire)
    }
}
impl Gradient {
    pub fn css(&self) -> String {
        formatted(std::slice::from_ref(self), ColorText::Css)
    }
    pub fn wire(&self) -> String {
        formatted(std::slice::from_ref(self), ColorText::Wire)
    }
    pub fn is_scheme_aware(&self) -> bool {
        for s in &self.stops {
            let pair = match s.color {
                ColorValue::Wide(id) => {
                    crate::style::wide::wide(id).is_some_and(|w| w.dark.is_some())
                }
                _ => false,
            };
            if k::ks_gradient_is_scheme_aware(authored(s.color)[0], pair).unwrap() {
                return true;
            }
        }
        false
    }
    fn method(&self, dark: bool, wide: Lookup<'_>) -> u32 {
        let rows: Vec<_> = self
            .stops
            .iter()
            .filter(|_| self.interpolation.is_none())
            .flat_map(|s| response(s, dark, wide, false))
            .collect();
        k::ks_gradient_interpolation(method_code(self.interpolation), dark, &rows).unwrap()
    }
    pub fn interpolation(&self, dark: bool) -> Option<exact_color::Interpolation> {
        let code = self.method(dark, &crate::style::wide::wide);
        if code == 0 {
            return None;
        }
        use exact_color::{HueMethod::*, MixSpace::*};
        Some(exact_color::Interpolation {
            space: [
                Srgb,
                SrgbLinear,
                DisplayP3,
                DisplayP3Linear,
                A98Rgb,
                ProphotoRgb,
                Rec2020,
                Lab,
                Oklab,
                XyzD50,
                XyzD65,
                Hsl,
                Hwb,
                Lch,
                Oklch,
            ][(code as u8 - 1) as usize],
            hue: [Shorter, Longer, Increasing, Decreasing][(code >> 8) as usize],
        })
    }
    fn samples(&self, dark: bool, wide: Lookup<'_>, code: u32) -> Vec<u64> {
        let rows: Vec<_> = self
            .stops
            .iter()
            .flat_map(|s| response(s, dark, wide, true))
            .collect();
        let size = k::ks_gradient_samples(code, dark, &rows, &mut []).unwrap() as usize;
        let mut output = vec![0; size];
        let n = k::ks_gradient_samples(code, dark, &rows, &mut output).unwrap() as usize;
        assert!(n <= size);
        output.truncate(n);
        output
    }
    pub fn resolved(&self, dark: bool) -> Vec<(f32, Color)> {
        self.resolved_with(dark, &crate::style::wide::wide)
    }
    pub fn resolved_with(&self, dark: bool, wide: Lookup<'_>) -> Vec<(f32, Color)> {
        self.samples(dark, wide, self.method(dark, wide))
            .chunks_exact(5)
            .map(|r| (f32::from_bits(r[0] as u32), Color((r[0] >> 32) as u32)))
            .collect()
    }
    pub fn interpolated(&self, dark: bool) -> Option<Vec<(f32, [f64; 3], f64)>> {
        let wide = &crate::style::wide::wide;
        let code = self.method(dark, wide);
        (code != 0).then(|| {
            self.samples(dark, wide, code)
                .chunks_exact(5)
                .map(|r| {
                    (
                        f32::from_bits(r[0] as u32),
                        std::array::from_fn(|i| f64::from_bits(r[i + 1])),
                        f64::from_bits(r[4]),
                    )
                })
                .collect()
        })
    }
}
