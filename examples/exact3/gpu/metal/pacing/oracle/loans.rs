use super::{Arc, Shared};
use std::cell::Cell;
thread_local! {pub static CLASSES:Cell<(bool,bool)>=const {Cell::new((false,false))};}
pub fn display_link_class_available() -> bool {
    CLASSES.get().0
}
pub fn ca_display_link_class_available() -> bool {
    CLASSES.get().1
}
thread_local! {pub static FAILURE:Cell<Option<String>>=const {Cell::new(None)};}
pub type Layer = ();
pub type LinkControl = ();
pub struct LinkConfig {
    pub rate: Option<f32>,
    pub latency: Option<f32>,
    pub use_ca_link: bool,
    pub paused: bool,
}
#[derive(Default)]
pub struct LinkThread {
    pub ca: bool,
    pub ended: bool,
    pub joined: bool,
    pub resumed: Cell<bool>,
    pub stopped: Cell<bool>,
}
impl LinkThread {
    pub fn start(_: Layer, _: Arc<Shared>, config: LinkConfig) -> Result<Self, String> {
        if let Some(e) = FAILURE.take() {
            return Err(e);
        }
        Ok(Self {
            ca: config.use_ca_link,
            ..Self::default()
        })
    }
    pub fn control(&self) -> Arc<LinkControl> {
        Arc::new(())
    }
    pub fn resume(&self) -> Result<(), String> {
        self.resumed.set(true);
        Ok(())
    }
    pub fn stop(&self) {
        self.stopped.set(true)
    }
    pub fn finished(&self) -> bool {
        self.ended
    }
    pub fn join(&mut self) -> Result<(), String> {
        assert!(!self.joined);
        self.joined = true;
        Ok(())
    }
}
