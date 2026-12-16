impl Doc {
    #[track_caller]
    fn run(&mut self, op:u32, x:u64, y:u64, z:u64) -> u64 {
        if op==17 && std::env::var_os("CS_INLINE_BYPASS_OUTLET").is_some(){return 0;}
        if op==25 && std::env::var_os("CS_INLINE_SKIP_OWNED").is_some(){return z;}
        if op==57 && std::env::var_os("CS_INLINE_SKIP_BODY").is_some(){return 0;}
        if op==87 && std::env::var_os("CS_INLINE_SKIP_FILL").is_some(){return 0;}
        let mut size=self.0.len().saturating_mul(2).saturating_add(256).min(WORD_LIMIT);
        loop {
            let mut words=self.0.clone();
            words.resize(size,0);
            let answer=inline_ffi::cs_in_apply(op,x.try_into().unwrap(),y.try_into().unwrap(),z.try_into().unwrap(),&mut words).unwrap();
            if answer==u32::MAX {
                assert_eq!(words[0],0,"unexpected refusal for operation {op}");
                size=grow_loan(size);
                continue;
            }
            assert!((2..=checked_count(size)).contains(&words[0]));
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

pub(crate) fn trace(op:u32){
        if let Some(path)=std::env::var_os("CS_INLINE_CALLS"){
            use std::io::Write;
            thread_local! {static SEEN:std::cell::RefCell<std::collections::BTreeSet<u32>>=Default::default();}
            if SEEN.with(|set|set.borrow_mut().insert(op)){
                let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
                let line=format!("{} {}\n",std::thread::current().name().unwrap_or("?"),op);
                file.write_all(line.as_bytes()).unwrap();
            }
        }
}
impl Doc {
    fn record<X:Wire,Y:Wire,Z:Wire>(&mut self,stage:u64,tag:u64,x:&X,y:&Y,z:&Z) {
        let fields=[self.put(x),self.put(y),self.put(z)];
        let event=self.row(0,tag,&fields);
        self.run(83,stage,event,0);
    }
    fn size(&self,stage:u64)->u64{checked_count(self.fields(self.at(self.at(stage,1),1)).len())}
    fn prior<T:Wire>(&self,stage:u64,i:usize)->Vec<T>{self.get(self.at(self.at(stage,0),i))}
}
