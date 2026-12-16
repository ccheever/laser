pub(crate) struct ColliderKeys {
    words:std::rc::Rc<std::cell::RefCell<Vec<u64>>>,
    root:u64,
}
impl ColliderKeys {
    fn open(words:std::rc::Rc<std::cell::RefCell<Vec<u64>>>,prior:u64)->Self{
        let root=loop{
            let mut storage=words.borrow_mut();
            let reply=kp::p3_keys_begin(&mut storage,prior).unwrap();
            assert!(!reply.refused);
            if reply.words==0{break reply.root;}
            storage.resize(reply.words as usize,0);
        };
        Self{words,root}
    }
    fn change(&mut self,key:EntityKey,live:bool){
        let mut storage=self.words.borrow_mut();
        loop{
            let reply=kp::p3_keys_change(&mut storage,self.root,pack_key(key),live).unwrap();
            assert!(!reply.refused);
            if reply.words==0{break;}
            storage.resize(reply.words as usize,0);
        }
    }
    pub fn insert(&mut self,key:EntityKey,_:()){self.change(key,true)}
    pub fn remove(&mut self,key:&EntityKey){self.change(*key,false)}
    pub fn get(&self,key:&EntityKey)->Option<()>{
        kp::p3_keys_read(&self.words.borrow(),self.root,pack_key(*key),false).unwrap().found.then_some(())
    }
    pub fn lower_bound(&self,key:EntityKey)->Option<EntityKey>{
        let hit=kp::p3_keys_read(&self.words.borrow(),self.root,pack_key(key),true).unwrap();
        hit.found.then_some(EntityKey{index:hit.key as u32,generation:(hit.key>>32) as u32})
    }
}
impl Default for ColliderKeys{
    fn default()->Self{Self::open(Default::default(),0)}
}
impl Clone for ColliderKeys{
    fn clone(&self)->Self{Self::open(self.words.clone(),self.root)}
}
impl Drop for ColliderKeys{
    fn drop(&mut self){assert!(kp::p3_keys_drop(&mut self.words.borrow_mut(),self.root).unwrap());}
}
