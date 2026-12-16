// Same public test hooks appended after each module in scratch.
pub(super) fn callback(msg: u32, wp: usize, lp: isize) -> isize {
    unsafe { procedure(1usize as HWND, msg, wp, lp) }
}
pub(super) fn draw(frame: &Frame) -> Result<(), String> {
    present(1usize as HWND, frame)
}
