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
    ReadValue,
    ReadUsed,
    ReadMessage,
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
pub(crate) fn read(step: &mut super::IbxRead) -> Result<(), super::LaserError> {
    CALLS.set(CALLS.get() | 4);
    if step.fault == 0 {
        match MODE.get() {
            ReadValue => step.value += 1,
            ReadUsed => step.used = 0,
            _ => (),
        }
    }
    Ok(())
}
pub(crate) fn detail(dst: &mut [u8]) -> Result<(), super::LaserError> {
    CALLS.set(CALLS.get() | 8);
    if MODE.get() == ReadMessage {
        dst[0] = b'T'
    }
    Ok(())
}
