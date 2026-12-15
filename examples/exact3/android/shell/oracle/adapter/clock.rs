#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LaunchClock(u64, bool);

impl std::fmt::Debug for LaunchClock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // K returns the low word and whether the high word is all ones.
        let offset = i128::from(self.0) - (i128::from(self.1) << 64);
        f.debug_tuple("LaunchClock").field(&offset).finish()
    }
}

impl LaunchClock {
    pub fn start(sample: impl FnOnce() -> (u64, u64)) -> Self {
        let (real, boot) = sample();
        Self(
            ash::ash_clock(real, boot).unwrap(),
            ash::ash_negative(real, boot).unwrap(),
        )
    }

    pub fn wall_at(self, boottime: u64) -> u64 {
        ash::ash_wall(self.0, boottime).unwrap()
    }
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn stamp_ns(seconds: u64, nanos: u64) -> u64 {
    let mut stamp = [0];
    match ash::ash_nanos(seconds, nanos, &mut stamp).unwrap() {
        0 => stamp[0],
        1 => panic!("attempt to multiply with overflow"),
        2 => panic!("attempt to add with overflow"),
        _ => unreachable!(),
    }
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn time_ns(clock: rustix::time::ClockId) -> u64 {
    let stamp = rustix::time::clock_gettime(clock);
    stamp_ns(stamp.tv_sec as u64, stamp.tv_nsec as u64)
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn sample(launch: bool, step: u32) -> u64 {
    use rustix::time::ClockId;
    time_ns(match ash::ash_clock_request(launch, step).unwrap() {
        1 => ClockId::Realtime,
        2 => ClockId::Boottime,
        3 => ClockId::Monotonic,
        _ => unreachable!(),
    })
}

#[cfg(any(target_os = "android", target_os = "linux"))]
pub fn boottime_ns() -> u64 {
    sample(false, 0)
}
#[cfg(any(target_os = "android", target_os = "linux"))]
pub fn monotonic_ns() -> u64 {
    sample(false, 1)
}

#[cfg(any(target_os = "android", target_os = "linux"))]
impl std::fmt::Debug for LaunchClock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // K returns the low word and whether the high word is all ones.
        let offset = i128::from(self.0) - (i128::from(self.1) << 64);
        f.debug_tuple("LaunchClock").field(&offset).finish()
    }
}

impl LaunchClock {
    pub fn for_activity() -> Self {
        Self::start(|| (sample(true, 0), sample(true, 1)))
    }
    pub(crate) fn stamps(self) -> (u64, u64) {
        (self.wall_at(boottime_ns()), monotonic_ns())
    }
}
#[cfg(test)]
mod tests;
