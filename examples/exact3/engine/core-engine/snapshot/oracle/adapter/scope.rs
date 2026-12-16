    fn request(&self,query:u32,key:u32,root:bool)->Option<usize> {
        let Some((p,leaf))=self.frames else {
            return usize::try_from(snapshot_abi::snapshot::ce_snapshot_scope_read(
                &[],&[],&[],0,query,key,root).unwrap()).ok()
        };
        let mut k=p.k.borrow_mut();
        let n=k.frame_count(0).unwrap() as usize;
        let b=k.binding_count(0).unwrap() as usize;
        let result=k.read_scope(0,leaf,query,key,root,&mut vec![0;n*7],&mut vec![0;n],&mut vec![0;b*4]).unwrap();
        assert!(result>= -1);
        result.try_into().ok()
    }
    fn binding(&self,kind:u32,key:u32)->Option<usize> {
        let (p,leaf)=self.frames?;
        let h=p.k.borrow_mut().lookup(0,leaf,kind,key).unwrap();
        h.checked_sub(1).map(|i|i as usize)
    }
    fn component_arg(&self,id:u32)->Option<&Code> {
        Some(&self.frames?.0.codes[self.binding(5,id)?])
    }
    fn component_arg_val(&self,id:u32)->Option<&Value> {
        Some(&self.frames?.0.values[self.binding(6,id)?])
    }
    fn frame_slot_val(&self,id:u32)->Option<&Value> {
        Some(&self.frames?.0.values[self.binding(4,id)?])
    }
    fn local(&self,query:u32,depth:u16,pc:usize)->Result<Value,Trap> {
        let h=self.request(query,depth.into(),false).ok_or(Trap::BadScope{pc,depth})?;
        Ok(self.frames.unwrap().0.values[h-1].clone())
    }
}
