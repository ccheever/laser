use crate::{commands::Gradient, k::*};
use exact_canvas::geom::Matrix;
use exact_gpu_painter::{Allowance, Exhausted, Shade};
use std::sync::Arc;
type Rgba = [f32; 4];
#[derive(Clone, Copy)]
enum Kind {
    Linear { from: [f64; 2], to: [f64; 2] },
    Radial { from: [f64; 3], to: [f64; 3] },
    Conic { angle: f64, center: [f64; 2] },
}
impl Kind {
    fn q(self, m: Matrix) -> [u64; 15] {
        let mut q = [0; 15];
        match self {
            Self::Linear { from, to } => {
                q[0] = 30;
                q[1..3].copy_from_slice(&from.map(f64::to_bits));
                q[3..5].copy_from_slice(&to.map(f64::to_bits))
            }
            Self::Radial { from, to } => {
                q[0] = 31;
                q[1..4].copy_from_slice(&from.map(f64::to_bits));
                q[4..7].copy_from_slice(&to.map(f64::to_bits))
            }
            Self::Conic { angle, center } => {
                q[0] = 33;
                q[1] = angle.to_bits();
                q[2..4].copy_from_slice(&center.map(f64::to_bits))
            }
        }
        q[7..13].copy_from_slice(&m.operands().map(f64::to_bits));
        q
    }
    fn offset(self, m: Matrix, x: u32, y: u32) -> Option<f64> {
        let t = f64::from_bits(cp_offset(&self.q(m), x, y).unwrap());
        t.is_finite().then_some(t)
    }
}
struct Definition {
    kind: Kind,
    h: Vec<u64>,
    view: Option<(usize, Arc<[u64]>)>,
}
impl Definition {
    fn new(kind: Kind) -> Self {
        let mut h = vec![0; 512];
        cp_new(&mut h, 1, 1, false).unwrap();
        assert_eq!(cp_define(&mut h, &kind.q(Matrix::IDENTITY)).unwrap(), 0);
        Self {
            kind,
            h,
            view: None,
        }
    }
    fn add(&mut self, t: f64, c: Rgba) {
        while cp_add_stop(&mut self.h, t, &c.map(f32::to_bits)).unwrap() == 1000 {
            crate::translate::grow(&mut self.h).expect("gradient storage exhausted");
        }
    }
    fn paint(
        &mut self,
        m: Matrix,
        alpha: f32,
        left: &mut Allowance,
    ) -> Result<Gradient, Exhausted> {
        loop {
            match cp_paint(&mut self.h, left.0 as u64).unwrap() {
                1000 => crate::translate::grow(&mut self.h)?,
                0 => break,
                _ => return Err(Exhausted),
            }
        }
        left.0 = self.h[11] as usize;
        let addr = self.h[self.h[5] as usize + 11] as usize;
        if self.view.as_ref().map(|v| v.0) != Some(addr) {
            self.view = Some((addr, self.h[addr + 1..][..3 * self.h[addr] as usize].into()));
        }
        let mut q = self.kind.q(m);
        q[13] = alpha.to_bits() as u64;
        Ok(Gradient {
            q,
            stops: self.view.as_ref().unwrap().1.clone(),
            layer: false,
        })
    }
}
impl Gradient {
    fn color(&self, x: u32, y: u32) -> Rgba {
        self.eval(x, y, false)
    }
}
fn dither(x: u32, y: u32) -> f32 {
    cp_dither(x, y).unwrap()
}
fn unit_angle(x: f32, y: f32) -> f32 {
    cp_angle(x, y).unwrap()
}
#[path = "gradient_tests.rs"]
mod tests;
