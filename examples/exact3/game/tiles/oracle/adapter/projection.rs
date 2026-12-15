// Accessors for private collision fields, installed only in the scratch copy.
impl Placed {
    pub fn tile_words(&self) -> ([u64; 17], u32) {
        let mut buf = [0; 17];
        buf[1] = self.radius.to_bits();
        let mut set = |i: usize, v: W| {
            buf[i..i + 3].copy_from_slice(&[v.x.to_bits(), v.y.to_bits(), v.z.to_bits()])
        };
        buf[0] = match self.core {
            Core::Point(p) => {
                set(2, p);
                0
            }
            Core::Segment(p, q) => {
                set(2, p);
                set(5, q);
                1
            }
            Core::Box { c, axes, half } => {
                set(2, c);
                set(5, axes[0]);
                set(8, axes[1]);
                set(11, axes[2]);
                set(14, half);
                2
            }
            Core::Triangle(t, _) => {
                set(2, t[0]);
                set(5, t[1]);
                set(8, t[2]);
                3
            }
        };
        (buf, self.seeds())
    }
}
impl Touch {
    pub fn tile_touch(distance: f32, point: Vec3, normal: Vec3, depth: f32, exact: bool) -> Self {
        Self {
            distance,
            point,
            normal,
            depth,
            exact,
        }
    }
}

// Use the engine's diagnostic renderer after K has selected a refusal.
impl Touch {
    pub fn tile_refusal(code: u32, p: Vec3, d: Vec3, max: f32) -> ! {
        match code {
            308 => crate::refusal::ray_origin(p.x, p.y, p.z),
            309 => crate::refusal::ray_max(max),
            310 => crate::refusal::ray_direction(d.x, d.y, d.z),
            _ => unreachable!(),
        }
    }
}
