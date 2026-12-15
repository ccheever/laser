use crate::cursor::*;
use exact_gpu_painter::{Exhausted, Path, Point, Transform};

type P = Point;
const FLAT: f32 = 0.5;
#[derive(Clone, Copy, Debug)]
pub(crate) enum Piece {
    Line([P; 2]),
    Quad([P; 3]),
    Cubic([P; 4]),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chord {
    pub distance: f32,
    pub piece: u32,
}
#[derive(Debug)]
pub(crate) struct Measured {
    pub pieces: Held<Piece>,
    pub chords: Held<Chord>,
    pub raw: Vec<u32>,
    pub closed: bool,
}
impl Default for Measured {
    fn default() -> Self {
        Self {
            pieces: Held::default(),
            chords: Held::default(),
            raw: vec![0; 4],
            closed: false,
        }
    }
}
impl Measured {
    pub fn length(&self) -> f32 {
        f32::from_bits(self.raw[0])
    }
    pub fn contours(c: Cursor, t: Transform, m: &mut Meter) -> Result<Held<Self>, Exhausted> {
        measured(c, t, m)
    }
    fn push(
        &mut self,
        measured: [P; 4],
        stored: Piece,
        tol: f32,
        m: &mut Meter,
    ) -> Result<bool, Exhausted> {
        append(self, measured, stored, tol, m)
    }
    pub fn walk(&self, shift: [f64; 2]) -> Walk<'_> {
        Walk {
            c: self,
            pos: [0, 0],
            shift,
        }
    }
}
impl Piece {
    fn at(&self, t: f32) -> [f64; 2] {
        eval(*self, false, t.into(), 0.)[0]
    }
    pub fn between(&self, a: f64, b: f64) -> [[f64; 2]; 4] {
        eval(*self, true, a, b)
    }
}
#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
