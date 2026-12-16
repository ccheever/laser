pub(crate) struct Storage(pub core::cell::RefCell<input_k::storage::host::Session>);
impl Default for Storage {
    fn default()->Self {
        let mut k=input_k::storage::host::Session::new(1).unwrap();
        k.create(0).unwrap();
        Self(core::cell::RefCell::new(k))
    }
}
pub(crate) struct TurnPool{
    payloads:Vec<Turn>,
    k:Storage,
}
impl Default for TurnPool {
    fn default()->Self{
        let k=Storage::default();
        assert!(k.0.borrow_mut().journal(0).unwrap());
        Self{payloads:Vec::new(),k}
    }
}
impl core::ops::Deref for TurnPool{
    type Target=[Turn];
    fn deref(&self)->&[Turn]{&self.payloads}
}
impl core::ops::DerefMut for TurnPool{
    fn deref_mut(&mut self)->&mut [Turn]{&mut self.payloads}
}
impl TurnPool {
    pub(crate) fn push(&mut self,turn:Turn){
        assert_eq!(self.k.0.get_mut().record(0).unwrap() as usize,self.payloads.len()+1);
        self.payloads.push(turn);
    }
}
impl<const SELECT:u32> PublicationState<SELECT> {
    pub(crate) fn promote_input<const DATA:bool>(&mut self){
        let mut k=self.input_view.0.borrow_mut();
        if self.input_generation!=self.generation{
            drop(k);
            self.input_view=Storage::default();
            self.input_generation=self.generation;
            k=self.input_view.0.borrow_mut();
            assert!(k.publication(0,self.generation,DATA as u32,SELECT).unwrap());
        }
        let next=if self.input_handle==1{2}else{1};
        assert_eq!(k.promote(0,self.generation,next,true).unwrap(),2);
        self.input_handle=next;
    }
    pub(crate) fn valid_input(&self)->bool {
        self.last.is_none() || (self.input_handle!=0 &&
            self.input_view.0.borrow_mut().active(0,self.generation,self.input_handle).unwrap())
    }
}
