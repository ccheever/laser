use super::ffi;
use std::time::Instant;
#[derive(Default, Clone)]
pub struct Cost {
    pub instructions: u64,
    pub ns: u64,
}
fn record() -> (u64, u64) {
    #[cfg(target_os = "macos")]
    let (success, a, b) = unsafe {
        let mut r = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
        let status = libc::proc_pid_rusage(std::process::id() as i32, 4, r.as_mut_ptr().cast());
        let r = r.assume_init();
        (status == 0, r.ri_instructions, r.ri_system_time)
    };
    #[cfg(not(target_os = "macos"))]
    let (success, a, b) = (false, 0, 0);
    match ffi::ec_counter(cfg!(target_os = "macos"), success, a).unwrap() {
        0 => (a, b),
        1 => panic!(
            "instruction measurements need macOS ri_instructions; run on a counter-capable host"
        ),
        2 => panic!("proc_pid_rusage failed; run on macOS with process counters available"),
        _ => panic!("instruction counter unavailable; use a host exposing ri_instructions"),
    }
}
pub fn marked<T>(f: impl FnOnce() -> T) -> (T, Cost, u64) {
    let mut callback = Some(f);
    let mut readings = [(0, 0); 2];
    let mut timed = None;
    let mut step = 0;
    loop {
        match ffi::ec_measure(step).unwrap() {
            1 => readings[step as usize / 2] = record(),
            2 => {
                let call = callback.take().unwrap();
                let t = Instant::now();
                let v = call();
                timed = Some((v, t.elapsed().as_nanos() as u64));
            }
            0 => break,
            _ => unreachable!(),
        }
        step += 1;
    }
    let [(a, before), (b, after)] = readings;
    let (v, ns) = timed.unwrap();
    let mut result = [0; 3];
    assert_eq!(
        ffi::ec_marked(a, before, ns, b, after, &mut result).unwrap(),
        0
    );
    let [instructions, ns, system] = result;
    (v, Cost { instructions, ns }, system)
}
pub fn measured<T>(f: impl FnOnce() -> T) -> (T, Cost) {
    let (v, c, _) = marked(f);
    (v, c)
}
