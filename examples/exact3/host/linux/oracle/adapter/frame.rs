use crate::k;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub(crate) fn values(self) -> [i32; 4] {
        [self.x, self.y, self.w, self.h]
    }
    fn unpack(v: &[i32]) -> Self {
        Self {
            x: v[0],
            y: v[1],
            w: v[2],
            h: v[3],
        }
    }
    pub fn snap(x: f32, y: f32, w: f32, h: f32) -> Self {
        let mut a = [0; 4];
        assert!(k::lx_snap(x, y, w, h, &mut a).unwrap());
        Self::unpack(&a)
    }
    fn op(self, v: [i32; 4], inset: bool) -> Self {
        let mut a = [0; 4];
        let [x, y, w, h] = v;
        assert!(k::lx_rect(&[self.x, self.y, self.w, self.h, x, y, w, h], inset, &mut a).unwrap());
        Self::unpack(&a)
    }
    pub fn intersect(self, r: Rect) -> Self {
        self.op(r.values(), false)
    }
    pub fn inset(self, widths: [i32; 4]) -> Self {
        self.op(widths, true)
    }
    pub fn is_empty(self) -> bool {
        k::lx_empty(self.w, self.h).unwrap()
    }
    pub fn contains(self, x: i32, y: i32) -> bool {
        match k::lx_contains_status(self.x, self.y, self.w, self.h, x, y).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("rectangle edge overflow"),
        }
    }
}
pub fn opaque(rgba: u32) -> u32 {
    k::lx_opaque(rgba).unwrap()
}
pub fn faded(rgba: u32, alpha: u32) -> u32 {
    u32::try_from(k::lx_fade_checked(rgba, alpha).unwrap()).expect("alpha overflow")
}
pub type Radii = [(i32, i32); 4];
pub const SQUARE: Radii = [(0, 0); 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    pub rect: Rect,
    pub round: Option<(Rect, Radii)>,
}
impl Clip {
    pub fn to(rect: Rect) -> Self {
        Self { rect, round: None }
    }
    pub fn within(self, r: Rect) -> Self {
        Self {
            rect: self.rect.intersect(r),
            ..self
        }
    }
    fn pack(self, rect: Rect, radii: Radii, widths: [i32; 4]) -> [i32; 33] {
        let mut a = [0; 33];
        let mut shape = |at: usize, r: Rect, c: Radii| {
            a[at..at + 4].copy_from_slice(&r.values());
            for (i, (x, y)) in c.into_iter().enumerate() {
                a[at + 4 + i * 2] = x;
                a[at + 5 + i * 2] = y;
            }
        };
        shape(0, rect, radii);
        if let Some((r, c)) = self.round {
            shape(21, r, c);
        }
        a[20] = self.round.is_some() as i32;
        a[12..16].copy_from_slice(&widths);
        a[16..20].copy_from_slice(&self.rect.values());
        a
    }
}
pub fn inner(rect: Rect, radii: Radii, widths: [i32; 4]) -> (Rect, Radii) {
    let mut a = [0; 12];
    assert!(k::lx_inner(&Clip::to(rect).pack(rect, radii, widths), &mut a).unwrap());
    (
        Rect::unpack(&a),
        std::array::from_fn(|i| (a[4 + i * 2], a[5 + i * 2])),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}
impl Frame {
    pub fn new(width: u32, height: u32, ground: u32) -> Self {
        let mut pixels =
            vec![0; u32::try_from(k::lx_pixels_needed(width, height).unwrap()).unwrap() as usize];
        assert!(k::lx_new(&mut pixels, width, height, ground).unwrap());
        Self {
            width,
            height,
            pixels,
        }
    }
    pub fn bounds(&self) -> Rect {
        let mut rect = [0; 4];
        assert!(k::lx_frame_bounds(self.width, self.height, &mut rect).unwrap());
        Rect::unpack(&rect)
    }
    pub fn pixel(&self, x: i32, y: i32) -> Option<u32> {
        let p = k::lx_pixel(&self.pixels, self.width, self.height, x, y).unwrap();
        assert_ne!(p, 1 << 33, "pixel outside backing storage");
        (p != 0).then_some(p as u32)
    }
    fn draw(&mut self, op: u32, s: [i32; 33], colours: [u32; 4]) {
        assert!(k::lx_raster(&mut self.pixels, self.width, self.height, op, &s, &colours).unwrap());
    }
    pub fn fill(&mut self, r: Rect, c: Radii, clip: Clip, rgba: u32) {
        self.draw(0, clip.pack(r, c, [0; 4]), [rgba; 4])
    }
    pub fn border(&mut self, r: Rect, c: Radii, widths: [i32; 4], colours: [u32; 4], clip: Clip) {
        self.draw(1, clip.pack(r, c, widths), colours)
    }
    pub fn invert(&mut self, r: Rect, c: Radii, clip: Clip) {
        self.draw(2, clip.pack(r, c, [0; 4]), [0; 4])
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: u32, clip: Clip, rgba: u32) {
        let args = clip.pack(
            Rect {
                x,
                y,
                ..Default::default()
            },
            SQUARE,
            [0; 4],
        );
        assert!(k::lx_draw_text(
            &mut self.pixels,
            self.width,
            self.height,
            &args,
            s.as_bytes(),
            scale as i32,
            rgba
        )
        .unwrap());
    }
    pub fn picture(&mut self, p: &Picture, r: Rect, clip: Clip) {
        assert!(k::lx_picture(
            &mut self.pixels,
            self.width,
            self.height,
            &clip.pack(r, SQUARE, [0; 4]),
            &p.pixels,
            p.width,
            p.height
        )
        .unwrap());
    }
    pub fn scaled(&self, scale: u32) -> Self {
        let count = u32::try_from(
            k::lx_scaled_count(self.pixels.len().try_into().unwrap(), scale).unwrap(),
        )
        .expect("scaled frame capacity");
        let width = u32::try_from(k::lx_scaled_size(self.width, scale).unwrap())
            .expect("scaled frame width");
        let height = u32::try_from(k::lx_scaled_size(self.height, scale).unwrap())
            .expect("scaled frame height");
        let mut pixels = vec![0; count as usize];
        assert!(k::lx_scaled(&self.pixels, self.width, self.height, scale, &mut pixels).unwrap());
        Self {
            width,
            height,
            pixels,
        }
    }
    pub fn ppm(&self) -> Vec<u8> {
        let mut dst = vec![
            0;
            u32::try_from(k::lx_ppm_room(self.pixels.len().try_into().unwrap()).unwrap())
                .expect("PPM capacity") as usize
        ];
        let n = k::lx_ppm(&self.pixels, self.width, self.height, &mut dst).unwrap();
        assert!(n > 0);
        dst.truncate(n as usize);
        dst
    }
}
