fn rendered(mut write: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut bytes = vec![0; 128];
    let n = usize::try_from(
        u32::try_from(write(&mut bytes)).expect("gradient output exceeds the K byte buffer"),
    )
    .unwrap();
    if n > bytes.len() {
        bytes.resize(n, 0);
        assert_eq!(write(&mut bytes), n as u64);
    }
    bytes.truncate(n);
    String::from_utf8(bytes).unwrap()
}
pub fn color_css(out: &mut String, color: ColorValue) {
    color_text(out, color, ColorText::Css)
}
pub fn color_text(out: &mut String, color: ColorValue, mode: ColorText) {
    let paint = Paint::session(color, None);
    out.push_str(&rendered(|dst| {
        k::ks_grad_reference(
            packed(color),
            &paint.rows,
            paint.pool.as_bytes(),
            mode == ColorText::Wire,
            neutral(),
            roles::gradient_live(),
            dst,
        )
        .unwrap()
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
            u32::try_from(colors.len() - first).unwrap()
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
    fn capture(
        &self,
        dark: bool,
        wide: Lookup<'_>,
        decided: bool,
        code: u32,
    ) -> Vec<k::KsRampStop> {
        let n = self.stops.len();
        let mut rows = Vec::with_capacity(n.checked_mul(12).unwrap());
        let mut ids = Vec::with_capacity(n);
        for s in &self.stops {
            ids.push(authored(s.color)[1]);
            rows.extend(response(s, dark, wide, decided, session_pixel));
        }
        let mut stops = vec![k::KsRampStop::default(); n];
        assert_eq!(
            k::ks_grad_capture(code, dark, decided, &rows, &ids, &mut stops).unwrap(),
            u32::try_from(n).unwrap()
        );
        stops
    }
    fn method(&self, dark: bool, wide: Lookup<'_>) -> u32 {
        let code = method_code(self.interpolation);
        let stops = if self.interpolation.is_none() {
            self.capture(dark, wide, false, code)
        } else {
            Vec::new()
        };
        k::ks_grad_route(code, &stops).unwrap()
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
    pub fn resolved(&self, dark: bool) -> Vec<(f32, Color)> {
        self.resolved_with(dark, &crate::style::wide::wide)
    }
    pub fn resolved_with(&self, dark: bool, wide: Lookup<'_>) -> Vec<(f32, Color)> {
        let code = self.method(dark, wide);
        let stops = self.capture(dark, wide, true, code);
        Self::project_pixels(code, &stops)
            .into_iter()
            .map(|r| (f32::from_bits(r as u32), Color((r >> 32) as u32)))
            .collect()
    }
    fn project_pixels(code: u32, stops: &[k::KsRampStop]) -> Vec<u64> {
        let size = k::ks_grad_pixels(code, stops, &mut [], &mut []).unwrap();
        let n = usize::try_from(u32::try_from(size).unwrap()).unwrap();
        let mut scratch = vec![0; u32::try_from(n).unwrap().checked_mul(5).unwrap() as usize];
        let mut pixels = vec![0; n];
        assert_eq!(
            k::ks_grad_pixels(code, stops, &mut scratch, &mut pixels).unwrap(),
            size
        );
        pixels
    }
    pub fn interpolated(&self, dark: bool) -> Option<Vec<(f32, [f64; 3], f64)>> {
        let wide = &crate::style::wide::wide;
        let code = self.method(dark, wide);
        (code != 0).then(|| {
            let stops = self.capture(dark, wide, true, code);
            let size = k::ks_grad_linear(code, &stops, &mut []).unwrap();
            let n = u32::try_from(size).unwrap().checked_mul(5).unwrap();
            let mut output = vec![0; n as usize];
            assert_eq!(k::ks_grad_linear(code, &stops, &mut output).unwrap(), size);
            output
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
