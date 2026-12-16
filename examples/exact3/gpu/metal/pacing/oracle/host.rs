use std::collections::VecDeque;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};
type SurfaceId = u32;
type SubmissionId = u64;
struct MetalDevice {
    layers: std::collections::BTreeMap<SurfaceId, Surface>,
    pacing_seed: pacing_tests::PacingSeed,
}
struct Surface {
    pacing: Paced,
    presentations: Option<Arc<Mutex<VecDeque<Presented>>>>,
    layer: ffi::Layer,
    source: surface::NextDrawable,
}
impl Surface {
    fn stop_link(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn fall_back(&mut self, reason: &'static str) -> Result<(), String> {
        self.pacing = Paced::Off(reason);
        Ok(())
    }
}
mod surface {
    pub enum NextDrawable {
        NextFromLayer,
        DisplayLink(Option<()>),
    }
}
struct PacingProbe {
    shared: Weak<Shared>,
    link: Option<WeakLink>,
}
struct WeakLink;
impl WeakLink {
    fn load(&self) -> Option<()> {
        Some(())
    }
}
