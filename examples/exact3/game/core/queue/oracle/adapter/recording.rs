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
        for event in &self.input.pending.queue {
            if let crate::InputKind::Message(m) = &event.kind {
                let topic = &m.topic.as_bytes()[..m.topic.len().min(10)];
                match k::gc_queue_capsule_topic(topic).unwrap() {
                    0 => (),
                    761 => return Err(crate::Refused::Content(crate::development::recording())),
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }
    pub fn record_capsule_inputs(&self) -> Result<InputRecording, crate::Refused> {
        self.check_capsule_inputs()?;
        // Each pending topic was checked above. No wire rows remain.
        self.install_lease(true, &[0; 4])
    }
}
