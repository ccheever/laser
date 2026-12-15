// Rust owns the loan for one chain. All normal operations call the K queue.
use ash::vk;
use exact_gpu_device::{Presentation, SubmissionId};
use std::{cell::RefCell, num::NonZeroU32};

pub(super) const MAX_TIMING_INFOS: usize = 10;
#[cfg(test)]
const WAIT_NS: u64 = 2_000_000_000;

#[derive(Default)]
pub(super) struct TimingQueue {
    pending: Rows,
}
#[derive(Default)]
struct Rows {
    words: RefCell<[u64; 32]>,
    // The original negative control appends directly to a private queue.
    #[cfg(test)]
    injected: Vec<Pending>,
}
#[cfg(test)]
use std::cell::Cell;
#[cfg(test)]
#[allow(dead_code)]
struct Pending {
    present: NonZeroU32,
    submission: SubmissionId,
    expires: Cell<u64>,
}
#[cfg(test)]
impl Rows {
    fn push_back(&mut self, entry: Pending) {
        self.injected.push(entry);
    }
    fn len(&self) -> usize {
        self.words.borrow()[1] as usize + self.injected.len()
    }
}

impl TimingQueue {
    fn call(&self, op: u32, tag: u32, id: u64, at: u64) -> (u32, [u64; 11]) {
        let mut reply = [0; 11];
        let status = gv_bridge::gv_timing_step(
            &mut *self.pending.words.borrow_mut(),
            op,
            tag,
            id,
            at,
            &mut reply,
        )
        .unwrap();
        (status, reply)
    }
    pub fn tag(&mut self) -> NonZeroU32 {
        NonZeroU32::new(self.call(1, 0, 0, 0).1[1] as u32)
            .expect("replace a chain before its present ids wrap")
    }
    pub fn latest_tag(&self) -> NonZeroU32 {
        NonZeroU32::new(self.call(2, 0, 0, 0).1[1] as u32).expect("present tag was issued")
    }
    pub fn exhausted(&self) -> bool {
        self.call(3, 0, 0, 0).1[1] != 0
    }
    pub fn push(&mut self, tag: NonZeroU32, id: SubmissionId, at: u64) -> Option<SubmissionId> {
        let (status, r) = self.call(4, tag.get(), id.0, at);
        (status == 1).then_some(SubmissionId(r[1]))
    }
    pub fn expires(&self, id: SubmissionId, began: u64) -> Option<u64> {
        let (status, r) = self.call(5, 0, id.0, began);
        (status == 1).then_some(r[1])
    }
    pub fn earliest_expiry(&self) -> Option<u64> {
        let (status, r) = self.call(6, 0, 0, 0);
        (status == 1).then_some(r[1])
    }
    pub fn expire(&mut self, now: u64, mut answer: impl FnMut(SubmissionId, Presentation)) {
        let (_, r) = self.call(7, 0, 0, now);
        for &id in &r[1..1 + r[0] as usize] {
            answer(SubmissionId(id), Presentation::NotReported);
        }
    }
    pub fn reported(
        &mut self,
        report: &vk::PastPresentationTimingGOOGLE,
    ) -> Option<(SubmissionId, Presentation)> {
        let (status, r) = self.call(8, report.present_id, 0, report.actual_present_time);
        match status {
            0 => None,
            1 => Some((SubmissionId(r[1]), Presentation::NotReported)),
            2 => Some((SubmissionId(r[1]), Presentation::Presented { at: r[2] })),
            _ => unreachable!(),
        }
    }
    pub fn drain(&mut self) -> impl Iterator<Item = SubmissionId> + '_ {
        let (_, r) = self.call(9, 0, 0, 0);
        let n = r[0] as usize;
        r.into_iter().skip(1).take(n).map(SubmissionId)
    }
    #[cfg(all(test, feature = "surface-tests"))]
    pub fn len(&self) -> usize {
        self.call(10, 0, 0, 0).1[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.call(11, 0, 0, 0).1[1] != 0
    }
}

#[cfg(test)]
#[path = "../tests/support/timing_queue.rs"]
mod tests;
