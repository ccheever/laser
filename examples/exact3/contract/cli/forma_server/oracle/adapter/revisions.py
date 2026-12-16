def install(s,splice,snippet):
    s=splice(s,'        let stale: Vec<&String> = snap','        if !stale.is_empty()',snippet('stale'))
    s=splice(s,'        let stale: Vec<&String> = issued','        if !stale.is_empty()',snippet('undo'))
    s=splice(s,'        if !self.known(&key)', '        let built = contract::retention_build',snippet('retain'))
    s=splice(s,'        match now {\n            Ok(now) if now == key', '\n    }','''        let tag=crate::fs_ffi::cli_forma_known_under(now.is_ok(),now.as_deref()==Ok(key),false).unwrap();
        if tag==2 { self.known(key) } else {
            crate::fs_ffi::cli_forma_known_under(false,false,self.checker.failed(key)).unwrap()==1
        }''')
    s=s.replace('use std::collections::{HashMap, VecDeque};','')
    s=splice(s,"    /// The inverses issued,", "    /// The app's synthetic tokens", "    history: Session,")
    s=splice(s,'            issued: HashMap::new(),','            synthetic: None,',
             '            history: history(format!("{}-{started:x}", std::process::id())),')
    s=s.replace('self.client = Some(c);','assert_eq!(self.history.writer(0,0,c.as_bytes(),&mut []).unwrap(),0);')
    s=splice(s,'    fn writer(&self,','    /// The file a read names', '''    fn writer(&mut self, request: &Value) -> Result<String,Value> {
        let input=optional(request,"client")?;
        let op=if input.is_some(){2}else{1};
        let value=input.as_deref().unwrap_or("").as_bytes();
        let mut dst=vec![0;value.len().max(64)];
        loop {
            let n=self.history.writer(0,op,value,&mut dst).unwrap();
            if n== -1 { return Err(json!({"message":"a write names its `client`, or its hello does"})); }
            let size=usize::try_from(n).unwrap();
            if size>dst.len() { dst.resize(size,0); continue; }
            dst.truncate(size);
            return Ok(String::from_utf8(dst).unwrap());
        }
    }
''')
    s=s.replace('self.issued.get(&id).cloned()', 'borrow_inverse(&mut self.history,&id)')
    s=splice(s,'            self.issued.remove(&id);','        }\n        result','            consume_inverse(&mut self.history,&id);')
    s=splice(s,'        self.next += 1;', '        out["files"]','        let id=hold(&mut self.history,&after,&planned.files);')
    s=splice(s,'                    self.next+=1;','                    let written=', '                    let tmp=name_of(&mut self.history,0);')
    assert not any(x in s for x in ['self.issued','self.order','self.next','self.session','self.client'])
    return s+'\n'+snippet('history')
