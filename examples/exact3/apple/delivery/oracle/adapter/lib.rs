//! Raw C loans end before the call returns. Only owned dependency handles
//! and the two buffers selected by K survive between calls.
include!(env!("BINDINGS"));
pub use exact_delivery::host::{
    BootstrapTrust, CrashMarkerSlot, HostConfig, HostSession, SignedUpdateBundle,
    SignedUpdateMetadata,
};
use exact_delivery::{PriorTermination, ReleaseId};
use std::{ffi::c_void, fs::File, io::BufReader, path::PathBuf, ptr, slice};

pub struct AppleDeliveryHost {
    session: Option<HostSession>,
    reply: Vec<u8>,
    error: Vec<u8>,
    publication: AdPublication,
}
impl AppleDeliveryHost {
    pub fn open_json(config: &[u8]) -> Result<Self, String> {
        Self::open_json_with_prior(config, prior(0))
    }
    pub fn open_json_with_prior(config: &[u8], prior: PriorTermination) -> Result<Self, String> {
        Self::from_launch(HostSession::launch_json(config, prior).map_err(|e| e.to_string()))
    }
    pub fn open_bootstrap_json(
        config: &[u8],
        store: PathBuf,
        dir: PathBuf,
        assets: &[u8],
        prior: PriorTermination,
    ) -> Result<Self, String> {
        Self::from_launch(
            HostSession::launch_bootstrap_assets_json(config, store, dir, assets, prior)
                .map_err(|e| e.to_string()),
        )
    }
    fn from_launch(result: Result<HostSession, String>) -> Result<Self, String> {
        match ad_finish(8, result.is_ok(), false, false).unwrap() {
            1 => Ok(Self {
                session: Some(result.ok().unwrap()),
                reply: vec![],
                error: vec![],
                publication: AdPublication::default(),
            }),
            _ => Err(result.err().unwrap()),
        }
    }
    pub fn session(&self) -> Option<&HostSession> {
        ad_handle(true, true, self.session.is_some())
            .unwrap()
            .then(|| self.session.as_ref().unwrap())
    }
    pub fn session_mut(&mut self) -> Option<&mut HostSession> {
        ad_handle(true, true, self.session.is_some())
            .unwrap()
            .then(|| self.session.as_mut().unwrap())
    }
}

fn prior(id: u64) -> PriorTermination {
    if del_prior(id).unwrap() {
        exact_delivery::host::prior_from_boot_id(id)
    } else {
        PriorTermination::Unknown
    }
}
fn message(code: u32) -> String {
    let mut buf = [0; 64];
    let n = ad_error(code, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
#[derive(Clone, Copy)]
struct Loan(*const u8, usize);
const EMPTY: Loan = Loan(ptr::null(), 0);
impl Loan {
    fn bad(self) -> u32 {
        (self.0.is_null() && self.1 != 0) as u32
    }
    unsafe fn bytes(&self) -> &[u8] {
        if self.0.is_null() {
            &[]
        } else {
            slice::from_raw_parts(self.0, self.1)
        }
    }
    unsafe fn text(&self) -> &str {
        std::str::from_utf8(self.bytes()).unwrap()
    }
}
type Raw = *mut c_void;
fn boxed(r: Result<AppleDeliveryHost, String>) -> Raw {
    Box::into_raw(Box::new(r.unwrap_or_else(|error| AppleDeliveryHost {
        session: None,
        reply: vec![],
        publication: AdPublication { reply: 0, error: error.len() as u64 },
        error: error.into_bytes(),
    })))
    .cast()
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_open(p: *const u8, n: usize) -> Raw {
    exact_delivery_open_with_prior(p, n, 0)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_open_with_prior(p: *const u8, n: usize, id: u64) -> Raw {
    let config = Loan(p, n);
    boxed(
        match ad_open(false, config.bad(), config.bytes(), &[], &[], &[]).unwrap() {
            100 => AppleDeliveryHost::open_json_with_prior(config.bytes(), prior(id)),
            code => Err(message(code)),
        },
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_open_bootstrap(
    p: *const u8,
    n: usize,
    s: *const u8,
    sn: usize,
    e: *const u8,
    en: usize,
    a: *const u8,
    an: usize,
    id: u64,
) -> Raw {
    let (c, s, e, a) = (Loan(p, n), Loan(s, sn), Loan(e, en), Loan(a, an));
    let bad = c.bad() | (s.bad() << 1) | (e.bad() << 2) | (a.bad() << 3);
    boxed(
        match ad_open(true, bad, c.bytes(), s.bytes(), e.bytes(), a.bytes()).unwrap() {
            op @ (101 | 102) => AppleDeliveryHost::open_bootstrap_json(
                c.bytes(),
                s.text().into(),
                e.text().into(),
                if op == 101 { b"{}" } else { a.bytes() },
                prior(id),
            ),
            code => Err(message(code)),
        },
    )
}

type Output = (*mut *const u8, *mut usize);
const NONE: Output = (ptr::null_mut(), ptr::null_mut());
unsafe fn clear((p, n): Output) {
    if !p.is_null() {
        *p = ptr::null()
    }
    if !n.is_null() {
        *n = 0
    }
}
fn clock() -> Option<u64> {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let secs = t.as_ref().map_or(0, |d| d.as_secs());
    ad_clock(t.is_ok(), secs).unwrap().then_some(secs)
}

unsafe fn dispatch(
    raw: Raw,
    op: u32,
    data: Loan,
    blob: Loan,
    path: Loan,
    time: u64,
    output: Output,
    now: impl FnOnce() -> Option<u64>,
) -> bool {
    if !ad_handle(!raw.is_null(), false, false).unwrap() {
        clear(output);
        return false;
    }
    let h = &mut *raw.cast::<AppleDeliveryHost>();
    let mut manifest = [0; 32];
    let mut digest = [0; 32];
    let bad = data.bad() | (blob.bad() << 1) | (path.bad() << 2);
    let live = h.session.is_some();
    let mut diagnostic = [0; 96];
    let mut document = AdDocument::default();
    let request = match op {
        4 | 7 => {
            let bytes = data.bytes();
            document.size = bytes.len() as u64;
            loop {
                let start = document.offset as usize;
                let n = ad_window(document.size - document.offset).unwrap() as usize;
                let action = ad_document(op, live, bad, time, &mut document,
                    &bytes[start..start+n], &mut diagnostic).unwrap();
                if action != 15 { break action; }
            }
        }
        _ => ad_step(op, live, bad, data.bytes(), blob.bytes(), path.bytes(),
                     &mut manifest, &mut digest).unwrap(),
    };
    let id = ReleaseId {
        sequence: time,
        manifest_sha256: manifest,
    };
    let result: Result<Vec<u8>, String> = match request {
        0 => {
            clear(output);
            return false;
        }
        16 => Err(String::from_utf8(diagnostic[..document.error as usize].to_vec()).unwrap()),
        50 => {
            let file = File::open(path.text());
            match ad_file(live, file.is_ok()).unwrap() {
                13 => {
                    let detail = file.unwrap_err().to_string();
                    let fill = |dst: &mut [u8]| {
                        ad_file_error(path.bytes(), detail.as_bytes(), dst).unwrap() as usize
                    };
                    let mut bytes = vec![0; fill(&mut [])];
                    assert_eq!(fill(&mut bytes), bytes.len());
                    Err(String::from_utf8(bytes).unwrap())
                }
                106 => h
                    .session
                    .as_mut()
                    .unwrap()
                    .stage_blob_reader(id, digest, BufReader::new(file.unwrap()))
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                code => Err(message(code)),
            }
        }
        101..=115 => {
            let s = h.session.as_mut().unwrap();
            match request {
                101 => Ok(s.status_json().into_bytes()),
                102 => s.open_asset(data.text()).map_err(|e| e.to_string()),
                103 => s
                    .report_unhealthy(data.text(), time)
                    .map(|r| HostSession::active_release_json(r).into_bytes())
                    .map_err(|e| e.to_string()),
                104 => s
                    .stage_metadata_reply_json(data.bytes(), time)
                    .map(String::into_bytes)
                    .map_err(|e| e.to_string()),
                105 => s
                    .activate(id, now)
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                107 => s
                    .stage_and_activate_json(data.bytes(), time, now)
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                108 => s
                    .mark_first_pixel(time)
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                109 => s
                    .mark_healthy(time)
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                110 => s
                    .mark_abnormal_exit(time)
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                111 => s
                    .mark_clean_exit()
                    .map(|_| vec![])
                    .map_err(|e| e.to_string()),
                112 => s.suspend().map(|_| vec![]).map_err(|e| e.to_string()),
                113 => s.resume().map(|_| vec![]).map_err(|e| e.to_string()),
                114 => {
                    s.abandon();
                    Ok(vec![])
                }
                _ => unreachable!(),
            }
        }
        code => Err(message(code)),
    };
    let (p, n) = output;
    let ok = result.is_ok();
    let bytes = result.unwrap_or_else(String::into_bytes);
    let mut diagnostic = [0; 64];
    match ad_publish(&mut h.publication, op, ok, !p.is_null(), !n.is_null(),
                     bytes.len() as u64, &mut diagnostic).unwrap() {
        0 => {
            h.error = bytes;
            clear(output);
            false
        }
        1 => true,
        2 => {
            h.reply = bytes;
            assert_eq!(h.publication.reply, h.reply.len() as u64);
            *p = h.reply.as_ptr();
            *n = h.publication.reply as usize;
            true
        }
        12 => {
            h.error = diagnostic[..h.publication.error as usize].to_vec();
            false
        }
        _ => unreachable!(),
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_status(
    raw: *mut c_void,
    out_ptr: *mut *const u8,
    out_len: *mut usize,
) -> bool {
    dispatch(raw, 1, EMPTY, EMPTY, EMPTY, 0, (out_ptr, out_len), clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_open_asset(
    raw: *mut c_void,
    name: *const u8,
    name_len: usize,
    out_ptr: *mut *const u8,
    out_len: *mut usize,
) -> bool {
    dispatch(
        raw,
        2,
        Loan(name, name_len),
        EMPTY,
        EMPTY,
        0,
        (out_ptr, out_len),
        clock,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_report_unhealthy(
    raw: *mut c_void,
    reason: *const u8,
    reason_len: usize,
    now_ms: u64,
    out_ptr: *mut *const u8,
    out_len: *mut usize,
) -> bool {
    dispatch(
        raw,
        3,
        Loan(reason, reason_len),
        EMPTY,
        EMPTY,
        now_ms,
        (out_ptr, out_len),
        clock,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_stage_metadata(
    raw: *mut c_void,
    metadata: *const u8,
    metadata_len: usize,
    now_unix_secs: u64,
    out_ptr: *mut *const u8,
    out_len: *mut usize,
) -> bool {
    dispatch(
        raw,
        4,
        Loan(metadata, metadata_len),
        EMPTY,
        EMPTY,
        now_unix_secs,
        (out_ptr, out_len),
        clock,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_activate(
    raw: *mut c_void,
    sequence: u64,
    manifest_hex: *const u8,
    manifest_len: usize,
) -> bool {
    activate_with_clock(raw, sequence, manifest_hex, manifest_len, clock)
}
pub unsafe fn activate_with_clock(
    raw: *mut c_void,
    sequence: u64,
    manifest_hex: *const u8,
    manifest_len: usize,
    now: impl FnOnce() -> Option<u64>,
) -> bool {
    dispatch(
        raw,
        5,
        Loan(manifest_hex, manifest_len),
        EMPTY,
        EMPTY,
        sequence,
        NONE,
        now,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_stage_blob_file(
    raw: *mut c_void,
    sequence: u64,
    manifest_hex: *const u8,
    manifest_len: usize,
    digest_hex: *const u8,
    digest_len: usize,
    path: *const u8,
    path_len: usize,
) -> bool {
    dispatch(
        raw,
        6,
        Loan(manifest_hex, manifest_len),
        Loan(digest_hex, digest_len),
        Loan(path, path_len),
        sequence,
        NONE,
        clock,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_apply_update(
    raw: *mut c_void,
    bundle: *const u8,
    bundle_len: usize,
    now_unix_secs: u64,
) -> bool {
    apply_update_with_clock(raw, bundle, bundle_len, now_unix_secs, clock)
}
pub unsafe fn apply_update_with_clock(
    raw: *mut c_void,
    bundle: *const u8,
    bundle_len: usize,
    now_unix_secs: u64,
    now: impl FnOnce() -> Option<u64>,
) -> bool {
    dispatch(
        raw,
        7,
        Loan(bundle, bundle_len),
        EMPTY,
        EMPTY,
        now_unix_secs,
        NONE,
        now,
    )
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_mark_first_pixel(raw: *mut c_void, now_ms: u64) -> bool {
    dispatch(raw, 8, EMPTY, EMPTY, EMPTY, now_ms, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_mark_healthy(raw: *mut c_void, now_ms: u64) -> bool {
    dispatch(raw, 9, EMPTY, EMPTY, EMPTY, now_ms, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_mark_abnormal_exit(raw: *mut c_void, now_ms: u64) -> bool {
    dispatch(raw, 10, EMPTY, EMPTY, EMPTY, now_ms, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_mark_clean_exit(raw: *mut c_void) -> bool {
    dispatch(raw, 11, EMPTY, EMPTY, EMPTY, 0, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_suspend(raw: *mut c_void) -> bool {
    dispatch(raw, 12, EMPTY, EMPTY, EMPTY, 0, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_resume(raw: *mut c_void) -> bool {
    dispatch(raw, 13, EMPTY, EMPTY, EMPTY, 0, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_abandon(raw: *mut c_void) -> bool {
    dispatch(raw, 14, EMPTY, EMPTY, EMPTY, 0, NONE, clock)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_crash_marker_retain(raw: Raw) -> Raw {
    let slot = raw
        .cast::<AppleDeliveryHost>()
        .as_ref()
        .and_then(AppleDeliveryHost::session);
    if ad_handle(!raw.is_null(), true, slot.is_some()).unwrap() {
        Box::into_raw(Box::new(slot.unwrap().crash_marker_slot())).cast()
    } else {
        ptr::null_mut()
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_crash_marker_mark(raw: *const c_void, t: u64) -> bool {
    ad_handle(!raw.is_null(), false, false).unwrap() && (*raw.cast::<CrashMarkerSlot>()).mark(t)
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_crash_marker_release(raw: Raw) {
    if ad_handle(!raw.is_null(), false, false).unwrap() {
        drop(Box::from_raw(raw.cast::<CrashMarkerSlot>()))
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_has_boot_attempt(raw: *const c_void) -> bool {
    let slot = raw
        .cast::<AppleDeliveryHost>()
        .as_ref()
        .and_then(AppleDeliveryHost::session);
    ad_handle(!raw.is_null(), true, slot.is_some()).unwrap() && slot.unwrap().boot_id().is_some()
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_error(raw: Raw, len: *mut usize) -> *const u8 {
    if !ad_handle(!raw.is_null(), false, false).unwrap() {
        clear((ptr::null_mut(), len));
        return ptr::null();
    }
    let host = &*raw.cast::<AppleDeliveryHost>();
    let error = &host.error[..host.publication.error as usize];
    if !len.is_null() {
        *len = error.len()
    }
    error.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn exact_delivery_close(raw: Raw) {
    if ad_handle(!raw.is_null(), false, false).unwrap() {
        drop(Box::from_raw(raw.cast::<AppleDeliveryHost>()))
    }
}
