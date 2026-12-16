use publish_k as k;
type Words = [u64;6];
pub(super) struct Publisher {
    state: core::cell::Cell<Words>,
    shown: RefCell<(Snapshot,Behind)>,
    fold: bool,
    #[cfg(test)]
    revision:u64,
    #[cfg(test)]
    pub refuse:bool,
}

impl Publisher {
    pub fn new(session:u64,generation:u32)->Result<Self,String>{
        let mut words=[0;6];
        if !k::ce_publish_new(&mut words,session,generation).unwrap(){
            return Err("session or generation is zero; supply nonzero identities".into());
        }
        Ok(Self {state:core::cell::Cell::new(words),shown:Default::default(),fold:false,
            #[cfg(test)] revision:0, #[cfg(test)] refuse:false})
    }
    pub fn session(&self)->u64 {k::ce_publish_session(&self.state.get()).unwrap()}
    pub(super) fn set_generation(&mut self,generation:u32) {
        k::ce_publish_generation(self.state.get_mut(),generation).unwrap();
    }
    pub fn fold_behind(mut self)->Self {self.fold=true;self}
    pub fn based(&self)->bool {k::ce_publish_based(&self.state.get()).unwrap()}
    pub(super) fn mark_input_stamp(&self){
        let mut words=self.state.get();
        k::ce_publish_mark(&mut words).unwrap();
        self.state.set(words);
    }
    pub(super) fn forget_input_stamp(&mut self){
        k::ce_publish_forget(self.state.get_mut()).unwrap();
    }
    pub(super) fn canonical_stamp(&self)->(bool,bool,bool){
        let bits=k::ce_publish_stamp(&self.state.get()).unwrap();
        (bits&1!=0,bits&2!=0,bits&4!=0)
    }
    pub fn acknowledge(&mut self,ack:&exact_scene::Acknowledgement)->Result<(),String>{
        let n=ack.revision;
        match k::ce_publish_ack(self.state.get_mut(),ack.session,ack.generation,n).unwrap() {
            0=>Ok(()),
            1=>Err("an acknowledgement from another session; restart that consumer".into()),
            2=>Err(format!("revision {n} was not published since the acknowledged one; acknowledge the revision presented")),
            _=>unreachable!()
        }
    }
    pub fn refused(&mut self){k::ce_publish_reset(self.state.get_mut()).unwrap();}
    fn apply(&self,incoming:Option<Revision>)->Result<(),String>{
        let mut guard=self.shown.borrow_mut();
        let (snapshot,behind)=&mut *guard;
        let whole=incoming.as_ref().is_some_and(|r|r.header.whole!=0);
        match k::ce_publish_drain(behind.queue.pending(0).unwrap(),whole,incoming.is_none(),self.fold).unwrap(){
            0=>return behind.retain(incoming.as_ref().unwrap()),
            1=>{let result=behind.each(snapshot);behind.queue.discard(0).unwrap();result?},
            2=>{let result=behind.folded(snapshot);behind.queue.discard(0).unwrap();result?},
            3=>{},
            _=>unreachable!(),
        }
        if let Some(part)=incoming {snapshot.apply(&part)?;}
        Ok(())
    }
    pub fn snapshot(&self)->Ref<'_,Snapshot>{
        self.apply(None).expect("a published revision applies to the shown snapshot");
        Ref::map(self.shown.borrow(),|s|&s.0)
    }
    fn publish(&mut self,roots:&[u32],change:Change<'_>,whole:bool)->Result<Revision,String>{
        let mut h=[0;5];
        if !k::ce_publish_prepare(self.state.get_mut(),whole,&mut h).unwrap(){
            return Err("revision sequence exhausted; restart the session".into());
        }
        let header=Header{session:h[0],generation:h[1] as _,revision:h[2],base:h[3],
            whole:h[4] as _,schema:exact_scene::SCHEMA,..Default::default()};
        let revision=encode(header,roots,change)?;
        self.apply(Some(shown_part(&revision)))?;
        assert!(k::ce_publish_commit(self.state.get_mut(),&h).unwrap());
        #[cfg(test)] {self.revision=h[2];}
        Ok(revision)
    }
    pub fn make(&mut self,held:Option<&Tables>,tables:&Tables)->Result<Option<Revision>,String>{
        let same=held.is_some_and(|old|self.based() && same_tables(old,tables));
        let mode=k::ce_publish_make(&self.state.get(),held.is_some(),same).unwrap();
        let change=match mode{
            0=>return Ok(None),
            1=>Change {items:tables.items.iter().collect(),rows:tables.sides.clone(),removals:vec![],replaces:vec![]},
            2=>compare(held.unwrap(),tables),
            _=>unreachable!()
        };
        self.publish(&tables.roots,change,mode==1).map(Some)
    }
    pub fn change(&mut self,roots:&[u32],change:Change<'_>)->Result<Option<Revision>,String>{
        let mut count=0;
        each_side(&mut Count(&change.rows,&mut count));
        #[cfg(test)] let refuse=self.refuse;
        #[cfg(not(test))] let refuse=false;
        match k::ce_publish_change(&self.state.get(),!change.items.is_empty(),count!=0,!change.removals.is_empty(),refuse).unwrap(){
            0=>Ok(None),
            2=>self.publish(roots,change,false).map(Some),
            3=>Err("a change needs an acknowledged base; publish whole".into()),
            #[cfg(test)] 4=>{self.refuse=false; Err("seeded: the change is refused".into())},
            _=>unreachable!()
        }
    }
    pub(crate) fn empty_delta(&mut self,roots:&[u32])->Result<Revision,String>{
        if !k::ce_publish_empty(&self.state.get()).unwrap(){
            return Err("a change needs an acknowledged base; publish whole".into())
        }
        self.publish(roots,Change{items:vec![],rows:Default::default(),removals:vec![],replaces:vec![]},false)
    }
