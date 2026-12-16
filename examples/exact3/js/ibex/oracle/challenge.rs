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
    Storage,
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

// Storage probes run independently on the test thread. The altered result
// must be visible from the consumer after a successful foreign call.
pub(crate) fn bytes(dst: &mut [u8]) -> Result<(), super::LaserError> {
    if MODE.get() == Storage && !dst.is_empty() {
        dst[0] = b'X';
        CALLS.set(CALLS.get() | 16);
    }
    Ok(())
}
pub(crate) fn meter(event: u32, dst: &mut super::IbxMeter) -> Result<(), super::LaserError> {
    if MODE.get() == Storage && event == 6 {
        dst.fuel = 12345678;
        CALLS.set(CALLS.get() | 16);
    }
    Ok(())
}
pub(crate) fn lookup(slot: &mut u64) -> Result<(), super::LaserError> {
    if MODE.get() == Storage && *slot == 4294967297 {
        *slot = 4294967296;
        CALLS.set(CALLS.get() | 16);
    }
    Ok(())
}

pub(crate) fn dispatch(ok: bool, send: &mut super::LocalRequest) -> Result<(), super::LaserError> {
    if ok && std::env::var("IBX_PAUSED_SEED").as_deref() == Ok("dispatch") {
        send.id = 0;
    }
    Ok(())
}
pub(crate) fn resume(ok: bool, run: &mut super::IbxLocalResume) -> Result<(), super::LaserError> {
    if ok {
        match std::env::var("IBX_PAUSED_SEED").as_deref() {
            Ok("root") => run.call = 0,
            Ok("inner") => run.id = 0,
            _ => {}
        }
    }
    Ok(())
}
