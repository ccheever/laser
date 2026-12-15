use super::*;
impl Gradient {
    pub fn needs_box(&self) -> bool {
        k::ks_grad_needs_box(self.repeating, &positions(&self.stops)).unwrap()
    }
    pub fn placed(&self, width: f32, height: f32, dark: bool) -> (Self, Geometry) {
        self.placed_with(width, height, dark, &crate::style::wide::wide)
    }
    pub fn placed_with(
        &self,
        width: f32,
        height: f32,
        dark: bool,
        wide: Lookup<'_>,
    ) -> (Self, Geometry) {
        let mut g = self.placement(width, height);
        let mut out = vec![0; self.stops.len()];
        let mut n = k::ks_grad_place(
            self.repeating,
            &mut positions(&self.stops),
            &mut g,
            &mut out,
        )
        .unwrap() as usize;
        if n > out.len() {
            out.resize(n, 0);
            n = k::ks_grad_place(
                self.repeating,
                &mut positions(&self.stops),
                &mut g,
                &mut out,
            )
            .unwrap() as usize;
        }
        let source: Vec<_> = self
            .stops
            .iter()
            .map(|s| {
                let [tag, a, b, c, d] = authored(s.color);
                k::KsColorValue { tag, a, b, c, d }
            })
            .collect();
        let mut points = vec![0; n.max(2)];
        let mut tags = vec![0; points.len()];
        let mut payloads = vec![0; points.len()];
        let mut resolved = None;
        loop {
            let result = k::ks_grad_publish(
                g[5],
                &out[..n],
                &source,
                resolved.is_some(),
                resolved.as_deref().unwrap_or(&[]),
                &mut points,
                &mut tags,
                &mut payloads,
            )
            .unwrap();
            let action = result >> 32;
            let interpolation = match action {
                1 | 2 => self.interpolation,
                3 => None,
                4 => panic!("index out of bounds: the len is 0 but the index is 0"),
                _ => panic!("invalid K gradient"),
            };
            let ramp = Gradient {
                kind: self.kind,
                repeating: false,
                interpolation,
                stops: (0..result as u32 as usize)
                    .map(|i| Stop {
                        at: f32::from_bits(points[i]),
                        unit: StopUnit::Percent,
                        color: from_packed(tags[i], payloads[i]),
                    })
                    .collect(),
            };
            if action != 2 {
                return (ramp, geometric(&g));
            }
            resolved = Some(pixels(&ramp.resolved_with(dark, wide)));
        }
    }
}
fn from_packed(tag: u32, x: u64) -> ColorValue {
    use ColorValue::*;
    match tag {
        0 => Fixed(Color(x as u32)),
        1 => LightDark(Color(x as u32), Color((x >> 32) as u32)),
        2 => Role(x as u8),
        3 => Platform(x as u16),
        4 => Wide(x as u16),
        5 => Moving(
            [x as i16, (x >> 16) as i16, (x >> 32) as i16],
            (x >> 48) as u8,
        ),
        6 => Profiled(x as u16),
        _ => unreachable!(),
    }
}
