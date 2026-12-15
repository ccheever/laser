fn bytes(row:&[u32])->Vec<u8>{row.iter().flat_map(|v|v.to_le_bytes()).collect()}
pub(crate) fn mix_text_node(digest:u64,node:NodeKey,epoch:Epoch,version:Option<exact_layout::TextVersion>)->u64{
    lb_native::lb_cache_mix(&bytes(&mix_input(digest,node,epoch,version))).unwrap()
}
struct Index(Vec<u64>);
impl Index{fn len(&self)->usize{self.0[0] as usize}}
struct LruSlot{
    core:Rc<PreparedCore>,
    #[cfg(test)]key:PreparedCacheKey,
    #[cfg(test)]next:Option<usize>,
}
pub(crate) struct PreparedCoreCache{
    index:Index, slots:Vec<LruSlot>,
    #[cfg(test)]head:Option<usize>,
}
impl Default for PreparedCoreCache{fn default()->Self{Self::open(false,0)}}
impl PreparedCoreCache{
    pub(crate) fn with_max_bytes(max_bytes:usize)->Self{Self::open(true,max_bytes)}
    fn open(explicit:bool,limit:usize)->Self{
        let mut store=Vec::new();
        loop{
            let need=lb_native::lb_cache_open(&mut store,explicit,limit as u64).unwrap();
            if need==0{break}
            store.resize(need as usize,0);
        }
        Self{index:Index(store),slots:Vec::new(),#[cfg(test)]head:None}
    }
    fn apply(&mut self,input:[u32;17])->[u32;1027]{
        let row=bytes(&input);
        let mut ev=[0;1027];
        loop{
            let n=lb_native::lb_cache_apply(&row,&mut self.index.0,&mut ev).unwrap();
            if n==0{return ev}
            assert!(n>1);
            self.index.0.resize(n as usize,0);
        }
    }
    fn project(&mut self){
        debug_assert_eq!(self.slots.len(),self.index.len());
        // Only the private Rust test reads these link fields.
        #[cfg(test)] {
            self.head=(self.index.0[2] as usize).checked_sub(1);
            for (i,s) in self.slots.iter_mut().enumerate(){s.next=(self.index.0[1029+i*13+11] as usize).checked_sub(1);}
        }
    }
    pub(crate) fn get(&mut self,k:PreparedCacheKey)->Option<Rc<PreparedCore>>{
        let ev=self.apply(command(0,k,0));
        self.project();
        ev[0].checked_sub(1).map(|i|self.slots[i as usize].core.clone())
    }
    pub(crate) fn insert(&mut self,k:PreparedCacheKey,core:Rc<PreparedCore>)->Vec<Rc<PreparedCore>>{
        let ev=self.apply(command(1,k,core.estimated_bytes()));
        let entry=LruSlot{core,#[cfg(test)]key:k,#[cfg(test)]next:None};
        let mut retired=Vec::new();
        match ev[1]{
            0=>(),
            2=>retired.push(core::mem::replace(&mut self.slots[ev[0] as usize-1],entry).core),
            3=>self.slots.push(entry),
            _=>unreachable!()
        }
        for &id in &ev[3..3+ev[2] as usize]{retired.push(self.slots.swap_remove(id as usize-1).core);}
        self.project();
        retired
    }
}
impl InlineCacheTable for PreparedCoreCache{
    fn as_any_mut(&mut self)->&mut dyn core::any::Any{self}
    fn close(mut self:alloc::boxed::Box<Self>,arena:&exact_layout::FragmentArena){
        let n=lb_native::lb_cache_close(&mut self.index.0).unwrap();
        assert_eq!(n as usize,self.slots.len());
        arena.retire_values(self.index.0.into_iter().take(n as usize));
        arena.retire_values(self.slots);
    }
}
