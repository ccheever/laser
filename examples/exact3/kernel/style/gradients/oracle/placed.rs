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
        assert!(
            g[5] != 2,
            "index out of bounds: the len is 0 but the index is 0"
        );
        let mut ramp = Gradient {
            kind: self.kind,
            repeating: false,
            interpolation: self.interpolation,
            stops: out[..n]
                .iter()
                .map(|&v| Stop {
                    at: f32::from_bits(v as u32),
                    unit: StopUnit::Percent,
                    color: self.stops[(v >> 32) as usize].color,
                })
                .collect(),
        };
        if g[5] == 1 {
            let resolved = ramp.resolved_with(dark, wide);
            let color = ColorValue::Fixed(Color(k::ks_grad_average(&pixels(&resolved)).unwrap()));
            ramp.interpolation = None;
            ramp.stops = [0., 100.]
                .map(|at| Stop {
                    at,
                    color,
                    unit: StopUnit::Percent,
                })
                .to_vec();
        }
        (ramp, geometric(&g))
    }
}
