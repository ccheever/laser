use super::*;
use exact_game_spatial::Aabb;
use group_bridge as kt;

fn bounds_in(b:Aabb)->kt::P3Box{
    let v=|p:V|kt::GMV3{x:p.x,y:p.y,z:p.z};
    kt::P3Box{lo:v(b.min),hi:v(b.max)}
}
pub(crate) fn union(a:Aabb,b:Aabb)->Aabb{
    let v=|p:kt::GMV3|V::new(p.x,p.y,p.z);
    let g=kt::p3_tree_union(&bounds_in(a),&bounds_in(b)).unwrap();
    Aabb{min:v(g.lo),max:v(g.hi)}
}
use kt::resident::host::Session;
use std::cell::{Cell,RefCell};

// Public counters and seeds remain writable by the original tests.
// No Rust copy of a directory, pending movement or pair list is kept.
pub(crate) struct Tree{
    session:RefCell<Session>,
    pub(crate) visits:Cell<u64>,
    pub(crate) stale:bool,
    pub(crate) pair_bound:Option<usize>,
    pub(crate) partial_listings:u32,
    listed:bool,
}
impl Default for Tree{
    fn default()->Self{
        let mut session=Session::new(1).unwrap();
        session.create(0).unwrap();
        Self{session:RefCell::new(session),visits:Cell::new(0),stale:false,
            pair_bound:None,partial_listings:0,listed:false}
    }
}
impl Clone for Tree{
    fn clone(&self)->Self{
        let mut other=Self::default();
        let head=self.snapshot();
        let target=other.session.get_mut();
        for kind in 0..3{
            for i in 0..head[9+kind]{
                let row=self.read(kind as u32,i as u32);
                assert!(target.copy_row(0,kind as u32,&row).unwrap());
            }
        }
        assert!(target.finish_copy(0,&head).unwrap());
        other.visits.set(self.visits.get());
        other.listed=self.listed;
        other.partial_listings=self.partial_listings;
        other.stale=self.stale;
        other.pair_bound=self.pair_bound;
        other
    }
}
impl Tree{
    fn snapshot(&self)->[u64;12]{
        let mut words=[0;12];
        assert!(self.session.borrow_mut().snapshot(0,&mut words).unwrap());
        words
    }
    fn read(&self,kind:u32,index:u32)->[u64;25]{
        let mut row=[0;25];
        assert!(self.session.borrow_mut().read_row(0,kind,index,&mut row).unwrap());
        row
    }
    fn sync(&mut self){
        let words=self.snapshot();
        self.visits.set(words[8]);
        self.listed=words[6]!=0;
        self.partial_listings=words[7] as u32;
    }
    pub fn update(&mut self,id:u32,bound:Aabb){
        let (a,b)=(bound.min,bound.max);
        assert!(self.session.get_mut().change(0,id,true,self.stale,self.listed,self.visits.get(),
            a.x,a.y,a.z,b.x,b.y,b.z).unwrap());
        self.sync();
    }
    pub fn remove(&mut self,id:u32){
        assert!(self.session.get_mut().change(0,id,false,self.stale,self.listed,self.visits.get(),
            0.,0.,0.,0.,0.,0.).unwrap());
        self.sync();
    }
    pub fn query(&self,bound:Aabb,mut hit:impl FnMut(u32)){
        let (a,b)=(bound.min,bound.max);
        let mut ids=[0;64];
        let mut cursor=[0;3];
        let mut first=true;
        loop{
            let count=self.session.borrow_mut().query(0,first,a.x,a.y,a.z,b.x,b.y,b.z,&mut cursor,&mut ids).unwrap();
            assert_ne!(count,u32::MAX);
            ids[..count as usize].iter().copied().for_each(&mut hit);
            if cursor[0]==u64::MAX{break}
            first=false;
        }
        self.visits.set(self.visits.get()+cursor[2]);
    }
    pub fn overlapping(&mut self,mut hit:impl FnMut(u32,u32)){
        let limit=self.pair_bound;
        let session=self.session.get_mut();
        assert!(session.begin_list(0,limit.is_some(),limit.unwrap_or(0) as u64,self.listed,self.visits.get()).unwrap());
        let mut batch=[0;2048];
        loop{
            let count=session.batch(0,&mut batch).unwrap();
            if count==0{break}
            assert_ne!(count,u32::MAX);
            for pair in batch[..2*count as usize].chunks_exact(2){hit(pair[0],pair[1])}
        }
        self.sync();
    }
    #[cfg(test)]
    fn allocations(&self)->[u64;3]{
        let mut values=[0;3];
        assert!(self.session.borrow_mut().allocations(0,&mut values).unwrap());
        values
    }
    #[cfg(test)]
    pub(crate) fn held(&self)->(usize,usize,bool){
        let [pairs,moves,_]=self.allocations();
        (pairs as usize,moves as usize,self.listed)
    }
    #[cfg(test)]
    pub(crate) fn held_bytes(&self)->usize{
        self.allocations()[2] as usize
    }
}
