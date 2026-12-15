use crate::{ffi::*, Seed};
use std::time::Duration;
#[derive(Clone, Debug, Default)]
pub struct Clock {
    pub(crate) state: GsClock,
    pub seed: Option<Seed>,
}
impl Clock {
    pub fn live(hz: u32, cap: u64) -> Self {
        let state = gs_clock_live(hz, cap).unwrap();
        assert!(
            state.hz != 0,
            "a clock needs a rate and a cap; fix: give both above zero"
        );
        Self {
            state,
            seed: None,
        }
    }
    pub(crate) fn rated(hz: u32) -> Self {
        Self {
            state: gs_clock_rated(hz).unwrap(),
            seed: None,
        }
    }
    pub(crate) fn fault(&mut self) {
        #[cfg(debug_assertions)]
        {
            self.state.seed = match self.seed {
                Some(Seed::ReadsGoBack) => 1,
                Some(Seed::CapsTheSum) => 2,
                Some(Seed::RestKeepsTime) => 3,
                Some(Seed::SumOverflows) => 4,
                _ => 0,
            };
        }
    }
    pub fn due(&mut self, now: u64) -> (u64, f32) {
        self.fault();
        let n = gs_clock_due(&mut self.state, now).unwrap();
        assert_ne!(n, u64::MAX, "attempt to multiply with overflow");
        (n, f32::from_bits(gs_clock_phase(&self.state).unwrap()))
    }
    pub fn period(&self) -> Duration {
        Duration::from_nanos(gs_clock_period(&self.state).unwrap())
    }
    pub fn until_next(&self) -> Duration {
        Duration::from_nanos(gs_clock_until_next(&self.state).unwrap())
    }
    pub fn hz(&self) -> u32 {
        gs_clock_hz(&self.state).unwrap()
    }
    pub fn stop(&mut self) {
        gs_clock_stop(&mut self.state).unwrap();
    }
    pub fn suspend(&mut self) {
        gs_clock_suspend(&mut self.state).unwrap();
    }
    pub fn rest(&mut self, moving: bool) -> bool {
        self.fault();
        gs_clock_rest(&mut self.state, moving as u32).unwrap() != 0
    }
    pub fn resting(&self) -> bool {
        gs_clock_resting(&self.state).unwrap() != 0
    }
    pub(crate) fn presentation_phase(&self, p: f32) -> f32 {
        f32::from_bits(gs_clock_present(&self.state, p.to_bits()).unwrap())
    }
}
