use crate::ah_k as k;
pub(crate) fn admit(tag: u32, x: &[u32]) -> Result<bool, String> {
    let mut dst = [0; 160];
    match k::ah_session_admit(tag, x, &mut dst).unwrap() {
        0 => Ok(false),
        0x80000000 => Ok(true),
        n => Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap()),
    }
}
pub(crate) fn route(op: u32, x: [u64; 5]) -> u64 {
    k::ah_session_route(op, &x).unwrap()
}
pub(crate) fn target(s: &Snapshot, r: u64, id: u32, g: u32, submit: bool) -> bool {
    let (a, b) = owner(s, r, id, g, submit);
    k::ah_session_target(&a, &b).unwrap()
}
impl Session {
    pub(crate) fn ah_finish(&mut self, kind: u64, v: Verdict, now: u64) -> bool {
        let action = route(6, [kind, v as u64, cfg!(exact_local_calls) as u64, 0, 0]);
        match action >> 1 {
            0 => {}
            1 => self.pump_loader(now),
            #[cfg(exact_local_calls)]
            2 => self.pump_after_activation(v, now),
            _ => unreachable!(),
        }
        action & 1 != 0
    }
}

pub(crate) fn admit_plan(plan: &exact_plan::Plan) -> Result<(), String> {
    let (x, ends, packages) = plan_features(plan);
    let mut dst = [0; 160];
    let n = k::ah_core_engine_boot(&x, &ends, &packages, &mut dst).unwrap();
    match n {
        0 => Ok(()),
        u32::MAX => Err("invalid plan projection".into()),
        len => Err(String::from_utf8(dst[..len as usize].to_vec()).unwrap()),
    }
}

// JNI owns the pointer. Only the opaque bits reach the shared dispatcher.
pub(crate) fn dispatch(handle: i64, mode: u32, a: u64, b: u64, c: u64) -> bool {
    k::ah_handle_dispatch(handle as u64, mode, a, b, c).unwrap()
}
