// Test-only switches installed on the binding after a successful native return.
use std::cell::Cell;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    Normal,
    ReserveZero,
    WriteZero,
    Tag,
    Length,
    ReserveTrap,
    WriteTrap,
}
use Fault::*;
thread_local! {
    static MODE: Cell<Fault> = const { Cell::new(Normal) };
    static CALLS: Cell<u8> = const { Cell::new(0) };
}
pub(crate) fn begin(fault: Fault) {
    CALLS.set(0);
    MODE.set(fault);
}
pub(crate) fn end() -> u8 {
    MODE.set(Normal);
    CALLS.get()
}
pub(crate) fn reserve(size: &mut u32) -> Result<(), super::LaserError> {
    CALLS.set(CALLS.get() | 1);
    match MODE.get() {
        ReserveZero => *size = 0,
        ReserveTrap => return Err(super::LaserError::OverflowTrap),
        _ => (),
    }
    Ok(())
}
pub(crate) fn write(end: &mut u32, dst: &mut [u8]) -> Result<(), super::LaserError> {
    CALLS.set(CALLS.get() | 2);
    match MODE.get() {
        WriteZero => *end = 0,
        Tag => dst[0] = 9,
        Length => *end -= 1,
        WriteTrap => return Err(super::LaserError::BoundsTrap),
        _ => (),
    }
    Ok(())
}
