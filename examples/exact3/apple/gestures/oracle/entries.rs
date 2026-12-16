// A synchronous walk through every exported operation. Observe both the public answer and whether
// the adapter actually returned from a generated K call inside that entry.
use gestures::*;
#[cfg(adapted)]
static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(replacement)]
mod decoy {
    include!(env!("GESTURE_BINDINGS"));
}
#[cfg(any(adapted, replacement))]
static TRACE: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
#[cfg(any(adapted, replacement))]
fn completed(name: &'static str) {
    #[cfg(adapted)]
    CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    TRACE.lock().unwrap().push(name);
}
extern "C" fn port(_: *mut c_void, _: u32, _: *mut f64) -> bool {
    false
}
unsafe extern "C" fn visit(_: *const c_void, _: *mut c_void, _: Option<ExactReorderRowEmit>) {}
extern "C" fn emitted(ctx: *mut c_void, node: u64, wire: u32, _: *const u8, n: usize) {
    let v = unsafe { &mut *ctx.cast::<Vec<(u64, u32, usize)>>() };
    v.push((node, wire, n));
}
fn main() {
    use std::ptr::{null, null_mut};
    let mut result = Vec::<String>::new();
    macro_rules! observe {
        ($name:ident,$call:expr) => {{
            #[cfg(adapted)]
            CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
            #[cfg(any(adapted, replacement))]
            TRACE.lock().unwrap().clear();
            let answer = $call;
            #[cfg(any(adapted, replacement))]
            eprintln!(
                "observed {} {}",
                stringify!($name),
                TRACE.lock().unwrap().join(" ")
            );
            #[cfg(adapted)]
            if CALLS.load(std::sync::atomic::Ordering::Relaxed) == 0 {
                eprintln!("missing K completion {}", stringify!($name));
                std::process::exit(72);
            }
            result.push(format!("{} {:?}", stringify!($name), answer));
        }};
    }
    unsafe {
        let handle;
        observe!(session_create, {
            let p = exact_gesture_session_create();
            if p.is_null() {
                std::process::exit(73)
            }
            handle = p;
            !p.is_null()
        });
        // A pointer has no stable wire value. Only its presence is observable.
        *result.last_mut().unwrap() = "session_create live".into();
        let p = handle;
        let dsl = b"detents(translate, 0, 300, 600, resistance=0.2, scroll=yield)";
        observe!(
            register_dsl,
            exact_gesture_register_dsl(p, 10, dsl.as_ptr(), dsl.len())
        );
        observe!(
            scroll_arbitration,
            exact_gesture_scroll_arbitration(p, 1, 2)
        );
        observe!(
            observe_style,
            exact_gesture_observe_style(p, 10, 0, 0., 3., 0.)
        );
        observe!(
            step_pointer,
            exact_gesture_step_pointer(p, 1, 0, 50., 0., 0., 0., 0., [10].as_ptr(), 1)
        );
        observe!(advance, exact_gesture_advance(p, 0.01));
        observe!(next_deadline, exact_gesture_next_deadline(p));
        let mut v = [0.; 9];
        let mut n = [0; 4];
        let mut lo = 0.;
        let mut hi = 0.;
        let mut a = 0;
        observe!(
            sample_transform,
            exact_gesture_sample_transform(p, 10, 0.02, v.as_mut_ptr())
        );
        result.push(format!(
            "samples {:?}",
            v.map(|x| if x.is_nan() {
                f64::NAN.to_bits()
            } else {
                x.to_bits()
            })
        ));
        observe!(
            handoff_bounds,
            exact_gesture_handoff_bounds(p, 10, &mut lo, &mut hi)
        );
        observe!(detach_node, exact_gesture_detach_node(p, 10));
        observe!(take_haptics, exact_gesture_take_haptics(p, &mut a, 1));
        observe!(
            take_commits,
            exact_gesture_take_commits(p, null_mut(), None)
        );
        seed_drops(p);
        let mut calls = Vec::<(u64, u32, usize)>::new();
        observe!(take_commits, {
            let n = exact_gesture_take_commits(p, (&raw mut calls).cast(), Some(emitted));
            (n, calls)
        });
        observe!(
            reorder_sync_snapshot,
            exact_gesture_reorder_sync_snapshot(
                p,
                p,
                Some(visit),
                0.03,
                null_mut(),
                Some(port),
                None
            )
        );
        observe!(
            reorder_step_pointer,
            exact_gesture_reorder_step_pointer(
                p,
                2,
                0,
                1.,
                2.,
                0.04,
                null(),
                0,
                null_mut(),
                Some(port)
            )
        );
        observe!(
            reorder_refresh,
            exact_gesture_reorder_refresh(p, 0.05, u64::MAX, null_mut(), Some(port))
        );
        observe!(
            reorder_autoscroll,
            exact_gesture_reorder_autoscroll(p, &mut n[0], &mut a, &mut lo)
        );
        observe!(
            reorder_lifted,
            exact_gesture_reorder_lifted(p, 0.06, n.as_mut_ptr(), v.as_mut_ptr())
        );
        observe!(
            reorder_sibling_offsets,
            exact_gesture_reorder_sibling_offsets(p, 0.07, null_mut(), None)
        );
        observe!(
            reorder_available_actions,
            exact_gesture_reorder_available_actions(p, 10, null_mut(), None)
        );
        observe!(
            reorder_step_action,
            exact_gesture_reorder_step_action(p, 10, 0, 0, 0.08)
        );
        observe!(reorder_cancel, exact_gesture_reorder_cancel(p, 0.09));
        observe!(
            reorder_reject_hold,
            exact_gesture_reorder_reject_hold(p, 0.1)
        );
        observe!(session_free, exact_gesture_session_free(p));
    }
    println!("{}", result.join("\n"));
}
