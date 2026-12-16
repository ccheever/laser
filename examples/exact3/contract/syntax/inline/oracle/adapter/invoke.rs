impl Doc {
    fn run(&mut self, op:u32, x:u64, y:u64, z:u64) -> u64 {
        if op==17 && std::env::var_os("CS_INLINE_BYPASS_OUTLET").is_some(){return 0;}
        if let Some(path)=std::env::var_os("CS_INLINE_CALLS"){
            use std::io::Write;
            thread_local! {static SEEN:std::cell::RefCell<std::collections::BTreeSet<u32>>=Default::default();}
            if SEEN.with(|set|set.borrow_mut().insert(op)){
                let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
                let line=format!("{} {}\n",std::thread::current().name().unwrap_or("?"),op);
                file.write_all(line.as_bytes()).unwrap();
            }
        }
        let mut size=self.0.len().checked_mul(2).unwrap()+256;
        loop {
            let mut words=self.0.clone();
            words.resize(size,0);
            let answer=inline_ffi::cs_in_apply(op,x.try_into().unwrap(),y.try_into().unwrap(),z.try_into().unwrap(),&mut words).unwrap();
            if answer==u32::MAX {
                size=size.checked_mul(2).unwrap();
                continue;
            }
            assert_ne!(words[0],0);
            words.truncate(words[0] as usize);
            self.0=words;
            return answer.into();
        }
    }
}
impl Doc {
    fn reply(&mut self, row:u64, field:usize, v:u64) {
        let header=&self.0[row as usize..];
        assert!(field<header[2] as usize);
        let p=header[4] as usize+field;
        self.0[p]=v;
    }
}
