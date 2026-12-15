use crate::{
    dashes::{Centreline, Pattern, Refusal, Stroke, Unit, Unpaired},
    k::*,
};
use exact_gpu_painter::{Allowance, Contour};
use std::sync::{Arc, Mutex};
#[derive(Clone)]
pub(crate) struct Double(u32, Option<Arc<Mutex<[u64; 3]>>>);
pub(crate) type Counting = Double;
impl Default for Double {
    fn default() -> Self {
        Self(2, Some(Default::default()))
    }
}
impl Double {
    pub fn cuts(&self) -> usize {
        self.1.as_ref().unwrap().lock().unwrap()[0] as usize
    }
}
pub(crate) const COVERS_NOTHING: &dyn Unit = &Double(0, None);
pub(crate) const REFUSES: &dyn Unit = &Double(1, None);
impl Unit for Double {
    fn accept(
        &self,
        lens: &mut dyn Iterator<Item = f64>,
    ) -> Result<Option<Arc<dyn Pattern>>, Unpaired> {
        match cp_double_accept(self.0, &lens.collect::<Vec<_>>()).unwrap() {
            0 => Ok(None),
            1 => Ok(Some(Arc::new(self.clone()))),
            _ => Err(Unpaired),
        }
    }
}
impl Pattern for Double {
    fn cut(&self, _: &Stroke<'_>, _: &mut Allowance) -> Result<Centreline, Refusal> {
        let mut guard = self.1.as_ref().map(|v| v.lock().unwrap());
        let mut tmp = [0; 3];
        let q = guard.as_deref_mut().unwrap_or(&mut tmp);
        match cp_double_cut(self.0, q).unwrap() {
            0 => Ok(Centreline::default()),
            1 => Err(Refusal::Transitions),
            _ => Ok(Centreline {
                runs: vec![Contour {
                    closed: false,
                    points: q[1..]
                        .iter()
                        .map(|v| [*v as u32, (*v >> 32) as u32].map(f32::from_bits))
                        .collect(),
                }],
                dots: vec![],
            }),
        }
    }
}
