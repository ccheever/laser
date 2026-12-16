def install(s,splice,snippet):
    s=splice(s,'        let stale: Vec<&String> = snap','        if !stale.is_empty()',snippet('stale'))
    s=splice(s,'        let stale: Vec<&String> = issued','        if !stale.is_empty()',snippet('undo'))
    s=splice(s,'        if !self.known(&key)', '        let built = contract::retention_build',snippet('retain'))
    s=splice(s,'        match now {\n            Ok(now) if now == key', '\n    }','''        let tag=crate::fs_ffi::cli_forma_known_under(now.is_ok(),now.as_deref()==Ok(key),false).unwrap();
        if tag==2 { self.known(key) } else {
            crate::fs_ffi::cli_forma_known_under(false,false,self.checker.failed(key)).unwrap()==1
        }''')
    s=s.replace('use std::collections::{HashMap, VecDeque};','use std::collections::HashMap;')
    s=s.replace('order: VecDeque<String>,','order: [u64;256],').replace('order: VecDeque::new(),','order: [0;256],')
    s=splice(s,'            self.issued.remove(&id);','        }\n        result','''            let serial=id.rsplit('-').next().unwrap().parse::<u64>().unwrap();
            let slot=crate::fs_ffi::cli_fs_issued(&mut self.order,self.issued.len() as u32,serial,true).unwrap();
            if slot>=0 {self.issued.remove(&id);}''')
    s=splice(s,'        self.order.push_back(', '        out["files"]','')
    s=s.replace('        self.issued.insert(','''        let oldest=self.order[0];
        let pos=crate::fs_ffi::cli_fs_issued(&mut self.order,self.issued.len() as u32,self.next,false).unwrap();
        assert!(pos>=0);
        if pos==0 && oldest!=0 { self.issued.remove(&format!("inv-{}-{}",self.session,oldest)); }
        self.issued.insert(''')
    return s
