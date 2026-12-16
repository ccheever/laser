struct BatchPin(alloc::rc::Rc<Batch>);
impl Drop for BatchPin{
    fn drop(&mut self){
        assert!(self.0.store.borrow_mut().release(0,self.0.generation).unwrap());
    }
}

impl Batch{
    fn pin(self:&alloc::rc::Rc<Self>)->BatchPin{
        assert!(self.store.borrow_mut().pin(0,self.generation).unwrap());
        BatchPin(self.clone())
    }
    fn enclose(&mut self,frames:Vec<Enclosing>)->u32{
        let mut head=0;
        for f in frames{
            if let Some(value)=f.value{self.push(value);}
            self.contexts.push(f.context);
            let lazy=f.lazy.map_or(0,|call|{
                self.calls.push(call);
                self.calls.len().try_into().unwrap()
            });
            head=self.store.get_mut().enclose(0,self.generation,head,f.region,
                self.contexts.len().try_into().unwrap(),lazy,f.index.is_some(),f.index.unwrap_or(0) as u64).unwrap();
            assert_ne!(head,0);
        }
        head
    }
}
impl BatchPin{
    // Only the renderer invocation borrows a Rust slice. An absent value
    // and a present Unit have distinct value ids, as do None and index 0.
    fn frames(&self,head:u32)->Vec<Enclosing>{
        let b=&self.0;
        let mut path=vec![0;b.contexts.len()];
        let depth=b.store.borrow_mut().lineage(0,b.generation,head,&mut path).unwrap().checked_sub(1).unwrap();
        path[..depth as usize].iter().map(|&id|{
            let mut f=[0;7];
            assert!(b.store.borrow_mut().frame(0,b.generation,id,&mut f).unwrap());
            Enclosing{
                region:u32::try_from(f[1]).unwrap(),
                value:(f[2]!=0).then(||b.value(f[2])),
                index:(f[3]!=0).then_some(f[4] as usize),
                context:b.contexts[f[5] as usize-1].clone(),
                lazy:f[6].checked_sub(1).map(|i|b.calls[i as usize].clone()),
            }
        }).collect()
    }
}
