//! One logical record slot. The reader, writer and exchange each own one buffer.
//! Exchanging indices keeps both sides independent if either thread is suspended.
use std::sync::{
    atomic::{AtomicUsize, Ordering::AcqRel, Ordering::Acquire},
    Mutex,
};

#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub sequence: u64,
    pub text: String,
}

use crate::ffi::gm_record;
pub(crate) struct Records {
    middle: AtomicUsize,
    buffers: [Mutex<Option<Snapshot>>; 3],
}
impl Default for Records {
    fn default() -> Self {
        Self {
            middle: (gm_record(0, 0).unwrap() as usize).into(),
            buffers: Default::default(),
        }
    }
}
impl Records {
    // Each side releases its own index by swap. Only one writer and one reader
    // exist and neither touches the exchanged buffer until it acquires it again.
    pub(crate) fn publish(&self, back: &mut usize, value: Snapshot) -> bool {
        *self.buffers[*back]
            .try_lock()
            .expect("exclusive writer index") = Some(value);
        let previous = self
            .middle
            .swap(gm_record(1, *back as u32).unwrap() as usize, AcqRel);
        *back = gm_record(3, previous as u32).unwrap() as usize;
        gm_record(2, previous as u32).unwrap() == 0
    }
    pub(crate) fn take(&self, front: &mut usize) -> Option<Snapshot> {
        if gm_record(2, self.middle.load(Acquire) as u32).unwrap() == 0 {
            return None;
        }
        *front = gm_record(3, self.middle.swap(*front, AcqRel) as u32).unwrap() as usize;
        self.buffers[*front]
            .try_lock()
            .expect("exclusive reader index")
            .take()
    }
}
