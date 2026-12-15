use crate::history_ffi::ffi::LaserError;
type Writer=fn(&[u32],&[u8],&mut [u8])->Result<i64,LaserError>;
impl Input {
    pub fn bytes(&self,write:Writer,name:&str)->Vec<u8> {
        let mut buf=vec![0u8;self.data.len().max(self.m.len()).max(64)];
        loop {
            let n=write(&self.m,&self.data,&mut buf).unwrap();
            if n == -1 {
                buf.resize(buf.len().checked_mul(2).unwrap(),0);
                continue
            }
            assert!(n>=0 && n as usize<=buf.len(),"{name}: {n}");
            buf.truncate(n as usize);
            HISTORY_CALLS.with(|trace|{
                if let Some(counts)=trace {
                    let mut map=counts.entries.borrow_mut();
                    if let Some(n)=map.get_mut(name){*n+=1;}else{map.insert(name.to_owned(),1);}
                }
            });
            return buf;
        }
    }
    pub fn string(&self,write:Writer,name:&str)->String {
        String::from_utf8(self.bytes(write,name)).unwrap()
    }
}

// Each libtest thread records only successful, completed writer calls.
// A single append on thread exit keeps tracing off the hot I/O path.
struct HistoryTrace {
    path: std::ffi::OsString,
    thread: String,
    entries: std::cell::RefCell<std::collections::BTreeMap<String,u64>>,
}
thread_local! {
    static HISTORY_CALLS: Option<HistoryTrace> =
        std::env::var_os("HISTORY_CALLS").map(|path|HistoryTrace{
            path,thread:std::thread::current().name().unwrap_or("-").to_owned(),
            entries:Default::default(),
        });
}
impl Drop for HistoryTrace {
    fn drop(&mut self) {
        use std::io::Write;
        let mut batch=Vec::new();
        for (entry,count) in self.entries.get_mut() {
            writeln!(&mut batch,"{}\t{}\t{}",self.thread,entry,count).unwrap();
        }
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(&self.path).unwrap();
        file.write_all(&batch).unwrap();
    }
}
