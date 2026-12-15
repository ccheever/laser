use exact_core::CoreFault;
pub fn width(n: usize) -> Result<u32, CoreFault> {
    u32::try_from(n).map_err(|_| CoreFault::IntegerOverflow)
}
