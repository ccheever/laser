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
            if n== -1 {draft.resize(Self::grow(draft.len()),0);continue;}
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
            if name=="instance_edit" {return self.apply_passes(3,PART)}
            if name=="keep_wire" {return self.apply_passes(4,PART)}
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
        self.answer(write,name).unwrap_or_else(|n|panic!("{name}: {n}"))
    }
    // K's answer, or its refusal below -1 for the caller to act on.
    pub fn answer(&self,write:Writer,name:&str)->Result<Vec<u8>,i64> {
        let mut buf=vec![0u8;self.data.len().max(self.m.len()).max(64)];
        loop {
            let n=write(&self.m,&self.data,&mut buf).unwrap();
            if n == -1 {
                buf.resize(Self::grow(buf.len()),0);
                continue
            }
            Self::count(name);
            if n < -1 {return Err(n)}
            assert!(n as usize<=buf.len(),"{name}: {n}");
            buf.truncate(n as usize);
            return Ok(buf);
        }
    }
    // A K slice length is a u32: grow a short buffer up to u32::MAX bytes,
    // never to 2^32.
    fn grow(len:usize)->usize{
        let next=len.saturating_mul(2).min(u32::MAX as usize);
        assert!(next>len,"output needs more than u32::MAX bytes");
        next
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

impl Input {
    fn edge(s:&str,start:usize,n:usize)->usize{
        let mut end=(start+n).min(s.len());
        while !s.is_char_boundary(end){end-=1}
        end
    }
    // Each comparison and cursor advance comes from K. The caller holds
    // the borrowed strings and copies only the ranges K selected.
    fn ranges(s:&str,key:&str,code:bool,part:usize,mut hit:impl FnMut(usize)->bool){
        let mut at=0;
        let mut state=0;
        let mut skip=0;
        let mut response=[0;8];
        let mut pair=Vec::new();
        while at<s.len(){
            let end=Self::edge(s,at,part);
            // 256 asks K for any unquoted byte when the key is empty.
            let first=key.as_bytes().first().map_or(256,|&b|b as u32);
            let args=[0,code as u32,state,skip,first];
            assert_eq!(crate::history_ffi::ffi::web_script_part(&args,&s.as_bytes()[at..end],&mut response),Ok(8));
            at+=u32::from_le_bytes(response[..4].try_into().unwrap()) as usize;
            state=u32::from_le_bytes(response[4..].try_into().unwrap());
            skip=0;
            if state!=1024 {continue}
            // Rust never returns from an empty key at an unquoted byte. The
            // whole-buffer writer refuses with -3 there, and so does this.
            assert!(!key.is_empty(),"code_replace: -3");
            let mut pos=0;
            loop {
                let stop=Self::edge(key,pos,part);
                pair.clear();
                pair.extend_from_slice(&key.as_bytes()[pos..stop]);
                pair.extend_from_slice(&s.as_bytes()[at+pos..(at+stop+4).min(s.len())]);
                let args=[1,code as u32,(stop==key.len()) as u32,(stop-pos) as u32];
                assert_eq!(crate::history_ffi::ffi::web_script_part(&args,&pair,&mut response),Ok(8));
                let result=u32::from_le_bytes(response[4..].try_into().unwrap());
                if result==1 {pos=stop;continue}
                if result==0 {skip=1;state=0;}
                else {
                    state=result-2;
                    if !hit(at){return}
                    at+=key.len();
                }
                break
            }
        }
    }
    pub fn replace_parts(s:&str,key:&str,to:&str,code:bool,part:usize)->String{
        let mut result=String::with_capacity(s.len());
        let mut start=0;
        Self::ranges(s,key,code,part,|at|{
            result.push_str(&s[start..at]);result.push_str(to);
            start=at+key.len();
            true
        });
        result.push_str(&s[start..]);
        Self::count("script_part");
        result
    }
    pub fn hook_parts(mut s:String,key:&str,own:bool,part:usize)->Result<String,String>{
        let mut count=0;
        let mut point=0;
        if key.is_empty(){count=if s.is_empty(){1}else{2};}
        else{
            Self::ranges(&s,key,false,part,|at|{
                point=at+key.len();
                count+=1;
                count<2
            });
        }
        let mut pos=0;
        let mut error=String::new();
        loop {
            let end=Self::edge(key,pos,part);
            let m=vec![2,(pos==0) as u32,(end==key.len()) as u32,own as u32,count];
            let input=Input{m,data:key.as_bytes()[pos..end].to_vec()};
            let answer=input.bytes(crate::history_ffi::ffi::web_script_part,"script_part");
            let text=std::str::from_utf8(&answer[1..]).unwrap();
            if answer[0]==0 {s.insert_str(point,text);return Ok(s)}
            error.push_str(text);
            if end==key.len(){return Err(error)}
            pos=end;
        }
    }
}

impl Input {
    pub fn apply_passes(&self,op:u32,part:usize)->Vec<u8>{
        let mut args=vec![op];
        args.extend_from_slice(&self.m);
        let (prefix,text)=self.data.split_at(if op==4{12}else{0});
        let request=Input{m:args,data:prefix.to_vec()};
        let plan=request.bytes(crate::history_ffi::ffi::web_script_part,"script_part");
        let mut fields=std::str::from_utf8(&plan).unwrap().split('\0');
        let (start,end)=(fields.next().unwrap(),fields.next().unwrap());
        let mut state=std::borrow::Cow::Borrowed(std::str::from_utf8(text).unwrap());
        while let Some(old)=fields.next(){
            let new=fields.next().unwrap();
            state=std::borrow::Cow::Owned(Self::replace_parts(&state,old,new,false,part));
        }
        let mut result=Vec::with_capacity(start.len()+state.len()+end.len());
        result.extend_from_slice(start.as_bytes());
        result.extend_from_slice(state.as_bytes());
        result.extend_from_slice(end.as_bytes());
        result
    }
}
