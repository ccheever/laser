//! The executor supplies outcomes. Only a shown time measures a stamp.
use crate::FrameTiming;
use exact_game_host::{HostTime, MAX_INPUTS};
use exact_gpu_device::{Presentation, SubmissionId};

/// Ten unanswered targets fit the executor's timing history. Wait for a reply at capacity.
pub const MAX_PICTURES: usize = 10;
/// Ten full batches for pictures or carry, plus a full batch accepted by the world.
pub const MAX_STAMPS: usize = MAX_INPUTS * (MAX_PICTURES + 1);

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcomes {
    pub presented: u64,
    pub skipped: u64,
    pub not_reported: u64,
    /// Stamps closed without measurement, including bound pressure and terminal teardown.
    pub unmeasured: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    Picture {
        id: SubmissionId,
        update: FrameTiming,
        outcome: Presentation,
    },
    Input {
        stamp: HostTime,
        shown: HostTime,
    },
}
// Tests inspect private fields. Project them on the test side only.
#[cfg(test)]
use crate::ffi::*;
#[cfg(test)]
use exact_gpu_device::SurfaceId;
#[cfg(test)]
struct Picture {
    stamps: Vec<HostTime>,
}
#[cfg(test)]
struct Ledger {
    s: Box<[u64; 1728]>,
    counts: Outcomes,
    accepted: std::collections::VecDeque<HostTime>,
    waiting: Vec<HostTime>,
    pictures: Vec<Picture>,
}
#[cfg(test)]
impl Default for Ledger {
    fn default() -> Self {
        Self {
            s: Box::new([0; 1728]),
            counts: Default::default(),
            accepted: Default::default(),
            waiting: vec![],
            pictures: vec![],
        }
    }
}
#[cfg(test)]
impl Ledger {
    fn project(&mut self) {
        let s = &*self.s;
        self.counts = crate::counts(s);
        let mut stamps = s[320..320 + s[129] as usize].iter().copied().map(HostTime);
        self.pictures = (0..s[128] as usize)
            .map(|i| Picture {
                stamps: stamps.by_ref().take(s[167 + 16 * i] as usize).collect(),
            })
            .collect();
        self.waiting = stamps.by_ref().take(s[131] as usize).collect();
        self.accepted = stamps.collect();
    }
    fn accept(&mut self, t: HostTime) {
        assert_eq!(
            gm_accept(&mut *self.s, t.0).unwrap(),
            0,
            "older measured input"
        );
        self.project()
    }
    fn admitted(&mut self, n: usize) {
        assert_eq!(gm_admit(&mut *self.s, n as u64).unwrap(), 0);
        self.project()
    }
    fn picture(&mut self, id: SubmissionId, u: FrameTiming, c: Option<u32>, surface: SurfaceId) {
        assert_eq!(
            gm_picture(
                &mut *self.s,
                id.0,
                u.clock.began.0,
                u.clock.target.0,
                u.clock.period,
                u.kind as u64,
                c.map_or(0, |v| v as u64 + 1),
                surface.0.into(),
            )
            .unwrap(),
            0
        );
        self.project()
    }
    fn commit(&mut self, id: SubmissionId, expires: impl FnOnce(u64) -> u64) {
        let start = (0..self.s[128] as usize)
            .find_map(|i| (self.s[160 + 16 * i] == id.0).then_some(self.s[161 + 16 * i]))
            .unwrap();
        gm_commit(&mut *self.s, id.0, expires(start)).unwrap();
    }
    fn answer(
        &mut self,
        id: SubmissionId,
        p: Presentation,
        emit: impl FnMut(Reading),
    ) -> Option<(bool, Presentation, SurfaceId)> {
        let (grade, at) = crate::grade(&p);
        if !gm_answer(&mut *self.s, id.0, grade, at).unwrap() {
            return None;
        }
        self.project();
        crate::emit(&*self.s, emit);
        Some((
            self.s[139] != 0,
            crate::outcome(&*self.s),
            SurfaceId(self.s[149] as u32),
        ))
    }
}
#[cfg(test)]
#[path = "../tests/ledger/mod.rs"]
mod laws;
