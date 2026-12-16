//! Synchronous service for TaJni's table requests. All JNI targets here use
//! little-endian jvalue slots with eight-byte stride and at most 64-bit pointers.
use super::{AndroidShaperBridge, HostShapeRequest, HostShapedRun, project_run};
use exact_layout::FontMetrics;
use std::{
    cell::RefCell,
    ffi::{c_char, c_void},
    marker::PhantomData,
    ptr,
};
mod binding {
    include!(concat!(env!("TA_ABI"), "/jni_owner.rs"));
}
use binding::host::Session;
type Table = *const *const *const c_void;
type Obj = *mut c_void;
type Inputs<'a> = [&'a str; 3];

// jni.h table offsets used to select each foreign calling convention.
const FN_GET_ENV: u32 = 6;
const FN_EXCEPTION_CLEAR: u32 = 17;
const FN_NEW_GLOBAL_REF: u32 = 21;
const FN_DELETE_GLOBAL_REF: u32 = 22;
const FN_DELETE_LOCAL_REF: u32 = 23;
const FN_GET_OBJECT_CLASS: u32 = 31;
const FN_GET_METHOD_ID: u32 = 33;
const FN_CALL_OBJECT_METHOD_A: u32 = 36;
const FN_NEW_STRING: u32 = 163;
const FN_GET_ARRAY_LENGTH: u32 = 171;
const FN_GET_BYTE_ARRAY_REGION: u32 = 200;
const FN_GET_INT_ARRAY_REGION: u32 = 203;
const FN_GET_FLOAT_ARRAY_REGION: u32 = 205;
const FN_EXCEPTION_CHECK: u32 = 228;

pub struct JniAndroidShaperBridge(RefCell<Session>, PhantomData<Obj>);

struct Output {
    ok: u32,
    wire: Vec<u8>,
    raw: Vec<u32>,
}

impl JniAndroidShaperBridge {
    /// # Safety
    /// The VM, attached thread's environment and session-local shaper must
    /// be live JNI pointers. Keep the VM live through drop.
    pub unsafe fn new(vm: Table, env: Table, local: Obj, api_level: i32) -> Option<Self> {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        let args = [
            vm as u64,
            env as u64,
            local as u64,
            api_level as u32 as u64,
            0,
        ];
        let out = unsafe { drive(&mut s, 0, &args, [""; 3]) };
        if out.ok == 0 {
            return None;
        }
        Some(Self(RefCell::new(s), PhantomData))
    }
    fn run(&mut self, job: u32, v: [u64; 5], text: Inputs<'_>) -> (Vec<u8>, Vec<u32>) {
        let s = self.0.get_mut();
        // SAFETY: new establishes the VM lifetime and the synchronous driver
        // borrows each array only for the duration of the corresponding call.
        let out = unsafe { drive(s, job, &v, text) };
        let n = s
            .finish(0, out.ok, u32::try_from(v[2]).unwrap(), &out.wire, &out.raw)
            .unwrap();
        assert_ne!(n, 0);
        let mut data = vec![0; n as usize];
        assert!(s.read(0, &mut data).unwrap());
        (out.wire, data)
    }
}
impl Drop for JniAndroidShaperBridge {
    fn drop(&mut self) {
        unsafe {
            drive(self.0.get_mut(), 4, &[0; 5], [""; 3]);
        }
    }
}

unsafe fn drive(s: &mut Session, mut op: u32, v: &[u64; 5], text: Inputs<'_>) -> Output {
    let mut q = [0u64; 11];
    let (mut answer, mut code) = (0, 0);
    let mut wire = Vec::new();
    let mut raw = Vec::new();
    loop {
        let slot = s.turn(0, op, v, answer, code, &mut q).unwrap();
        if slot <= 1 {
            return Output {
                ok: slot,
                wire,
                raw,
            };
        }
        op = 5;
        code = 0;
        let receiver = q[0] as Table;
        let obj = q[1] as Obj;
        // SAFETY: the K owner chooses a JNI 1.6 table and slot. These are
        // the corresponding jni.h signatures. Buffers outlive the calls.
        macro_rules! call {
            (($($ty:ty),*) -> $ret:ty $(,$arg:expr)*) => {{
                let f:unsafe extern "C" fn(Table,$($ty),*)->$ret =
                    std::mem::transmute(*(*receiver).add(slot as usize));
                f(receiver,$($arg),*)
            }}
        }
        answer = unsafe {
            match slot {
                FN_GET_ENV => {
                    let mut env = ptr::null_mut();
                    code = call!((*mut Obj,i32)->i32,&mut env,i32::try_from(q[1]).unwrap()) as u32;
                    env as u64
                }
                FN_EXCEPTION_CLEAR => {
                    call! (()->());
                    0
                }
                FN_NEW_GLOBAL_REF | FN_GET_OBJECT_CLASS => call!((Obj)->Obj,obj) as u64,
                FN_DELETE_GLOBAL_REF | FN_DELETE_LOCAL_REF => {
                    call!((Obj)->(),obj);
                    0
                }
                FN_GET_METHOD_ID => {
                    let mut names = [0; 96];
                    let off = s.method(0, &mut names).unwrap() as usize;
                    call!((Obj,*const c_char,*const c_char)->Obj,obj,names.as_ptr().cast(),names[off..].as_ptr().cast())
                        as u64
                }
                FN_CALL_OBJECT_METHOD_A => {
                    call!((Obj,Obj,*const u64)->Obj,obj,q[2] as Obj,q[3..].as_ptr()) as u64
                }
                FN_NEW_STRING => {
                    let mut chars = Vec::new();
                    let field = text[q[1] as usize];
                    for part in super::pages(field).chain(field.is_empty().then_some("")) {
                        let bytes = part.as_bytes();
                        let mut dst = vec![0; bytes.len()];
                        let n = s.units(0, bytes, &mut dst).unwrap() as usize;
                        chars.extend(dst[..n].iter().map(|&c| u16::try_from(c).unwrap()));
                    }
                    let p = if chars.is_empty() {
                        ptr::null()
                    } else {
                        chars.as_ptr()
                    };
                    call!((*const u16,i32)->Obj,p,chars.len() as i32) as u64
                }
                FN_GET_ARRAY_LENGTH => call!((Obj)->i32,obj) as u32 as u64,
                FN_GET_BYTE_ARRAY_REGION => {
                    wire.resize(usize::try_from(q[2]).unwrap(), 0u8);
                    call!((Obj,i32,i32,*mut i8)->(),obj,0,i32::try_from(q[2]).unwrap(),wire.as_mut_ptr().cast());
                    0
                }
                FN_GET_INT_ARRAY_REGION => {
                    raw.resize(usize::try_from(q[2]).unwrap(), 0u32);
                    call!((Obj,i32,i32,*mut i32)->(),obj,0,i32::try_from(q[2]).unwrap(),raw.as_mut_ptr().cast());
                    0
                }
                FN_GET_FLOAT_ARRAY_REGION => {
                    raw.resize(usize::try_from(q[2]).unwrap(), 0u32);
                    call!((Obj,i32,i32,*mut f32)->(),obj,0,i32::try_from(q[2]).unwrap(),raw.as_mut_ptr().cast());
                    0
                }
                FN_EXCEPTION_CHECK => call! (()->u8) as u64,
                _ => unreachable!(),
            }
        };
    }
}

impl AndroidShaperBridge for JniAndroidShaperBridge {
    fn provider_version(&self) -> String {
        let mut dst = [0; 24];
        let n = self.0.borrow_mut().version(0, &mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }
    fn shape_run(&mut self, r: &HostShapeRequest<'_>) -> HostShapedRun {
        let (wire, data) = self.run(
            1,
            [
                r.target_utf16_start as u64,
                r.target_utf16_len as u64,
                r.size.to_bits() as u64,
                r.weight as u64,
                r.rtl as u64,
            ],
            [r.context, r.face_key, r.lang_tag],
        );
        project_run(&wire, &data)
    }
    fn font_metrics(&mut self, key: &str, size: f32, weight: u16) -> FontMetrics {
        let (_, d) = self.run(
            2,
            [0, 0, size.to_bits() as u64, weight as u64, 0],
            [key, "", ""],
        );
        let f = |i: usize| f32::from_bits(d[i]);
        FontMetrics {
            ascent: f(0),
            descent: f(1),
            line_gap: f(2),
            x_height: f(3),
            alphabetic_baseline: f(4),
            ideographic_baseline: f(5),
            hanging_baseline: f(6),
        }
    }
    fn word_boundaries(&mut self, text: &str, lang: &str) -> Option<Vec<usize>> {
        let (_, d) = self.run(3, [0; 5], [text, lang, ""]);
        (d[0] != 0).then(|| d[1..].iter().map(|&n| n as usize).collect())
    }
}
