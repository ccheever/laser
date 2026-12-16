use laser_style as k;
pub(super) use reclaim::thread as profile_thread;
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
impl WideValue {
    pub fn half(&self, dark: bool) -> Wide {
        if k::ks_wide_appearance(dark, self.dark.is_some()).unwrap() {
            self.dark.unwrap()
        } else {
            self.light
        }
    }
    pub fn fallback(&self) -> ColorValue {
        let mut words = [0; 11];
        words[1..6].copy_from_slice(&pack(self.light));
        if let Some(d) = self.dark {
            words[0] = 1;
            words[6..].copy_from_slice(&pack(d));
        }
        let c = k::ks_wide_fallback(&words).unwrap();
        match c.tag {
            0 => ColorValue::Fixed(Color(c.bits as u32)),
            1 => ColorValue::LightDark(Color(c.bits as u32), Color((c.bits >> 32) as u32)),
            _ => unreachable!(),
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
    let text = Color::k_input(text, false)?;
    let mut v = [0; 11];
    let text = Color::k_css(|dst| k::ks_wide_parse(text.as_bytes(), legacy, &mut v, dst).unwrap())?;
    let callback = AVAILABLE.get();
    let mut answers = [0u8; 2];
    let mut n = 0;
    loop {
        let step = k::ks_wide_next(callback.is_some(), &answers[..n], &v).unwrap();
        match step {
            1 | 6 => {
                answers[n] = callback.unwrap()(&unpack(&v[step as usize..])) as u8;
                n += 1;
            }
            3 => break,
            _ => return None,
        }
    }
    table().ok()?.intern(&text, &v).map(ColorValue::Wide)
}
