use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
fn lane_stub(payload: &(dyn Any + Send)) -> bool {
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("");
    message.starts_with("not yet implemented: lane ")
}
// LANE-STUB: remove this adapter when lanes 1–3 replace their todo! entry points.
// Other panics remain visible failures; they must never become successful checks.
pub(crate) fn call<T>(phase: &str, f: impl FnOnce() -> T) -> Result<T, String> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => Ok(value),
        Err(payload) if lane_stub(payload.as_ref()) => Err(format!(
            "{phase} is not implemented in this worktree (upstream lane stub)"
        )),
        Err(payload) => resume_unwind(payload),
    }
}
pub fn install_stub_panic_filter() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !lane_stub(info.payload()) {
            original(info);
        }
    }));
}
