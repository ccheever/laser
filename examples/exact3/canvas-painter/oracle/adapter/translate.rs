use crate::{
    IMAGE_BYTES, Image, commands,
    dashes::{Pattern as DashPattern, Unit},
    k::*,
};
#[cfg(test)]
use exact_canvas::list::Op;
use exact_gpu_painter::*;
use std::{collections::HashMap, sync::Arc};
include!("declarations.rs");
include!("errors.rs");

#[derive(Default)]
pub(crate) struct Work {
    pub records: usize,
    pub operands: usize,
    pub path_verbs: usize,
}
#[derive(Default)]
struct State {
    dash: Option<u64>,
    dash_points: usize,
}
#[derive(Default)]
struct View {
    n: usize,
    visits: std::cell::Cell<usize>,
}
impl View {
    fn len(&self) -> usize {
        self.n
    }
    fn is_empty(&self) -> bool {
        self.n == 0
    }
}
#[derive(Default)]
struct Geometry {
    verbs: View,
    points: usize,
    painted: bool,
}
type Verb = ();
pub struct Context {
    h: Vec<u64>,
    unit: Option<&'static dyn Unit>,
    images: Vec<Arc<[u32]>>,
    patterns: HashMap<u64, Arc<dyn DashPattern>>,
    next: u64,
    #[cfg(test)]
    retained: usize,
    #[cfg(test)]
    current: Geometry,
    #[cfg(test)]
    temporary: Geometry,
    #[cfg(test)]
    state: State,
    #[cfg(test)]
    pub(crate) work: Work,
}

pub(crate) fn grow(h: &mut Vec<u64>) -> Result<(), Exhausted> {
    let n = cp_capacity(h).unwrap() as usize;
    if n <= h.len() || h.try_reserve_exact(n - h.len()).is_err() {
        return Err(Exhausted);
    }
    h.resize(n, 0);
    Ok(())
}

impl Context {
    fn grow(&mut self) -> Result<(), CanvasError> {
        grow(&mut self.h).map_err(|_| error(90, &self.h, ""))
    }
    pub fn new(size: [u32; 2]) -> Result<Self, CanvasError> {
        let mut h = vec![0; 512];
        let status = cp_new(&mut h, size[0], size[1], false).unwrap();
        if status != 0 {
            return Err(error(status, &h, ""));
        }
        Ok(Self {
            h,
            unit: None,
            images: vec![],
            patterns: HashMap::new(),
            next: 0,
            #[cfg(test)]
            retained: 0,
            #[cfg(test)]
            current: Geometry::default(),
            #[cfg(test)]
            temporary: Geometry::default(),
            #[cfg(test)]
            state: State::default(),
            #[cfg(test)]
            work: Work::default(),
        })
    }
    pub fn with_dashes(mut self, unit: &'static dyn Unit) -> Self {
        self.unit = Some(unit);
        cp_with_dashes(&mut self.h).unwrap();
        self
    }
    pub fn size(&self) -> [u32; 2] {
        let pair = cp_size(&self.h).unwrap();
        [pair as u32, (pair >> 32) as u32]
    }
    pub fn add_image(&mut self, source: &str, image: Image) -> Result<(), CanvasError> {
        if !cp_fits(source.len() as u64).unwrap() {
            return Err(error(90, &self.h, ""));
        }
        let handle = u32::try_from(self.images.len()).map_err(|_| error(90, &self.h, ""))?;
        loop {
            let status = cp_add_image(
                &mut self.h,
                source.as_bytes(),
                image.width,
                image.height,
                image.pixels.len() as u64,
                handle,
            )
            .unwrap();
            match status {
                1000 => self.grow()?,
                0 => {
                    self.images
                        .push(image.pixels.into_iter().map(u32::from_le_bytes).collect());
                    return Ok(());
                }
                _ => return Err(error(status, &self.h, source)),
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn stops(&self, id: u32) -> usize {
        match cp_stops(&self.h, id).unwrap() {
            u32::MAX => panic!("no entry found for key"),
            count => count as usize,
        }
    }
    fn accept(&mut self, bytes: &[u8]) -> Vec<u64> {
        let at = self.h[23] as usize;
        let n = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        let mut lens = bytes[at + 8..][..n * 8]
            .chunks_exact(8)
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()));
        match self.unit.unwrap().accept(&mut lens) {
            Ok(Some(p)) => {
                if let Some((&id, _)) = self.patterns.iter().find(|(_, q)| Arc::ptr_eq(q, &p)) {
                    return vec![0, id];
                }
                self.next += 1;
                self.patterns.insert(self.next, p);
                vec![0, self.next]
            }
            Ok(None) => vec![0, 0],
            Err(_) => vec![1],
        }
    }
    fn callback(&mut self, lists: &[&[u8]]) -> Result<PaintList, CanvasError> {
        loop {
            match cp_begin(&mut self.h).unwrap() {
                0 => break,
                1000 => {
                    cp_abort(&mut self.h, true).unwrap();
                    self.grow()?
                }
                err => return Err(error(err, &self.h, "")),
            }
        }
        for bytes in lists {
            if !cp_fits(bytes.len() as u64).unwrap() {
                return Err(error(90, &self.h, ""));
            }
            let mut reply = vec![];
            loop {
                if !cp_fits(reply.len() as u64).unwrap() {
                    return Err(error(90, &self.h, ""));
                }
                match cp_translate(&mut self.h, bytes, &reply).unwrap() {
                    0 => break,
                    1000 => self.grow()?,
                    1001 => reply = self.accept(bytes),
                    1002 => reply = commands::cut(&self.h[self.h[25] as usize..], &self.patterns),
                    1003 => reply.clear(),
                    err => return Err(error(err, &self.h, "")),
                }
            }
        }
        Ok(commands::publish(&mut self.h, &self.images))
    }
    pub fn translate(&mut self, lists: &[&[u8]]) -> Result<PaintList, CanvasError> {
        #[cfg(test)]
        {
            self.h[4] = self.retained as u64;
            self.h[17] = self.current.verbs.visits.get() as u64;
            self.h[18] = self.temporary.verbs.visits.get() as u64;
        }
        let result = self.callback(lists);
        if result.is_err() {
            cp_abort(&mut self.h, false).unwrap()
        }
        assert_eq!(cp_collect(&mut self.h).unwrap(), 0);
        self.patterns.retain(|id, _| cp_live(&self.h, *id).unwrap());
        #[cfg(test)]
        {
            let h = &self.h;
            self.work = Work {
                records: h[14] as usize,
                operands: h[15] as usize,
                path_verbs: h[16] as usize,
            };
            self.retained = h[4] as usize;
            self.state = State {
                dash: (h[54] != 0).then_some(h[54]),
                dash_points: h[55] as usize,
            };
            for (g, i, visits) in [(&mut self.current, 68, 17), (&mut self.temporary, 76, 18)] {
                g.verbs.n = h[i + 1] as usize;
                g.points = h[i + 2] as usize;
                g.painted = h[i + 3] != 0;
                g.verbs.visits.set(h[visits] as usize);
            }
        }
        result
    }
}

#[cfg(test)]
pub(crate) fn solid([r, g, b, a]: [f32; 4], global: f32, op: CompositeOp) -> Ink {
    let mut v = [0; 4];
    let mode = cp_solid(r, g, b, a, global, op as u32, &mut v).unwrap();
    commands::solid(mode, v)
}
#[cfg(test)]
#[path = "dash_budget_tests.rs"]
mod dash_budget_tests;
#[cfg(test)]
#[path = "path_budget_tests.rs"]
mod path_budget_tests;
