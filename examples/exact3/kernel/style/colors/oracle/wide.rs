use laser_style as k;
fn unpack(v: &[u64]) -> Wide {
    use exact_color::Space::*;
    let spaces = [
        Srgb,
        SrgbLinear,
        DisplayP3,
        DisplayP3Linear,
        A98Rgb,
        ProphotoRgb,
        Rec2020,
        XyzD50,
        XyzD65,
        Lab,
        Lch,
        Oklab,
        Oklch,
        Rec2100Pq,
        Rec2100Hlg,
        Rec2100Linear,
        Hsl,
        Hwb,
    ];
    Wide {
        space: spaces[(v[4] & 255) as usize],
        c: std::array::from_fn(|i| f64::from_bits(v[i])),
        alpha: f64::from_bits(v[3]),
        missing: std::array::from_fn(|i| v[4] & (1 << (8 + i)) != 0),
    }
}
fn pack(c: Wide) -> [u64; 5] {
    let [r, g, b] = c.c.map(f64::to_bits);
    let mut flags = c.space as u64;
    for (i, yes) in c.missing.into_iter().enumerate() {
        flags |= (yes as u64) << (8 + i)
    }
    [r, g, b, c.alpha.to_bits(), flags]
}
fn clip(c: Wide) -> Color {
    Color(k::ks_wide_clip(&pack(c)).unwrap())
}
impl WideValue {
    pub fn half(&self, dark: bool) -> Wide {
        if k::ks_wide_half(dark, self.dark.is_some()).unwrap() {
            self.dark.unwrap()
        } else {
            self.light
        }
    }
    pub fn fallback(&self) -> ColorValue {
        match self.dark {
            Some(d) => ColorValue::LightDark(clip(self.light), clip(d)),
            None => ColorValue::Fixed(clip(self.light)),
        }
    }
}
pub fn parse_written(text: &str) -> Option<ColorValue> {
    intern(text, true)
}
pub fn parse_wide(text: &str) -> Option<ColorValue> {
    intern(text, false)
}
fn intern(text: &str, legacy: bool) -> Option<ColorValue> {
    let mut v = [0; 11];
    let text = Color::k_css(|dst| k::ks_wide_parse(text.as_bytes(), legacy, &mut v, dst).unwrap())?;
    let callback = AVAILABLE.get();
    let mut step = 0;
    loop {
        step = k::ks_wide_request(callback.is_some(), v[0] & 1 != 0, step).unwrap();
        match step {
            1 | 2 => {
                if !callback.unwrap()(&unpack(&v[if step == 1 { 1 } else { 6 }..])) {
                    return None;
                }
            }
            3 => break,
            _ => return None,
        }
    }
    table().ok()?.intern(&text, &v).map(ColorValue::Wide)
}
