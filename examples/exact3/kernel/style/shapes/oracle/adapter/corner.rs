use laser_style as k;
impl CornerShape {
    fn words(&self) -> [u64; 4] {
        self.0.map(|v| match v {
            Corner::Superellipse(x) => x.to_bits() as u64,
            Corner::AppleContinuous => 1 << 32,
        })
    }
    pub fn check(css: &str) -> Result<Self, &'static str> {
        u32::try_from(css.len()).map_err(|_| "CSS exceeds the K slice limit")?;
        static MESSAGES: [std::sync::OnceLock<String>; 4] =
            [const { std::sync::OnceLock::new() }; 4];
        let mut words = [0; 4];
        let code = k::ks_corner_shape_check(css.as_bytes(), &mut words).unwrap();
        if code == 0 {
            return Ok(Self::unpack(words));
        }
        Err(MESSAGES[code as usize - 1]
            .get_or_init(|| crate::shape::text(|dst| k::ks_corner_error(code, dst).unwrap())))
    }
    fn unpack(words: [u64; 4]) -> Self {
        let order = k::ks_corner_view(&words).unwrap();
        Self([order.tl, order.tr, order.br, order.bl].map(|index| {
            let item = k::ks_corner_at(&words, index).unwrap();
            match item.tag {
                0 => Corner::Superellipse(f32::from_bits(item.exponentBits)),
                1 => Corner::AppleContinuous,
                _ => unreachable!(),
            }
        }))
    }
    pub fn parse(css: &str) -> Option<Self> {
        u32::try_from(css.len()).ok()?;
        let state = *SESSION.lock().unwrap();
        let mut words = [0; 4];
        k::ks_corner_dispatch(&state, cfg!(target_arch = "wasm32"), css.as_bytes(), &mut words)
            .unwrap()
            .then(|| Self::unpack(words))
    }
    pub fn css(&self) -> String {
        crate::shape::text(|dst| k::ks_corner_shape_css(&self.words(), dst).unwrap())
    }
    pub fn is_round(&self) -> bool {
        k::ks_corner_shape_is_round(&self.words()).unwrap()
    }
    pub fn is_apple_continuous(&self) -> bool {
        k::ks_corner_shape_is_apple_continuous(&self.words()).unwrap()
    }
}
pub fn apple_radius_limit(width: f32, height: f32) -> f32 {
    f32::from_bits(
        k::ks_corner_apple_radius_limit(
            width.to_bits(),
            height.to_bits(),
            cfg!(target_arch = "aarch64"),
        )
        .unwrap(),
    )
}
pub fn outline(rect: (f32, f32, f32, f32), radii: [(f32, f32); 4], shape: &CornerShape) -> Path {
    draw(rect, radii, None, shape)
}
pub fn inner_outline(
    rect: (f32, f32, f32, f32),
    radii: [(f32, f32); 4],
    widths: [f32; 4],
    shape: &CornerShape,
) -> Path {
    draw(rect, radii, Some(widths), shape)
}
fn draw(
    (x, y, w, h): (f32, f32, f32, f32),
    radii: [(f32, f32); 4],
    widths: Option<[f32; 4]>,
    shape: &CornerShape,
) -> Path {
    let mut a = [0.; 16];
    a[..4].copy_from_slice(&[x, y, w, h]);
    for (i, (rx, ry)) in radii.into_iter().enumerate() {
        a[4 + 2 * i] = rx;
        a[5 + 2 * i] = ry;
    }
    if let Some(v) = widths {
        a[12..].copy_from_slice(&v)
    }
    let mut r = [0; 2723];
    let bits = a.map(f32::to_bits);
    let n = if widths.is_some() {
        k::ks_corner_inner_outline(&bits, &shape.words(), &mut r)
    } else {
        k::ks_corner_outline(&bits, &shape.words(), &mut r)
    }
    .unwrap() as usize;
    Path(
        r[..n * 7]
            .chunks_exact(7)
            .map(|v| match v[0] {
                1 => Seg::Move(f32::from_bits(v[5]), f32::from_bits(v[6])),
                2 => Seg::Line(f32::from_bits(v[5]), f32::from_bits(v[6])),
                4 => Seg::Close,
                _ => unreachable!(),
            })
            .collect(),
    )
}

pub(crate) static SESSION: std::sync::Mutex<k::KsGrammar> =
    std::sync::Mutex::new(k::KsGrammar { flags: 0 });

pub fn link() {
    let mut state = SESSION.lock().unwrap();
    *state = k::ks_corner_register(&state).unwrap();
    assert_ne!(state.flags, 0);
}

impl Default for CornerShape {
    fn default() -> Self {
        let mut words = [0; 4];
        assert!(k::ks_corner_shape_default(&mut words).unwrap());
        Self::unpack(words)
    }
}
