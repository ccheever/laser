use crate::cursor::*;
#[cfg(test)]
use crate::measure::Measured;
use exact_canvas_painter::dashes::{Centreline, Pattern, Refusal, Stroke};
use exact_gpu_painter::Allowance;
#[cfg(test)]
use exact_gpu_painter::{Contour, Point, Transform};
use std::sync::Mutex;

pub(crate) struct Dash {
    unit: Mutex<dash_k::host::Session>,
    status: u32,
}

#[cfg(test)]
#[derive(Default, Debug)]
struct Cuts {
    runs: Vec<Contour>,
    dots: Vec<Point>,
    #[cfg(debug_assertions)]
    events: usize,
}

#[cfg(test)]
struct Frame {
    caps: bool,
    matrix: Transform,
    shift: [f64; 2],
}

impl Dash {
    pub fn new(lengths: impl Iterator<Item = f64>) -> Option<Self> {
        let (unit, status) = accept(lengths)?;
        if status == 0 || status == 3 {
            return None;
        }
        assert!(status <= 2);
        Some(Self {
            unit: Mutex::new(unit),
            status,
        })
    }
    pub fn active(&self) -> bool {
        self.status == 2
    }

    fn centreline(&self, s: &Stroke, meter: &mut Meter) -> Result<Centreline, Refusal> {
        stroke(&mut self.unit.lock().unwrap(), s, meter)
    }
    #[cfg(test)]
    fn cuts(
        &self,
        cs: &Held<Measured>,
        rectangle: bool,
        offset: f64,
        frame: Frame,
        meter: &mut Meter,
    ) -> Result<Cuts, Refusal> {
        let c = fixture(
            &mut self.unit.lock().unwrap(),
            cs,
            rectangle,
            offset,
            frame.matrix,
            frame.caps,
            frame.shift,
            meter,
        )?;
        Ok(Cuts {
            runs: c.runs,
            dots: c.dots,
            #[cfg(debug_assertions)]
            events: CUT_LIMIT - meter.transitions(),
        })
    }
}
impl Pattern for Dash {
    fn cut(&self, s: &Stroke, left: &mut Allowance) -> Result<Centreline, Refusal> {
        let mut m = Meter::new(*left);
        let result = self.centreline(s, &mut m);
        *left = m.left;
        result
    }
}
#[cfg(test)]
#[path = "dash_tests.rs"]
mod tests;
