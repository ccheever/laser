// Scratch harness over the exact adapter. Each process perturbs just one
// completed build loan. Later calls can observe a rotated key, so the
// checker looks at the complete record at the targeted call.
mod k {
    use std::sync::atomic::{AtomicUsize, Ordering};
    pub use sw_abi::*;

    pub fn sw_build(
        op: u32,
        old: &[u8],
        fresh: &[u8],
        input: u32,
        reopened: bool,
        keys: &mut [u8],
        steps: &mut [u32],
    ) -> Result<u32, LaserError> {
        static CALL: AtomicUsize = AtomicUsize::new(0);
        let result = sw_abi::sw_build(op, old, fresh, input, reopened, keys, steps)?;
        let index = CALL.fetch_add(1, Ordering::Relaxed);
        if std::env::args().nth(1).as_deref() == Some(&index.to_string()) {
            match std::env::args().nth(2).unwrap().as_str() {
                "key" => keys[0] = b'X',
                "previous_key" => keys[steps[0] as usize] = b'X',
                "status0" => steps[4] ^= 1,
                "status1" => steps[8] ^= 1,
                _ => unreachable!(),
            }
        }
        Ok(result)
    }
}

mod build;
use serde_json::json;
include!("../changes.rs");

fn main() {
    changes();
}
