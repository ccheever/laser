use gd_native::holds::host::Session;

struct Holds(Session);
impl Holds {
    fn new(len:usize)->Self {
        let mut session=Session::new(1).unwrap();
        session.create(0).unwrap();
        let mut result=Self(session);
        assert_eq!(result.call(0,len,0),0);
        result
    }
    fn call(&mut self,op:u32,index:usize,id:u32)->u64 {
        let result=self.0.command(0,op,index.try_into().unwrap(),id).unwrap();
        assert_ne!(result,1<<33,"grid fragment loan refused");
        result
    }
    fn id(&mut self,op:u32,index:usize,id:u32)->Option<FragmentId> {
        self.call(op,index,id).checked_sub(1).map(|x|FragmentId(x as u32))
    }
}

pub(super) struct PrebuiltGuard<'a> {
    arena:&'a FragmentArena,
    holds:Holds,
}
impl<'a> PrebuiltGuard<'a> {
    pub(super) fn new(arena:&'a FragmentArena,len:usize)->Self {Self{arena,holds:Holds::new(len)}}
    pub(super) fn set(&mut self,i:usize,id:FragmentId) {
        if let Some(old)=self.holds.id(1,i,id.0) {self.arena.release(old);}
    }
    pub(super) fn has(&mut self,i:usize)->bool {self.holds.id(3,i,0).is_some()}
    pub(super) fn take(&mut self,i:usize)->Option<FragmentId> {self.holds.id(2,i,0)}
}
impl Drop for PrebuiltGuard<'_> {
    fn drop(&mut self) {
        while let Some(id)=self.holds.id(4,0,0) {self.arena.release(id);}
    }
}

#[derive(Default)]
pub(crate) struct ChildFragments {
    pub(crate) arena:Option<FragmentArena>,
    holds:Option<Holds>,
}
impl ChildFragments {
    pub(crate) fn put_root(&mut self,id:FragmentId) {
        assert_eq!(self.holds.get_or_insert_with(||Holds::new(0)).call(8,0,id.0),0);
    }
    pub(crate) fn take_root(&mut self)->Option<FragmentId> {self.holds.as_mut()?.id(9,0,0)}
    pub(crate) fn pop(&mut self)->Option<FragmentId> {self.holds.as_mut()?.id(7,0,0)}
    pub(crate) fn count(&mut self)->u32 {self.holds.as_mut().map_or(0,|h|h.call(10,0,0) as u32)}
    fn pending(&mut self)->u32 {self.holds.as_mut().map_or(0,|h|h.call(11,0,0) as u32)}
}
impl Drop for ChildFragments {
    fn drop(&mut self) {
        if let (Some(arena),Some(mut holds))=(&self.arena,self.holds.take()) {
            let len=holds.call(10,0,0) as usize;
            let root=holds.id(9,0,0);
            let held=arena.clone();
            arena.retire_values((0..len).map(move |_|held.release(holds.id(6,0,0).unwrap())));
            if let Some(id)=root {arena.release(id);}
        }
    }
}
