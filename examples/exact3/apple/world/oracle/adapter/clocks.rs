use crate::k::*;
use exact_game_host::{HostTime, WallTime};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_vendor = "apple")]
fn read_continuous() -> u64 {
    extern "C" {
        fn clock_gettime_nsec_np(id: i32) -> u64;
    }
    unsafe { clock_gettime_nsec_np(4) }
}

#[derive(Clone, Copy, Debug)]
pub struct AppleClocks {
    state: AwClock,
    #[cfg(not(target_vendor = "apple"))]
    start: std::time::Instant,
}

impl Default for AppleClocks {
    fn default() -> Self {
        Self::new()
    }
}

impl AppleClocks {
    pub fn new() -> Self {
        let wall = SystemTime::now().duration_since(UNIX_EPOCH).ok();
        #[cfg(target_vendor = "apple")]
        let mark = read_continuous();
        #[cfg(not(target_vendor = "apple"))]
        let mark = 0;
        Self {
            state: aw_launch(
                wall.is_some(),
                wall.unwrap_or_default().as_secs(),
                wall.unwrap_or_default().subsec_nanos(),
                mark,
            )
            .unwrap(),
            #[cfg(not(target_vendor = "apple"))]
            start: std::time::Instant::now(),
        }
    }
    #[cfg(not(target_vendor = "apple"))]
    fn elapsed(&self) -> u64 {
        let d = self.start.elapsed();
        aw_monotonic(d.as_secs(), d.subsec_nanos()).unwrap()
    }
    pub fn monotonic(&self) -> HostTime {
        #[cfg(target_vendor = "apple")]
        let ns = exact_gpu_metal::MetalDevice::host_time_ns();
        #[cfg(not(target_vendor = "apple"))]
        let ns = self.elapsed();
        HostTime(ns)
    }
    pub fn wall(&self) -> WallTime {
        #[cfg(target_vendor = "apple")]
        let now = read_continuous();
        #[cfg(not(target_vendor = "apple"))]
        let now = self.elapsed();
        WallTime(aw_wall(self.state, now).unwrap())
    }
    pub fn event_time(&self, seconds: f64) -> HostTime {
        let t = aw_event(seconds.to_bits()).unwrap();
        if t.valid {
            HostTime(t.ns)
        } else {
            self.monotonic()
        }
    }
}
