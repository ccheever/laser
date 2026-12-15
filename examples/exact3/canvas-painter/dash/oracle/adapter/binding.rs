include!(env!("DASH_ABI"));
// SAFETY: the session exclusively owns the generated allocation. Its
// allocator is process-wide. The trait adapter serializes all access.
unsafe impl Send for host::Session {}
pub const LIMIT: usize = 1 << 18;
