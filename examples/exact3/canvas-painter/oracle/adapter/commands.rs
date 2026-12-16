use crate::{
    dashes::{Pattern, Refusal, Stroke},
    k::*,
};
use CompositeOp::*;
use exact_gpu_painter::*;
use std::{collections::HashMap, sync::Arc};
include!("ops.rs");

fn point(x: u64) -> Point {
    [x as u32, (x >> 32) as u32].map(f32::from_bits)
}
fn pack([x, y]: Point) -> u64 {
    x.to_bits() as u64 | ((y.to_bits() as u64) << 32)
}
pub fn cut(q: &[u64], patterns: &HashMap<u64, Arc<dyn Pattern>>) -> Vec<u64> {
    let mut path = Path::new();
    for v in q[14..].chunks_exact(4).take(q[13] as usize) {
        let [[a, b], [c, d], [e, f]] = [v[1], v[2], v[3]].map(point);
        match v[0] {
            0 => path.move_to(a, b),
            1 => path.line_to(a, b),
            2 => path.quad_to(a, b, c, d),
            3 => path.cubic_to(a, b, c, d, e, f),
            5 => path.close(),
            _ => unreachable!(),
        };
    }
    let stroke = Stroke {
        path: &path,
        shift: [q[2], q[3]].map(f64::from_bits),
        rectangle: q[4] != 0,
        caps: q[5] != 0,
        offset: f64::from_bits(q[6]),
        matrix: Transform(std::array::from_fn(|i| f64::from_bits(q[7 + i]) as f32)),
    };
    let mut left = Allowance(q[1] as usize);
    match patterns[&q[0]].cut(&stroke, &mut left) {
        Err(Refusal::Transitions) => vec![1],
        Err(Refusal::Exhausted) => vec![2],
        Ok(cut) => {
            let size = cut
                .runs
                .iter()
                .try_fold(4 + cut.dots.len(), |n, c| n.checked_add(2 + c.points.len()));
            if !size.is_some_and(|n| cp_fits(n as u64).unwrap()) {
                return vec![2];
            }
            let mut out = vec![0, left.0 as u64];
            for c in cut.runs {
                out.extend([c.points.len() as u64, c.closed as u64]);
                out.extend(c.points.into_iter().map(pack));
            }
            out.extend([cut.dots.len() as u64, 2]);
            out.extend(cut.dots.into_iter().map(pack));
            out
        }
    }
}

pub fn path(h: &[u64], p: usize) -> Path {
    let mut path = Path::new();
    for v in h[p + 1..].chunks_exact(2).take(h[p] as usize) {
        let [x, y] = point(v[1]);
        match v[0] {
            0 => path.move_to(x, y),
            1 => path.line_to(x, y),
            5 => path.close(),
            _ => unreachable!(),
        };
    }
    path
}

#[derive(Debug)]
struct Bitmap {
    q: [u64; 15],
    data: Arc<[u32]>,
}
impl Shade for Bitmap {
    fn sample(&self, x: u32, y: u32) -> [f32; 4] {
        let mut dst = [0; 4];
        cp_sample_image(&self.q, &self.data, x, y, &mut dst).unwrap();
        dst.map(f32::from_bits)
    }
}
#[derive(Debug)]
pub(crate) struct Gradient {
    pub q: [u64; 15],
    pub stops: Arc<[u64]>,
    pub layer: bool,
}
impl Gradient {
    pub fn eval(&self, x: u32, y: u32, dither: bool) -> [f32; 4] {
        let mut q = self.q;
        q[14] = self.layer as u64;
        let mut dst = [0; 4];
        cp_sample_gradient(&q, &self.stops, x, y, dither, &mut dst).unwrap();
        dst.map(f32::from_bits)
    }
}
impl Shade for Gradient {
    fn sample(&self, x: u32, y: u32) -> [f32; 4] {
        self.eval(x, y, true)
    }
}

pub fn solid(mode: u32, c: [u32; 4]) -> Ink {
    match mode {
        0 => Ink::Solid(c.map(f32::from_bits)),
        1 => Ink::Floored(c.map(|v| v as u8)),
        _ => unreachable!(),
    }
}

pub fn publish(h: &mut [u64], images: &[Arc<[u32]>]) -> PaintList {
    let mut list = PaintList::default();
    // K supplies the order and handle numbers. Rust can only materialize
    // the next Arc or clone a handle selected by K.
    let mut paths = Vec::<Arc<Path>>::new();
    let mut gradients = Vec::<Arc<[u64]>>::new();
    let mut p = cp_publish(h).unwrap() as usize;
    while p != 0 {
        let c = &h[p..];
        p = c[0] as usize;
        let rule = [FillRule::NonZero, FillRule::EvenOdd][c[3] as usize];
        let id = c[2] as usize;
        let cmd = match c[1] {
            1 => PainterCommand::Save,
            2 => PainterCommand::Restore,
            3 => PainterCommand::Clip {
                path: path(h, id),
                rule,
                transform: Transform::identity(),
            },
            4 | 5 => {
                let path = match c[23] {
                    0 => {
                        let value = Arc::new(path(h, id));
                        paths.push(value.clone());
                        value
                    }
                    slot => paths[slot as usize - 1].clone(),
                };
                let q: [u64; 15] = c[8..23].try_into().unwrap();
                let addr = c[7] as usize;
                let ink = match c[5] {
                    2 => {
                        let stops = match c[24] {
                            0 => {
                                let value: Arc<[u64]> = h[addr + 1..][..c[25] as usize].into();
                                gradients.push(value.clone());
                                value
                            }
                            slot => gradients[slot as usize - 1].clone(),
                        };
                        Ink::Shaded(Arc::new(Gradient {
                            q,
                            stops,
                            layer: q[14] != 0,
                        }))
                    }
                    3 => Ink::Shaded(Arc::new(Bitmap {
                        q,
                        data: images[addr].clone(),
                    })),
                    4 => Ink::Shaded(Arc::new(Bitmap {
                        q,
                        data: h[addr + 1..][..h[addr] as usize]
                            .iter()
                            .map(|v| *v as u32)
                            .collect(),
                    })),
                    mode => solid(mode as u32, std::array::from_fn(|i| q[i] as u32)),
                };
                if c[1] == 4 {
                    PainterCommand::Draw {
                        path,
                        rule,
                        ink,
                        op: OPS[c[4] as usize],
                    }
                } else {
                    PainterCommand::Blurred {
                        path,
                        rule,
                        ink,
                        sigma: f32::from_bits(c[6] as u32),
                    }
                }
            }
            _ => unreachable!(),
        };
        list.0.push(cmd);
    }
    list
}
