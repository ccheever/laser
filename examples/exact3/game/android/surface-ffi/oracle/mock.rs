use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::{
    atomic::{AtomicU32, Ordering::Relaxed},
    Arc,
};
type Data = unsafe extern "C" fn(*mut (), *mut c_void, *mut c_void, i32) -> i32;
type Error = unsafe extern "C" fn(*mut (), *mut c_void, i32);
#[derive(Default)]
struct Ndk {
    stage: u32,
    code: i32,
    null: bool,
    log: Vec<u32>,
    config: Vec<i32>,
    data: Option<Data>,
    error: Option<Error>,
    ptr: *mut c_void,
}
thread_local! { static STATE:RefCell<Ndk>=RefCell::default(); }
fn result(op: u32) -> i32 {
    STATE.with_borrow_mut(|n| {
        n.log.push(op);
        if n.stage == op {
            n.code
        } else {
            0
        }
    })
}
unsafe fn supply(op: u32, p: *mut *mut ()) -> i32 {
    if !STATE.with_borrow(|n| n.stage == op && n.null) {
        *p = std::ptr::dangling_mut();
    }
    result(op)
}
#[no_mangle]
unsafe extern "C" fn AAudio_createStreamBuilder(p: *mut *mut ()) -> i32 {
    supply(1, p)
}
#[no_mangle]
unsafe extern "C" fn AAudioStreamBuilder_openStream(_: *mut (), p: *mut *mut ()) -> i32 {
    supply(2, p)
}
macro_rules! op {
    ($name:ident,$tag:expr) => {
        #[no_mangle]
        extern "C" fn $name(_: *mut ()) -> i32 {
            result($tag)
        }
    };
}
op!(AAudioStreamBuilder_delete, 3);
op!(AAudioStream_getSampleRate, 4);
op!(AAudioStream_close, 6);
op!(AAudioStream_requestStart, 9);
op!(AAudioStream_requestPause, 10);
op!(AAudioStream_requestStop, 11);
macro_rules! config {
    ($($name:ident),*)=>{$(#[no_mangle] extern "C" fn $name(_:*mut (),v:i32){
        STATE.with_borrow_mut(|n|n.config.push(v))
    })*}
}
config!(
    AAudioStreamBuilder_setDirection,
    AAudioStreamBuilder_setChannelCount,
    AAudioStreamBuilder_setFormat,
    AAudioStreamBuilder_setSharingMode,
    AAudioStreamBuilder_setPerformanceMode,
    AAudioStreamBuilder_setUsage,
    AAudioStreamBuilder_setContentType
);
#[no_mangle]
extern "C" fn AAudioStreamBuilder_setDataCallback(_: *mut (), d: Data, p: *mut c_void) {
    STATE.with_borrow_mut(|n| {
        n.ptr = p;
        n.data = Some(d)
    })
}
#[no_mangle]
extern "C" fn AAudioStreamBuilder_setErrorCallback(_: *mut (), d: Error, p: *mut c_void) {
    STATE.with_borrow_mut(|n| {
        n.ptr = p;
        n.error = Some(d)
    })
}
struct Pull(AtomicU32);
impl AudioPull for Pull {
    fn render_interleaved_realtime(&self, out: &mut [f32], rate: u32) -> u32 {
        assert_eq!(rate, 48000);
        self.0.store(out.len() as u32, Relaxed);
        u32::from(out.len() == 4)
    }
}
fn error_vector(v:&mut String,tag:u32,rc:i32,msg:&str){
    use std::fmt::Write;
    writeln!(v,"\tvar message:FixedArray[u8,80]=fixed_new()").unwrap();
    writeln!(v,"\tif as_error(tag:{tag},rc:{rc},edit dst:message.as_mut_slice())!={}: return false",msg.len()).unwrap();
    writeln!(v,"\tif not message.as_slice().eq_at(0,b{msg:?}): return false").unwrap();
}
fn traces(v: &mut String) {
    use std::fmt::Write;
    for (i, (stage, code, null)) in [
        (1, -1, false),
        (1, 0, true),
        (2, 0, true),
        (2, -2, false),
        (3, -1, false),
        (4, -4, false),
        (4, 0, false),
        (4, 48000, false),
        (4, i32::MAX, false),
        (6, -1, false),
        (9, -1, false),
        (10, -2, false),
        (11, 42, false),
        (4, i32::MIN+1, false),
    ]
    .into_iter()
    .enumerate()
    {
        STATE.set(Ndk {
            stage,
            code,
            null,
            ..Ndk::default()
        });
        let wake = Arc::new(AtomicU32::new(0));
        let copy = wake.clone();
        let pull = Arc::new(Pull(AtomicU32::new(0)));
        let opened = original::open_aaudio_stream(
            pull.clone(),
            Arc::new(move || {
                copy.fetch_add(1, Relaxed);
            }),
        );
        writeln!(
            v,
            "pub fn test_open_{i}() -> bool:\n\tvar j:FixedArray[u32,3]=fixed_new()"
        )
        .unwrap();
        let why = match opened {
            Ok(mut s) => {
                STATE.with_borrow_mut(|n| n.log.push(5));
                writeln!(v, "\tlet rate:u32={}", s.sample_rate_hz()).unwrap();
                for (id, result) in [
                    (9, s.request_start()),
                    (10, s.request_pause()),
                    (11, s.request_stop()),
                ] {
                    let ok=result.is_ok();
                    if let Err(Refusal(msg))=result{error_vector(v,id-5,code,&msg);}
                    let rc = if stage == id { code } else { 0 };
                    writeln!(v, "\tif as_control({rc})!={ok}: return false").unwrap();
                }
                if s.sample_rate_hz() == 48000 {
                    let (data, err, p) =
                        STATE.with_borrow(|n| (n.data.unwrap(), n.error.unwrap(), n.ptr));
                    let mut b = [0f32; 8];
                    for (user, audio, frames) in [
                        (false, true, 1),
                        (true, false, 1),
                        (true, true, 0),
                        (true, true, -1),
                        (true, true, 1),
                        (true, true, 2),
                        (true, true, 2),
                    ] {
                        pull.0.store(0, Relaxed);
                        let before = wake.load(Relaxed);
                        let was = s.is_disconnected();
                        unsafe {
                            data(
                                std::ptr::null_mut(),
                                if user { p } else { std::ptr::null_mut() },
                                if audio {
                                    b.as_mut_ptr().cast()
                                } else {
                                    std::ptr::null_mut()
                                },
                                frames,
                            );
                        }
                        let len = pull.0.load(Relaxed);
                        writeln!(v,"\tif as_pull(user:{user},data:{audio},frames:{frames})!={len}: return false").unwrap();
                        let swap = s.is_disconnected() && (!was || len == 4);
                        assert_eq!(wake.load(Relaxed) - before, u32::from(swap && !was));
                        writeln!(
                            v,
                            "\tif as_wake(user:{user},error:false,mismatch:{})!={}: return false",
                            len == 4,
                            u32::from(swap)
                        )
                        .unwrap();
                    }
                    for user in [false, true] {
                        let before = wake.load(Relaxed);
                        unsafe {
                            err(
                                std::ptr::null_mut(),
                                if user { p } else { std::ptr::null_mut() },
                                -1,
                            )
                        }
                        writeln!(
                            v,
                            "\tif as_wake(user:{user},error:true,mismatch:false)!={}: return false",
                            2 * (wake.load(Relaxed) - before)
                        )
                        .unwrap();
                    }
                }
                drop(s);
                0
            }
            Err(Refusal(msg)) => {
                error_vector(v,if stage==4{3}else{stage},code,&msg);
                if msg.starts_with("AAudio_create") {
                    1
                } else if msg.starts_with("AAudioStreamBuilder") {
                    2
                } else {
                    assert!(msg.starts_with("AAudioStream_getSampleRate"));
                    3
                }
            }
        };
        assert_eq!(Arc::strong_count(&pull), 1);
        let mut last = 0;
        STATE.with_borrow(|n|{
            if !n.config.is_empty(){
                let bits=n.config.iter().rev().fold(0u64,|acc,&x|acc*256+x as u64);
                writeln!(v,"\tif as_config()!={bits}: return false").unwrap();
            }
            let mut log=n.log.clone();
            if n.data.is_some(){log.push(7)}
            log.push(8);
            for op in log.into_iter().filter(|x|*x<=8){
                let rc=if last==stage{code}else{0};
                writeln!(v,"\tif as_step(edit job:j.as_mut_slice(),rc:{rc},present:{})!={op}: return false",last!=stage||!null).unwrap();
                last=op;
            }
        });
        if why == 0 {
            writeln!(v, "\tif j[2]!=rate: return false").unwrap();
        }
        writeln!(v, "\treturn j[1]=={why}").unwrap();
    }
    writeln!(v,"pub fn test_short_job() -> bool:\n\tvar j:FixedArray[u32,2]=fixed_new()\n\treturn as_step(edit job:j.as_mut_slice(),rc:0,present:false)==0").unwrap();
}
