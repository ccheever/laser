use crate::fv_bindings as k;
use serde_json::Value;
use exact_forma::{Axis, Diagnostic};

#[derive(Default)]
pub(crate) struct Loan {
    slots: Vec<(Option<u32>,u32)>,
    bytes: Vec<u8>,
}
impl Loan {
    pub fn text(&mut self, s: &str) {
        self.slots.push((Some(self.bytes.len().try_into().unwrap()),s.len().try_into().unwrap()));
        self.bytes.extend_from_slice(s.as_bytes());
    }
    pub fn opt(&mut self, s: Option<&str>) {
        if let Some(s)=s {self.text(s)} else {self.slots.push((None,0));}
    }
    pub fn num(&mut self,n:u32){self.slots.push((None,n));self.slots.last_mut().unwrap().0=Some(u32::MAX);}
    pub fn diag(&mut self,d:&Diagnostic){
        self.num(d.line);self.num(d.col);self.text(d.id);self.text(&d.message);
    }
    pub fn axes(&mut self,axes:&[Axis]){
        for a in axes{
            self.text(&a.name.value);
            self.num(a.values.len().try_into().unwrap());
            for v in &a.values {self.text(v)}
        }
    }
    pub fn packet(&self)->Vec<u8>{
        let n=u32::try_from(self.slots.len()).unwrap();
        let base=4+n.checked_mul(8).unwrap();
        let mut s=n.to_le_bytes().to_vec();
        for &(at,len) in &self.slots {
            let start=match at {None=>1,Some(u32::MAX)=>0,Some(v)=>base.checked_add(v).unwrap()};
            s.extend_from_slice(&start.to_le_bytes());
            s.extend_from_slice(&len.to_le_bytes());
        }
        s.extend_from_slice(&self.bytes);
        s
    }
    pub fn write(&self,op:u32,arg:u64)->Value {
        let s=self.packet();
        let mut dst=vec![0;256];
        loop{
            let n=k::cli_fv_write(op,arg,&s,&mut dst).unwrap();
            if n== -1 && dst.len()<u32::MAX as usize{
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
                continue
            }
            assert!(n>=0,"invalid view {op}: {n}");
            let value=serde_json::from_slice(&dst[..n as usize]).unwrap();
            observe(op);
            return value
        }
    }
}

pub(crate) fn observe(op:u32){
    if let Some(path)=std::env::var_os("FV_TRACE"){
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(format!("{op}\n").as_bytes()).unwrap();
    }
}
