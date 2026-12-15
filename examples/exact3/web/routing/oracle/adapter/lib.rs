include!(env!("BINDINGS"));
pub use ffi::*;

pub fn write(name: &str, len: usize, mut f: impl FnMut(&mut [u8])->Result<i64,LaserError>) -> Result<String,i64> {
    let mut v=vec![0;len];
    loop {
        let n=f(&mut v).expect("Laser K routing trap");
        if n == -1 {
            v.resize(v.len().max(1).checked_mul(2).unwrap(),0);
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
