// Epoch tokens are scoped to the enclosing PublicationState. The scene
// encoder decides acceptance. A later platform receipt never undoes it.
pub(super) struct Epoch(core::cell::RefCell<ce_bindings::ledger::host::Session>);
impl Default for Epoch {
    fn default() -> Self {
        let mut s=ce_bindings::ledger::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        Self(core::cell::RefCell::new(s))
    }
}
impl Epoch {
    pub(super) fn offer(&self,generation:u32,p:&Projection)->Result<u32,String>{
        let flags=p.stacking_inputs.is_some() as u32;
        #[cfg(exact_native)]
        let flags=flags|4|((p.nav.is_some() as u32)<<1);
        let sizes=p.tables.items.iter().map(|item|u32::try_from(item.children.len()))
            .collect::<Result<Vec<_>,_>>().map_err(|_|"projection child count")?;
        let id=self.0.borrow_mut().offer(0,generation,flags,&sizes).unwrap();
        if id==0 {return Err("projection offer failed".into());}
        Ok(id)
    }
    pub(super) fn finish(&self,id:u32,generation:u32,accepted:bool)->Result<(),String>{
        let code=self.0.borrow_mut().finish(0,id,generation,accepted).unwrap();
        match (accepted,code) {
            (true,2)|(false,1)=>Ok(()),
            _=>Err("invalid projection transfer".into())
        }
    }
    pub(super) fn active(&self,generation:u32)->u32{
        self.0.borrow_mut().active(0,generation).unwrap()
    }
    pub(super) fn span(&self,token:u32,index:u32)->u64{
        self.0.borrow_mut().span(0,token,index).unwrap()
    }
}
