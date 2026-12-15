struct Directory;
const ERROR_SHARING_VIOLATION: u32 = 32;
const ERROR_DIR_NOT_EMPTY: u32 = 145;
fn attempts() -> u32 { TRACE.with(|t| t.borrow().len() as u32 / 2) }
fn remove_pass(_: &Directory, _: &str) -> io::Result<()> { answer(effect(1,attempts())) }
// Keep the exact sleep call and observe its duration without wall-clock timing.
mod std {
    pub use ::std::{cell,io,time};
    pub mod thread {
        pub fn sleep(duration: super::time::Duration) {
            assert_eq!(crate::effect(duration.as_millis() as u32,crate::attempts()),0);
        }
    }
}
// ORIGINAL 71-90
struct Target;
impl Target {
    fn open(&self) -> io::Result<Self> { Ok(Target) }
    fn as_raw_handle(&self) {}
}
enum FsResult { Text(String) }
fn error(_: impl ::std::fmt::Display) -> io::Error { io::Error::other("host failure") }
#[allow(non_snake_case)]
unsafe fn GetFinalPathNameByHandleW(_: (), _: *mut u16, count: u32, _: u32) -> u32 {
    effect(2,count)
}
fn realpath(path: &Target) -> io::Result<FsResult> {
// ORIGINAL 208-229
}
fn main() {
    let mut id=0;
    for retry in [32,145] {
        for n in 0..=5 {
            for last in [0,2,5,32,145] {
                let mut events=vec![retry,0].repeat(n);
                events.push(last);
                script(&events);
                let result=remove(&Directory,"leaf").err().map_or(0,|e| e.raw_os_error().unwrap() as u32);
                emit("win_retry",id,1,"",result);
                id+=1;
            }
        }
    }
    for (id,answers) in [vec![0],vec![1],vec![511],vec![512,512],vec![513,0],
                         vec![512,513,514,513],vec![1024,1023]].iter().enumerate() {
        script(answers);
        let result=realpath(&Target);
        println!("pub fn test_efs_final_{id}() -> bool:");
        TRACE.with(|t| {
            let events=t.borrow();
            for (i,&(_,cap,len)) in events.iter().enumerate() {
                let expected=if let Some(next)=events.get(i+1) {
                    next.1
                } else if let Ok(FsResult::Text(ref text))=result {
                    assert_eq!(text.len(),len as usize);
                    1
                } else { 0 };
                println!("\tif efs_win_final(capacity: {cap}, length: {len})!={expected}: return false");
            }
        });
        println!("\treturn true\n");
    }
    // K-only extremes and stale sleep completions.
    println!("pub fn test_efs_dword() -> bool:\n\treturn efs_win_final(capacity: 512, length: 4294967295)==4294967296\n");
    for (req,idx) in [(0,0),(2,5),(2,6)] {
        println!("pub fn test_efs_stale_{idx}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: {idx})");
        println!("\tif efs_win_retry(edit s:, result: 32): return false");
        println!("\treturn s.request=={req} and s.index=={idx} and s.error==5\n");
    }
}
