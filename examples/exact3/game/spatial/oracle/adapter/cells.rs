use crate::{index::Key,members::Members,shape::grid,Seed};
use game_k::shape as k;
const EMPTY:u32=u32::MAX;
#[derive(Clone,Debug,Default)]
pub(crate) struct Cells {
    slots: Vec<u64>,
    held: Vec<(Key,Members)>,
    free: Vec<u32>,
    dense: Vec<u64>,
    spare: Vec<u64>,
    window: Option<(Key,Key)>,
    stale: bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct Slot {pub place:u32,pub layers:u32}
fn slot(word:u64)->Slot{Slot{place:word as u32,layers:(word>>32) as u32}}
fn key(k:k::SpaceGridKey)->Key{[k.x,k.y,k.z]}
fn span(b:Option<(Key,Key)>)->k::SpaceCellSpan {
    b.map_or_else(Default::default,|(l,h)|k::SpaceCellSpan{lo:grid(l),hi:grid(h),ok:1})
}
fn size(n:usize)->u32{n.try_into().unwrap()}
pub(crate) fn dense(cells:u64,held:u64)->bool{k::game_space_dense_limit(cells,held).unwrap()}

impl Cells {
    pub fn len(&self)->usize { self.held.len()-self.free.len() }
    fn live(&self)->impl Iterator<Item=(usize,&(Key,Members))>{
        self.held.iter().enumerate().filter(|(_,r)|r.1.len()!=0)
    }
    pub fn iter(&self)->impl Iterator<Item=&(Key,Members)>{self.live().map(|(_,v)|v)}
    fn place(&self,k:&Key)->u32{k::game_space_table_get(&self.slots,grid(*k)).unwrap()}
    pub fn get(&self,k:&Key)->Option<&Members>{self.held.get(self.place(k) as usize).map(|r|&r.1)}
    pub fn get_mut(&mut self,k:Key,make:impl FnOnce()->Members)->(&mut Members,bool) {
        let n=k::game_space_table_size(size(self.slots.len()),size(self.len())).unwrap();
        if n!=0 {
            let mut dst=vec![0;2*n as usize];
            assert!(k::game_space_rehash(&self.slots,&mut dst).unwrap());
            self.slots=dst;
        }
        let p=k::game_space_table_open(&mut self.slots,grid(k),size(self.held.len()),
            self.free.last().copied().unwrap_or(EMPTY),&span(self.window)).unwrap();
        assert_ne!(p.place,EMPTY);
        if p.made {
            if p.reuse {
                self.free.pop();
                self.held[p.place as usize].0=k;
            } else {self.held.push((k,make()));}
            if p.stale {self.stale=true;}
            else {self.dense[p.dense as usize]=u64::from(p.place);}
        }
        (&mut self.held[p.place as usize].1,p.made)
    }
    fn at(&self,k:&Key)->Option<usize>{
        let (lo,hi)=self.window?;
        let at=k::game_space_dense(grid(*k),grid(lo),grid(hi)).unwrap();
        (at!=u64::MAX).then_some(at as usize)
    }
    pub fn touch(&mut self,k:&Key){
        if let Some(i)=self.at(k){
            let place=self.dense[i] as u32;
            let mask=self.held[place as usize].1.layers();
            assert!(k::game_space_dense_set(&mut self.dense,size(i),place,mask,0).unwrap());
        }
    }
    fn word(&self,k:&Key)->Option<u64>{self.at(k).map(|i|self.dense[i])}
    pub fn slot(&self,k:&Key)->Option<Slot>{self.word(k).map(slot)}
    pub fn order(&self,k:&Key)->Option<usize>{
        self.window.map(|_|k::game_space_tile(&span(self.window),grid(*k)).unwrap() as usize)
    }
    pub fn rows(&self,b:(Key,Key),mut each:impl FnMut(Key,Slot))->u64{
        let mut start=0;
        loop {
            let r=k::game_space_rows(&self.dense,&span(self.window),&span(Some(b)),start).unwrap();
            if !r.found{return r.next.into();}
            each(key(r.key),slot(r.slot));
            start=r.next;
        }
    }
    pub fn kept(&self,s:Slot)->Option<&Members>{self.held.get(s.place as usize).map(|r|&r.1)}
    pub fn settle(&mut self,b:Option<(Key,Key)>,seeded:impl Fn(Seed)->bool)->u64 {
        let p=k::game_space_layout(&span(b),self.len() as u64,self.dense.len() as u64,self.stale,
            seeded(Seed::ProbeEveryCell),seeded(Seed::Remembers),seeded(Seed::Revived),seeded(Seed::Unmasked)).unwrap();
        if p.action==0{return 0;}
        if self.window.take().is_some(){self.spare=std::mem::take(&mut self.dense);}
        if p.action==1{return 0;}
        let mut dst=std::mem::take(&mut self.spare);
        if p.clear_slots{dst.clear();}
        dst.resize(p.count as usize,u64::from(EMPTY));
        for (i,(k,c)) in self.live(){
            let at=k::game_space_dense(grid(*k),p.window.lo,p.window.hi).unwrap();
            assert!(k::game_space_dense_set(&mut dst,at.try_into().unwrap(),size(i),c.layers(),p.omit).unwrap());
        }
        self.dense=dst;
        self.window=Some(crate::shape::span(p.window));
        self.stale=false;
        p.count
    }
    pub fn find_mut(&mut self,k:&Key)->Option<&mut Members>{
        let p=self.slot(k).map_or_else(||self.place(k),|s|s.place);
        self.held.get_mut(p as usize).map(|r|&mut r.1)
    }
    pub fn remove(&mut self,k:&Key){
        let p=k::game_space_table_remove(&mut self.slots,&mut self.dense,&span(self.window),grid(*k),false).unwrap();
        assert_ne!(p,EMPTY);
        self.free.push(p);
    }
    pub fn found(&self,rebuilt:&Cells)->bool {
        if !k::game_space_tables_match(&self.slots,&self.dense,size(self.len()),rebuilt.window.is_some(),self.stale).unwrap(){return false;}
        self.live().all(|(p,(k,c))|k::game_space_slot_matches(size(p),self.place(k),c.layers(),
            self.word(k).unwrap_or(u64::MAX),rebuilt.word(k).unwrap_or(u64::MAX),self.window.is_some()).unwrap())
    }
    pub fn forget(&mut self){
        k::game_space_table_remove(&mut self.slots,&mut self.dense,&span(self.window),grid(self.held[0].0),true).unwrap();
    }
    pub fn sorted(&self)->Vec<&(Key,Members)>{
        let cells:Vec<_>=self.iter().collect();
        let keys:Vec<_>=cells.iter().flat_map(|r|r.0.map(|x|x as u32)).collect();
        let mut order=vec![0;cells.len()];
        assert!(k::game_space_key_order(&keys,&mut order).unwrap());
        order.into_iter().map(|i|cells[i as usize]).collect()
    }
}
