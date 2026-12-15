use super::{QueuedLog, Trace};
use crate::queue as k;
use std::{cell::RefCell, rc::Rc};

pub struct InputRecording {
    trace: Rc<RefCell<Trace>>,
    guard: k::GcQueueGuard,
    parked: QueuedLog,
}
impl InputRecording {
    pub(super) fn new(trace: Rc<RefCell<Trace>>) -> Self {
        Self {
            trace,
            guard: k::gc_queue_new_guard().unwrap(),
            parked: Rc::default(),
        }
    }
    pub fn is_attached(&self) -> bool {
        k::gc_input_recording_is_attached(self.guard.detached).unwrap()
    }
    pub fn detach(&mut self) {
        let mut t = self.trace.borrow_mut();
        if k::gc_queue_park(&mut t.live, &mut self.guard).unwrap() == 1 {
            self.parked = std::mem::take(&mut t.log);
        }
    }
    pub fn attach(&mut self) {
        let mut t = self.trace.borrow_mut();
        match k::gc_queue_resume(&mut t.live, &mut self.guard).unwrap() {
            0 => (),
            2 => t.log = std::mem::take(&mut self.parked),
            _ => panic!("input recording already owned; finish that recorder first"),
        }
    }
}
impl Drop for InputRecording {
    fn drop(&mut self) {
        let mut t = self.trace.borrow_mut();
        if k::gc_queue_stop(&mut t.live, self.guard.detached).unwrap() == 3 {
            t.log = Rc::default();
        }
    }
}
impl crate::Sim {
    pub fn check_capsule_inputs(&self) -> Result<(), crate::Refused> {
        match k::gc_sim_check_capsule_inputs(&crate::data::encode(&self.input.pending.queue))
            .unwrap()
        {
            0 => Ok(()),
            761 => Err(crate::Refused::Content(crate::development::recording())),
            _ => panic!("invalid pending input"),
        }
    }
    pub fn record_capsule_inputs(&self) -> Result<InputRecording, crate::Refused> {
        self.install_lease(true, &crate::data::encode(&self.input.pending.queue))
    }
}
