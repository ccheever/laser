use crate::history_ffi::ffi::LaserError;
type Writer=fn(&[u32],&[u8],&mut [u8])->Result<i64,LaserError>;
impl Input {
    // The host lends bytes, retries a short output and forwards the cursor
    // returned by K. A rejected fragment discards all earlier draft text.
    fn parts(&self,op:u32,part:usize)->Vec<u8>{
        let mut args=vec![op,1,0,0];
        args.extend_from_slice(&self.m);
        let mut out=Vec::with_capacity(self.data.len()+2048);
        if op==2 {out.push(0);}
        let mut at=0;
        let mut draft=vec![0;part.min(self.data.len())+2048];
        loop {
            let end=(at+part).min(self.data.len());
            args[2]=(end==self.data.len()) as u32;
            let n=crate::history_ffi::ffi::web_history_part(&args,&self.data[at..end],&mut draft).unwrap();
            if n== -1 {draft.resize(draft.len()*2,0);continue;}
            assert!(n>=8,"part {op} at {at}: {n}");
            let used=u32::from_le_bytes(draft[..4].try_into().unwrap()) as usize;
            args[3]=u32::from_le_bytes(draft[4..8].try_into().unwrap());
            assert!(used<=end-at && (used!=0 || at==end));
            let failed=op==2 && args[3]==2;
            if failed {out.truncate(1);out[0]=1;}
            out.extend_from_slice(&draft[8..n as usize]);
            at+=used;
            if failed || at==self.data.len(){return out;}
            args[1]=0;
        }
    }
    pub fn bytes(&self,write:Writer,name:&str)->Vec<u8> {
        const PART:usize=1<<23;
        if self.data.len()>PART {
            let op=match name {
                "persist_commit"=>Some(0),"persist_init"=>Some(1),
                "fragment_href"=>Some(2),"tab_emit"=>Some(3),_=>None
            };
            if let Some(op)=op{
                let output=self.parts(op,PART);
                Self::count("history_part");
                return output
            }
        }
        let mut buf=vec![0u8;self.data.len().max(self.m.len()).max(64)];
        loop {
            let n=write(&self.m,&self.data,&mut buf).unwrap();
            if n == -1 {
                buf.resize(buf.len().checked_mul(2).unwrap(),0);
                continue
            }
            assert!(n>=0 && n as usize<=buf.len(),"{name}: {n}");
            buf.truncate(n as usize);
            Self::count(name);
            return buf;
        }
    }
    fn count(name:&str){
            HISTORY_CALLS.with(|trace|{
                if let Some(counts)=trace {
                    let mut map=counts.entries.borrow_mut();
                    if let Some(n)=map.get_mut(name){*n+=1;}else{map.insert(name.to_owned(),1);}
                }
            });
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
