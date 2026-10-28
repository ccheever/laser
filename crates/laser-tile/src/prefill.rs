//! Fixed M=512 transformer graph and explicit schedules, sharing the decode host plan.
// @ref LLP 0010#576-build-plan — TC6 prefill compiler output.
use crate::{Diagnostic, Result, layer::HostPlan};
pub const M: usize = 512;
pub const H: usize = 2048;
pub const F: usize = 8192;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub fused_q4: bool,
    pub flash: bool,
    pub bm: usize,
    pub bn: usize,
    pub bk: usize,
}
impl Default for Schedule {
    fn default() -> Self {
        Self {
            fused_q4: false,
            flash: true,
            bm: 64,
            bn: 32,
            bk: 64,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Norm1,
    DequantQkv,
    Qkv,
    RopeCache,
    Attend,
    CastAttention,
    DequantO,
    O,
    Residual1,
    Norm2,
    DequantGu,
    Gu,
    Silu,
    DequantDown,
    Down,
    Residual2,
}
pub(crate) fn validate_schedule(schedule: Schedule) -> Result<()> {
    if ![16, 32, 64].contains(&schedule.bm)
        || ![16, 32, 64].contains(&schedule.bn)
        || ![32, 64, 128].contains(&schedule.bk)
        || 2 * schedule.bk * (schedule.bm + schedule.bn) > 32768
    {
        return Err(Diagnostic::new(
            "E_SCHEDULE",
            "prefill requires aligned MPP tiles fitting 32 KiB",
        ));
    }
    Ok(())
}
pub fn lower(schedule: Schedule) -> Result<HostPlan> {
    crate::prefill_plan::build(schedule)
}
pub use crate::prefill_envelope::{Agreement, compare_layer};
pub use crate::prefill_lower::{attend_prefill, attend_prefill_simple};
pub use crate::prefill_reference::{interpret, read_fixture, reference_stage};
