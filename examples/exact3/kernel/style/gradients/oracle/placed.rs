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
        .map(|n| u32::try_from(n).expect("gradient placement exceeds the K stop table") as usize)
        .unwrap();
        if n > out.len() {
            out.resize(n, 0);
            n = k::ks_grad_place(
                self.repeating,
                &mut positions(&self.stops),
                &mut g,
                &mut out,
            )
            .map(|n| {
                u32::try_from(n).expect("gradient placement exceeds the K stop table") as usize
            })
            .unwrap();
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
            if action == 4 {
                panic!("index out of bounds: the len is 0 but the index is 0")
            }
            if action == 2 {
                let code = self.method(dark, wide);
                let mut selected = self.capture(dark, wide, true, code);
                assert!(k::ks_grad_place_positions(
                    &points[..result as u32 as usize],
                    &mut selected
                )
                .unwrap());
                resolved = Some(Self::project_pixels(code, &selected));
                continue;
            }
            let source = k::KsGradient {
                repeating: u32::from(self.repeating),
                kind: packed_kind(self.kind)[0],
                stops: u32::try_from(self.stops.len()).unwrap(),
                interpolation: method_code(self.interpolation),
            };
            let layer = k::ks_grad_placed_layer(source, result).unwrap();
            assert!(layer.repeating <= 1 && layer.kind == source.kind);
            let ramp = Gradient {
                kind: self.kind,
                repeating: layer.repeating != 0,
                interpolation: if layer.interpolation == 0 {
                    None
                } else {
                    assert_eq!(layer.interpolation, source.interpolation);
                    self.interpolation
                },
                stops: (0..layer.stops as usize)
                    .map(|i| Stop {
                        at: f32::from_bits(points[i]),
                        unit: StopUnit::Percent,
                        color: from_packed(tags[i], payloads[i]),
                    })
                    .collect(),
            };
            return (ramp, geometric(&g));
        }
    }
}
