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
            if let Some(path)=std::env::var_os("HISTORY_CALLS") {
                use std::io::Write;
                let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                let line=format!("{}\t{}\n",std::thread::current().name().unwrap_or("-"),name);
                f.write_all(line.as_bytes()).unwrap();
            }
            return buf;
        }
    }
    pub fn string(&self,write:Writer,name:&str)->String {
        String::from_utf8(self.bytes(write,name)).unwrap()
    }
}
