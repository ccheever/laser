include!(env!("BINDINGS"));
pub use ffi::*;

// Each loan has a u32 element count. A size hint, including the
// route owner's workspace multiplier, may exceed the needed length.
pub fn loan_size(count: usize, stride: usize) -> usize {
    count.saturating_mul(stride).min(u32::MAX as usize)
}

pub fn next_size(len: usize) -> Option<usize> {
    let next=loan_size(len,2).max(1);
    (next>len).then_some(next)
}

pub fn write(name: &str, len: usize, mut f: impl FnMut(&mut [u8])->Result<i64,LaserError>) -> Result<String,i64> {
    let mut v=vec![0;loan_size(len,1)];
    loop {
        let n=f(&mut v).expect("Laser K routing trap");
        if n == -1 {
            v.resize(next_size(v.len()).ok_or(-1_i64)?,0);
            continue;
        }
        if let Ok(trace)=std::env::var("WEB_ROUTING_TRACE") {
            use std::io::Write;
            let mut file=std::fs::OpenOptions::new().create(true).append(true).open(trace).unwrap();
            let line=format!("{}\t{}\t{n}\n",std::thread::current().name().unwrap_or("-"),name);
            file.write_all(line.as_bytes()).unwrap();
        }
        if n<0 { return Err(n) }
        assert!(n as usize<=v.len());
        v.truncate(n as usize);
        return Ok(String::from_utf8(v).unwrap());
    }
}

// Record the first actual K completion on each thread for each binding.
// Formatting and retry counts are kept separately in write().
fn completed(name:&'static str, _:usize) {
    use std::io::Write;
    thread_local! {
        static SEEN:std::cell::RefCell<std::collections::HashSet<&'static str>>=Default::default();
    }
    if !SEEN.with(|seen|seen.borrow_mut().insert(name)) {return}
    if let Ok(trace)=std::env::var("WEB_ROUTING_TRACE"){
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(trace).unwrap();
        let line=format!("{}\t{}\tffi\n",std::thread::current().name().unwrap_or("-"),name);
        file.write_all(line.as_bytes()).unwrap();
    }
}
