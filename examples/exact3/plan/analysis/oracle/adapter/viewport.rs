use exact_plan::Value;
include!("facts.rs");
fn run(op: u32, b: &[u8]) -> Vec<u8> {
    super::call(super::pa_viewport, op, b)
}
fn keyword(id: u8, x: u8) -> &'static str {
    super::keyword(&run(6, &[id, x]), KEYWORDS)
}
impl Posture {
    pub fn from_bits(bits: u32) -> Self {
        POSTURES[run(8, &bits.to_le_bytes())[0] as usize]
    }
    pub fn from_keyword(s: &str) -> Option<Self> {
        POSTURES.get(super::word(&run(7, s.as_bytes()))).copied()
    }
}
impl Fold {
    pub const FLAT: Self = Self {
        posture: Posture::Continuous,
        cols: 1,
        rows: 1,
    };
    pub fn validate(self) -> Result<(), InvalidViewport> {
        let s = [self.cols.to_le_bytes(), self.rows.to_le_bytes()].concat();
        (run(5, &s)[0] != 0).then_some(()).ok_or(InvalidViewport)
    }
}
impl Default for Fold {
    fn default() -> Self {
        Viewport::default().fold
    }
}
impl Preferences {
    pub const NONE: Self = Self {
        reduced_motion: false,
        reduced_transparency: false,
        contrast: Contrast::NoPreference,
        dark: false,
        pointer: Pointer::Fine,
        hover: Hover::Hover,
        gamut: Gamut::Srgb,
        high_dynamic_range: false,
        display_mode: DisplayMode::Standalone,
        bold_text: false,
        update: Update::Fast,
    };
    pub fn bits(self) -> u32 {
        u32::from_le_bytes(run(1, &pref(self)).try_into().unwrap())
    }
    pub fn from_bits(bits: u32) -> Self {
        let d = run(0, &bits.to_le_bytes());
        Self {
            reduced_motion: d[0] != 0,
            reduced_transparency: d[1] != 0,
            contrast: CONTRASTS[d[2] as usize],
            dark: d[3] != 0,
            pointer: POINTERS[d[4] as usize],
            hover: HOVERS[d[5] as usize],
            gamut: GAMUTS[d[6] as usize],
            high_dynamic_range: d[7] != 0,
            display_mode: DISPLAYMODES[d[8] as usize],
            bold_text: d[9] != 0,
            update: UPDATES[d[10] as usize],
        }
    }
    pub fn color_scheme(self) -> &'static str {
        keyword(12, self.dark as u8)
    }
}
fn decode(b: &[u8]) -> Viewport {
    let f = |i: usize| f64::from_bits(super::bits(&b[i..]));
    Viewport {
        width: f(0),
        height: f(8),
        device_pixel_ratio: (b[32] != 0).then_some(f(16)),
        keyboard_height: f(24),
        preferences: Preferences::from_bits(super::read_word(&b[33..])),
        fold: Fold {
            posture: POSTURES[b[37] as usize],
            cols: super::read_word(&b[38..]),
            rows: super::read_word(&b[42..]),
        },
    }
}
impl Default for Viewport {
    fn default() -> Self {
        decode(&run(9, &[]))
    }
}
impl Viewport {
    pub fn sized(width: f64, height: f64) -> Self {
        decode(&run(
            9,
            &[width.to_le_bytes(), height.to_le_bytes()].concat(),
        ))
    }
    pub fn validate(self) -> Result<(), InvalidViewport> {
        (run(4, &view(self))[0] != 0)
            .then_some(())
            .ok_or(InvalidViewport)
    }
    pub fn field(self, name: &str) -> Option<Value> {
        let mut b = view(self);
        b.extend(name.as_bytes());
        super::value(&run(2, &b))
    }
}
pub fn even_segments(x: f64, y: f64, c: u32, r: u32, gap: f64) -> Result<Vec<[f64; 4]>, String> {
    let mut input = grid(x, y, c, r, gap);
    let mut out = Vec::new();
    loop {
        let d = run(if cfg!(pa_overflow_checks) { 10 } else { 3 }, &input);
        if d[0] == 1 {
            return Err(String::from_utf8(d[1..].into()).unwrap());
        }
        assert_eq!((d.len() - 1) % 32, 0);
        out.extend(
            d[1..]
                .chunks_exact(32)
                .map(|a| std::array::from_fn(|i| f64::from_bits(super::bits(&a[i * 8..])))),
        );
        if d[0] == 0 {
            return Ok(out);
        }
        assert_eq!(d[0], 2);
        input.truncate(32);
        input.extend(u64::try_from(out.len()).unwrap().to_le_bytes());
    }
}
