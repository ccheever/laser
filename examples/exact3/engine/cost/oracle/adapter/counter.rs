use super::ffi;
use std::time::Instant;
pub use ffi::EcCost as Cost;
fn record() -> (bool, u64, u64) {
    #[cfg(target_os = "macos")]
    let (success, a, b) = unsafe {
        let mut r = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
        let status = libc::proc_pid_rusage(std::process::id() as i32, 4, r.as_mut_ptr().cast());
        let r = r.assume_init();
        (status == 0, r.ri_instructions, r.ri_system_time)
    };
    #[cfg(not(target_os = "macos"))]
    let (success, a, b) = (false, 0, 0);
    (success, a, b)
}
pub fn marked<T>(f: impl FnOnce() -> T) -> (T, Cost, u64) {
    let mut callback = Some(f);
    let mut output = None;
    let mut state = [0; 4];
    let mut result = [0; 3];
    let mut reply = (true, 0, 0);
    let mut checked = true;
    loop {
        let (ok, value, system) = reply;
        let before = state;
        match ffi::ec_bracket(&mut state, cfg!(target_os="macos"), ok, checked, value, system, &mut result).unwrap() {
            1 => reply = record(),
            2 => {
                let call = callback.take().unwrap();
                let t = Instant::now();
                let v = call();
                reply = (true, t.elapsed().as_nanos() as u64, 0);
                output = Some(v);
            }
            0 => {
                let [instructions, ns, system] = result;
                return (output.unwrap(), Cost { instructions, ns }, system);
            }
            11 => panic!("instruction measurements need macOS ri_instructions; run on a counter-capable host"),
            12 => panic!("proc_pid_rusage failed; run on macOS with process counters available"),
            13 => panic!("instruction counter unavailable; use a host exposing ri_instructions"),
            15 if checked => {
                // K detected a subtraction overflow. Stable Rust cannot
                // query cfg(overflow_checks). Ask the compiler to apply
                // this crate's subtraction policy to that event. Only a
                // wrapping build reaches K's unchecked finish. Reuse the
                // same readings without repeating the measured operation.
                let _ = core::hint::black_box(0u8) - 1;
                state = before;
                checked = false;
            }
            code => panic!("invalid bracket state {code}"),
        }
    }
}
pub fn measured<T>(f: impl FnOnce() -> T) -> (T, Cost) {
    let (v, c, _) = marked(f);
    (v, c)
}
