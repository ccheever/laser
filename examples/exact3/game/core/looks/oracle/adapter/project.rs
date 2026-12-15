    pub fn record(&mut self, serial:u64, mut change:PublicationChange) {
        let n=self.values.len();
        let stated=change.value.is_some();
        let req=gc::gc_looks_directory_project(stated,false,n as u64,0,serial,0).unwrap();
        let index=match req.action {
            5=>self.names.get(change.name),
            6=>self.names.remove(change.name),
            _=>unreachable!(),
        };
        let prior=index.map_or(0,|i|self.values[i].born);
        let step=gc::gc_looks_directory_project(stated,true,n as u64,index.unwrap_or(n) as u64,serial,prior).unwrap();
        let at=usize::try_from(step.slot).unwrap();
        match step.action {
            0=>(),
            1|2=>{
                let value=change.value.as_mut().unwrap();
                value.born=step.born;
                if step.action==1 {
                    self.names.insert(change.name,at);
                    self.values.push(value.clone());
                } else {self.values[at]=value.clone();}
            }
            3|4=>{
                self.values.swap_remove(at);
                if step.action==4 {self.names.insert(self.values[at].name,at);}
            }
            _=>unreachable!(),
        }
        self.log.push((serial,change));
    }
    fn diagnostic(name: &str, published: &data::Shape, detail: String, decode: bool) -> String {
        let ty = format!("{published:?}");
        let mut text = vec![0; name.len() + ty.len() + detail.len() + 128];
        let n = gc::gc_looks_diagnostic(&mut text, name.as_bytes(), ty.as_bytes(), detail.as_bytes(), decode).unwrap();
        text.truncate(n as usize);
        String::from_utf8(text).unwrap()
    }
