    pub fn record(&mut self, serial:u64, mut change:PublicationChange) {
        let n=self.values.len();
        let name=change.name.as_bytes();
        let last=self.values.last().map_or(&[][..],|v| v.name.as_bytes());
        let stated=change.value.is_some();
        self.names.reserve(usize::from(stated));
        let words=self.names.0.get_mut();
        let text=self.names.1.get_mut();
        if stated {
            let need=packed_size(words[1],name.len());
            if need>text.len() { text.resize(need,0); }
        }
        if stated && self.births.len()<=n { self.births.resize(n+1,0); }
        let step=gc::gc_looks_projection_step(words,text,&mut self.births,true,name,last,
            n.try_into().unwrap(),serial,stated).unwrap();
        if step.status==4 { panic!("attempt to add with overflow"); }
        assert_eq!(step.status,0);
        let at=step.slot as usize;
        match step.action {
            0=>(),
            1|2=>{
                let value=change.value.as_mut().unwrap();
                value.born=step.born;
                if step.action==1 { self.values.push(value.clone()); }
                else { self.values[at]=value.clone(); }
            }
            3|4=>{ self.values.swap_remove(at); }
            _=>unreachable!(),
        }
        self.log.push((serial,change));
    }
