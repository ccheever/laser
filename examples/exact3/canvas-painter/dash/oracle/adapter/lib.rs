#![forbid(unsafe_code)]
mod cursor;
mod dash;
#[cfg(test)]
mod measure;
use exact_canvas_painter::dashes::{Pattern, Unit, Unpaired};
use std::sync::Arc;
struct Cutter;
pub const DASHES: &dyn Unit = &Cutter;
const _: () = assert!(dash_k::LIMIT < exact_canvas_painter::RECORDING_POINTS);
impl Unit for Cutter {
    fn accept(
        &self,
        lengths: &mut dyn Iterator<Item = f64>,
    ) -> Result<Option<Arc<dyn Pattern>>, Unpaired> {
        let d = dash::Dash::new(lengths).ok_or(Unpaired)?;
        Ok(d.active().then(|| Arc::new(d) as Arc<dyn Pattern>))
    }
}
#[cfg(test)]
mod dash_drawn_tests;
#[cfg(test)]
mod seam_tests;
#[cfg(test)]
mod source_tests;
