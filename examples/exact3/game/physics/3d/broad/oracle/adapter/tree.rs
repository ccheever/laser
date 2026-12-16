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
#[derive(Clone)]
pub(crate) struct Tree{
    state:kt::P3Tree,
    words:Vec<kt::P3TreeSlot>,
    pairs:Vec<u32>,
    moves:Vec<u32>,
    pub(crate) visits:std::cell::Cell<u64>,
    pub(crate) stale:bool,
    pub(crate) pair_bound:Option<usize>,
    pub(crate) partial_listings:u32,
    listed:bool,
}
impl Default for Tree{
    fn default()->Self{
        let state=kt::p3_tree_empty().unwrap();
        Self{state,words:vec![],pairs:vec![],moves:vec![],visits:Default::default(),stale:false,
            pair_bound:None,partial_listings:state.partial,listed:state.listed}
    }
}
fn lend(buf:&mut Vec<u32>,n:u32){
    assert_ne!(n,u32::MAX);
    if buf.len()<(n as usize){buf.resize(n as usize,0)}
}
impl Tree{
    fn loan(&self)->kt::P3Tree{
        kt::P3Tree{visits:self.visits.get(),listed:self.listed,..self.state}
    }
    fn accept(&mut self,r:kt::P3Tree){
        self.visits.set(r.visits);
        self.listed=r.listed;
        self.partial_listings=r.partial;
        self.state=r;
    }
    pub fn update(&mut self,id:u32,bound:Aabb){
        let t=self.loan();
        let size=usize::try_from(kt::p3_tree_slots(id).unwrap()).unwrap();
        if size>self.words.len(){self.words.resize(size,Default::default());}
        lend(&mut self.moves,kt::p3_tree_move_words(&t,id).unwrap());
        let r=kt::p3_tree_update(&t,id,&bounds_in(bound),self.stale,&mut self.words,&mut self.moves).unwrap();
        self.accept(r);
    }
    pub fn remove(&mut self,id:u32){
        let t=self.loan();
        lend(&mut self.moves,kt::p3_tree_move_words(&t,id).unwrap());
        let r=kt::p3_tree_remove(&t,id,self.stale,&mut self.words,&mut self.moves).unwrap();
        self.accept(r);
    }
    pub fn query(&self,bound:Aabb,mut hit:impl FnMut(u32)){
        let mut q=kt::p3_tree_begin(&self.loan()).unwrap();
        let mut ids=[0;64];
        while q.at!=u64::MAX{
            q=kt::p3_tree_node_batch(self.state.nodes,&q,&self.words,&bounds_in(bound),&mut ids).unwrap();
            assert_ne!(q.count,u32::MAX);
            ids[..q.count as usize].iter().copied().for_each(&mut hit);
        }
        self.visits.set(self.visits.get()+q.visits);
    }
    pub fn overlapping(&mut self,mut hit:impl FnMut(u32,u32)){
        let t=self.loan();
        let limit=self.pair_bound.map(|x|u32::try_from(x).unwrap_or(u32::MAX));
        let bound=kt::p3_tree_pair_limit(&t,limit.is_some(),limit.unwrap_or(0)).unwrap();
        lend(&mut self.pairs,kt::p3_tree_cache_words(&t,bound).unwrap());
        let mut stack=[0;512];
        let mut batch=[0;2048];
        let mut walk=kt::p3_tree_list(&t,bound,&self.words,&mut self.moves,&mut self.pairs,&mut stack).unwrap();
        assert_ne!(walk.mode,3);
        while walk.mode!=0{
            walk=kt::p3_tree_next(&walk,&self.words,&mut self.pairs,&mut stack,&mut batch).unwrap();
            assert_ne!(walk.mode,3);
            for pair in batch[..2*walk.count as usize].chunks_exact(2){hit(pair[0],pair[1])}
        }
        self.accept(walk.t);
        if !walk.t.listed{self.pairs=Vec::new();}
    }
    #[cfg(test)]
    pub(crate) fn held(&self)->(usize,usize,bool){
        (self.pairs.capacity()/2,self.moves.capacity(),self.listed)
    }
    #[cfg(test)]
    pub(crate) fn held_bytes(&self)->usize{
        use crate::work_laws::bytes;
        bytes(&self.words)+bytes(&self.pairs)+bytes(&self.moves)
    }
}
