thread_local! {
    static CAPTURE: Cell<crate::k::CCCapture> = Cell::new(Default::default());
}
fn capture(event: u32, charge: u64) -> u64 {
    CAPTURE.with(|cell| {
        let mut state = [cell.get()];
        let result =
            crate::k::cc_capture_event(event, cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping)))), charge, &mut state).unwrap();
        cell.set(state[0]);
        result
    })
}
pub fn start_layout_capture() {
    capture(0, 0);
}
pub fn stop_layout_capture() -> u64 {
    capture(2, 0)
}
