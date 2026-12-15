// Included only under the Rust tests' two intentionally faulty clocks.
use super::{elapsed_periods, HostTime, Placement};
use crate::k;
pub fn place(
    began: HostTime,
    hz: std::num::NonZeroU32,
    n: u8,
    stamp: HostTime,
) -> Option<Placement> {
    let age = k::gh_age(began.0, stamp.0).unwrap();
    let elapsed = elapsed_periods(age, hz);
    crate::decode_placement(
        k::gh_seed_place(n.into(), u64::try_from(elapsed).unwrap_or(u64::MAX)).unwrap(),
    )
}
