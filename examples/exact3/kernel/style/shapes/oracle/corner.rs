use laser_style as k;
impl CornerShape {
    fn words(&self) -> [u64; 4] {
        self.0.map(|v| match v {
            Corner::Superellipse(x) => x.to_bits() as u64,
            Corner::AppleContinuous => 1 << 32,
        })
    }
    pub fn check(css: &str) -> Result<Self, &'static str> {
        let mut words = [0; 4];
        match k::ks_corner_shape_check(css.as_bytes(),&mut words).unwrap(){
        0=>Ok(Self(words.map(|v|if v==1<<32 {Corner::AppleContinuous}else{Corner::Superellipse(f32::from_bits(v as u32))}))),
        1=>Err("superellipse( needs its )"),
        2=>Err("one to four corner shapes"),
        3=>Err("round, squircle, square, bevel, scoop, notch, superellipse(<number>) or -exact-continuous"),
        4=>Err("superellipse() takes a number, infinity or -infinity"),
        _=>unreachable!(),
        }
    }
    pub fn css(&self) -> String {
        crate::shape::text(|dst| k::ks_corner_shape_css(&self.words(), dst).unwrap())
    }
    pub fn is_round(&self) -> bool {
        k::ks_corner_shape_kind(&self.words()).unwrap() == 1
    }
    pub fn is_apple_continuous(&self) -> bool {
        k::ks_corner_shape_kind(&self.words()).unwrap() == 2
    }
}
pub fn apple_radius_limit(width: f32, height: f32) -> f32 {
    f32::from_bits(k::ks_apple_radius_limit(width.to_bits(), height.to_bits()).unwrap())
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
    let n = k::ks_outline(
        &a.map(f32::to_bits),
        &shape.words(),
        widths.is_some(),
        &mut r,
    )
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
