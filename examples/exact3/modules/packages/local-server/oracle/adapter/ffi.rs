/// Result of every C ABI and JNI call; JNI returns it negated where a value is expected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ExactLocalServerStatus {
    Ok = 0,
    NullHandle = 1,
    NonLoopbackHost = 2,
    BindFailed = 3,
    UnknownListener = 4,
    NullRecord = 5,
}

/// One bound listener: its session-scoped id, its port, and its address family (4 or 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct ExactListenerRecord {
    pub listener_id: u64,
    pub port: u16,
    pub family: u8,
}

/// One session's listeners, owned by the adapter that created the handle.
pub struct ExactLocalServerHandle {
    session: Mutex<LocalServerSession>,
}

use crate::{k::*, LocalServerError, LocalServerSession, LoopbackHost};
use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};
use ExactLocalServerStatus as Status;
fn status(s: i32) -> Status {
    [
        Status::Ok,
        Status::NullHandle,
        Status::NonLoopbackHost,
        Status::BindFailed,
        Status::UnknownListener,
        Status::NullRecord,
    ][s as usize]
}
impl Drop for ExactLocalServerHandle {
    fn drop(&mut self) {
        self.session
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .destroy()
    }
}
#[no_mangle]
pub extern "C" fn exact_local_server_session_create() -> *mut ExactLocalServerHandle {
    assert_eq!(ls_ffi(0, false, false, 0, 0, false).unwrap(), -1);
    Box::into_raw(Box::new(ExactLocalServerHandle {
        session: Mutex::default(),
    }))
}
unsafe fn bind(
    handle: *const ExactLocalServerHandle,
    h: i32,
    p: i32,
    out: *mut ExactListenerRecord,
) -> Status {
    let op = ls_ffi(1, !handle.is_null(), !out.is_null(), h, p, true).unwrap();
    if op != -2 {
        return status(op);
    }
    let mut session = unsafe { &*handle }
        .session
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let r = session.bind_loopback_at(LoopbackHost::from_code(h as u8).unwrap(), p as u16);
    let code = ls_status(
        true,
        r.is_ok(),
        matches!(r, Err(LocalServerError::NonLoopbackRefused(_))),
    )
    .unwrap();
    if code == 0 {
        let (listener_id, addr) = r.unwrap();
        unsafe {
            out.write(ExactListenerRecord {
                listener_id,
                port: addr.port(),
                family: ls_family(h as u32).unwrap() as u8,
            })
        }
    }
    status(code)
}
#[no_mangle]
pub unsafe extern "C" fn exact_local_server_bind_loopback(
    handle: *const ExactLocalServerHandle,
    h: u8,
    p: u16,
    out: *mut ExactListenerRecord,
) -> Status {
    unsafe { bind(handle, h.into(), p.into(), out) }
}
unsafe fn close(handle: *const ExactLocalServerHandle, id: u64, valid: bool) -> Status {
    let op = ls_ffi(3, !handle.is_null(), true, 0, 0, valid).unwrap();
    if op != -4 {
        return status(op);
    }
    let ok = unsafe { &*handle }
        .session
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .close_listener(id);
    status(ls_status(false, ok, false).unwrap())
}
#[no_mangle]
pub unsafe extern "C" fn exact_local_server_close_listener(
    handle: *const ExactLocalServerHandle,
    id: u64,
) -> Status {
    unsafe { close(handle, id, true) }
}
#[no_mangle]
pub unsafe extern "C" fn exact_local_server_session_destroy(
    slot: *mut *mut ExactLocalServerHandle,
) {
    let live = unsafe { slot.as_ref() }.is_some_and(|s| !s.is_null());
    if ls_ffi(4, live, true, 0, 0, true).unwrap() == -5 {
        unsafe { drop(Box::from_raw(slot.replace(std::ptr::null_mut()))) }
    }
}
#[no_mangle]
pub extern "system" fn Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCreateSession(
    _: *mut c_void,
    _: *mut c_void,
) -> i64 {
    exact_local_server_session_create() as i64
}
#[no_mangle]
pub unsafe extern "system" fn Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback(
    _: *mut c_void,
    _: *mut c_void,
    h: i64,
    host: i32,
    port: i32,
) -> i64 {
    let mut r = ExactListenerRecord::default();
    let s = unsafe { bind(h as *const _, host, port, &mut r) };
    ls_jni(s as i32, r.listener_id as i64).unwrap()
}
#[no_mangle]
pub unsafe extern "system" fn Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeListenerPort(
    _: *mut c_void,
    _: *mut c_void,
    h: i64,
    id: i64,
) -> i32 {
    let op = ls_ffi(2, h != 0, true, 0, 0, id >= 0).unwrap();
    if op != -3 {
        return ls_jni(op, 0).unwrap() as i32;
    }
    let session = unsafe { &*(h as *const ExactLocalServerHandle) }
        .session
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let port = session.listener_addr(id as u64).map(|a| a.port());
    ls_jni(
        ls_status(false, port.is_some(), false).unwrap(),
        port.unwrap_or_default().into(),
    )
    .unwrap() as i32
}
#[no_mangle]
pub unsafe extern "system" fn Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCloseListener(
    _: *mut c_void,
    _: *mut c_void,
    h: i64,
    id: i64,
) -> i32 {
    unsafe { close(h as *const _, id as u64, id >= 0) as i32 }
}
#[no_mangle]
pub unsafe extern "system" fn Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeDestroySession(
    _: *mut c_void,
    _: *mut c_void,
    h: i64,
) {
    unsafe { exact_local_server_session_destroy(&mut (h as *mut ExactLocalServerHandle)) }
}
