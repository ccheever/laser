use crate::{Seed,index::Key,members::Members,query::View,shape::{grid,span,wide3,Wide}};
use game_k::shape as k;
pub(crate) const SLACK:f64=1.0/(1u64<<40) as f64;
type Bounds=(Key,Key);
pub(crate) type Held<'a>=(&'a Members,u32);
pub(crate) type Fallback=(u32,Option<Bounds>,Option<Bounds>);
#[derive(Clone,Default)]
pub(crate) struct Jobs{
    list:Vec<[u32;4]>,
    rows:Vec<(u32,Bounds,Option<Bounds>)>,
}
impl Jobs {pub fn clear(&mut self){self.list.clear();self.rows.clear();}}
fn region(b:Option<Bounds>)->k::SpaceCellSpan{
    b.map_or_else(Default::default,|(a,b)|k::SpaceCellSpan{lo:grid(a),hi:grid(b),ok:1})
}
fn optional(b:k::SpaceCellSpan)->Option<Bounds>{(b.ok!=0).then(||span(b))}
fn key(g:k::SpaceGridKey)->Key{[g.x,g.y,g.z]}
pub(crate) fn volume(b:Bounds)->u64{k::game_space_occupancy(&region(Some(b))).unwrap()}
pub(crate) fn within((lo,hi):Bounds,(a,b):Bounds)->Option<Bounds>{
    optional(k::game_space_within(grid(lo),grid(hi),grid(a),grid(b)).unwrap())
}
pub(crate) fn inside(q:&Key,(lo,hi):Bounds)->bool{k::game_space_inside(grid(*q),grid(lo),grid(hi)).unwrap()}
pub(crate) fn cube(c:Key,r:i64)->Bounds{span(k::game_space_cube(grid(c),r).unwrap())}
pub(crate) fn apart(c:Key,(a,b):Bounds)->i64{k::game_space_apart(grid(c),grid(a),grid(b)).unwrap()}
fn keys(mut cur:k::SpaceRangeCursor,mut each:impl FnMut(Key)){
    loop{
        cur=k::game_space_advance(&cur).unwrap();
        if !cur.ready{return;}
        each(key(cur.key));
    }
}
fn accepts(q:Key,range:Option<Bounds>,skip:Option<Bounds>)->bool{
    k::game_space_in_range(grid(q),&region(range),&region(skip)).unwrap()
}
impl<'a> View<'a>{
    pub(crate) fn occupied(&self)->u64{self.index.cells.len() as u64}
    pub(crate) fn held(&self,q:&Key)->Option<Held<'a>>{
        self.index.count(|c|c.cells+=1);
        let cells=&self.index.cells;
        let slot=cells.slot(q);
        match k::game_space_read_source(false,false,slot.is_some(),slot.map_or(u32::MAX,|s|s.place)).unwrap(){
            1=>Some((cells.kept(slot?)?,slot?.layers)),
            2=>{self.index.count(|c|c.probes+=1);cells.get(q).map(|c|(c,u32::MAX))},
            _=>None,
        }
    }
    pub(crate) fn keys(&self,r:u32,range:Bounds,skip:Option<Bounds>,budget:&mut u64,jobs:&mut Jobs)->bool{
        let p=k::game_space_ranges(&region(self.occupied),&region(Some(range)),*budget,self.index.seeded(Seed::Unbudgeted),self.dense).unwrap();
        *budget=p.remaining;
        self.index.count(|c|c.keys+=p.charge);
        match p.action{
            1=>keys(k::game_space_range_cursor(&p.range,&region(skip)).unwrap(),|[x,y,z]|jobs.list.push([x as u32,y as u32,z as u32,r])),
            2=>jobs.rows.push((r,span(p.range),skip)),
            3=>return false,
            _=>{}
        }
        true
    }
    pub(crate) fn fallback(&self,requests:&[Fallback],each:&mut dyn FnMut(&Key,u32,Held<'a>)){
        let n=k::game_space_group_size(requests.len().try_into().unwrap(),self.index.seeded(Seed::FallbackPerRequest),self.index.seeded(Seed::RepeatQueryWork)).unwrap();
        for group in requests.chunks(n as usize){
            for (q,c) in self.index.cells.iter(){
                self.index.count(|w|{w.cells+=1;w.fallback_cells+=1;});
                for &(r,b,skip) in group {
                    if accepts(*q,b,skip){each(q,r,(c,u32::MAX));}
                }
            }
        }
    }
    pub(crate) fn range(&self,r:u32,b:Bounds,jobs:&mut Jobs,fallback:&mut Vec<Fallback>){
        let count=k::game_space_fallback_count(self.index.seeded(Seed::RepeatQueryWork),self.index.seeded(Seed::QueryScansAll)).unwrap();
        match count {
            0=>if !self.keys(r,b,None,&mut self.occupied(),jobs){fallback.push((r,Some(b),None));},
            1=>fallback.push((r,None,None)),
            _=>fallback.extend((0..count).map(|_|(r,Some(b),None))),
        }
    }
    pub(crate) fn coarse(&self)->Option<&'a Members>{
        (k::game_space_read_source(true,self.index.seeded(Seed::NoCoarse),false,0).unwrap()==3).then_some(&self.index.coarse)
    }
    pub(crate) fn round(&self,jobs:&mut Jobs,each:&mut dyn FnMut(&Key,u32,Held<'a>)){
        for (r,b,skip) in jobs.rows.drain(..){
            let cells=&self.index.cells;
            let read=cells.rows(b,|q,s|{
                if accepts(q,None,skip){each(&q,r,(cells.kept(s).unwrap(),s.layers));}
            });
            self.index.count(|w|w.cells+=read);
        }
        assert!(k::game_space_job_order(jobs.list.as_flattened_mut()).unwrap());
        let apart=self.index.seeded(Seed::BatchPerRequest);
        let first=self.index.seeded(Seed::BatchFirstOwner);
        let mut last=None;
        let mut held=None;
        let (mut owner,mut prior,mut count)=(0,0,0);
        for [x,y,z,r] in jobs.list.drain(..){
            let q=[x as i32,y as i32,z as i32];
            let fresh=last.is_none_or(|p|!k::game_space_same_key(grid(p),grid(q)).unwrap());
            let op=k::game_space_dispatch(fresh,apart,first,r,prior,owner).unwrap();
            if op.fresh{count+=1;owner=r;}
            if op.read{held=self.held(&q);}
            if op.visit{if let Some(h)=held{each(&q,op.owner,h);}}
            prior=r;last=Some(q);
        }
        self.index.count(|w|w.queued_keys=w.queued_keys.max(count));
    }
    pub(crate) fn ring(&self,c:Key,r:i64,each:impl FnMut(Key)){
        keys(k::game_space_ring(&region(self.occupied),grid(c),r).unwrap(),each)
    }
    pub(crate) fn ring_size(&self,c:Key,r:i64)->u64{
        let cursor=k::game_space_ring(&region(self.occupied),grid(c),r).unwrap();
        k::game_space_ring_size(&cursor).unwrap()
    }
}
#[derive(Clone)]
pub(crate) struct Walk(k::SpaceStretch);
impl Walk {
    pub fn new(v:&View,o:Wide,d:Wide,max:f64)->Option<Self>{
        let w=k::game_space_walk_start(&region(v.occupied),v.index.size,&wide3(o),&wide3(d),max).unwrap();
        (w.count!=0).then_some(Self(w))
    }
    pub fn start(&self)->f64{k::game_space_walk_at(&self.0).unwrap()}
    pub fn step(&mut self,v:&View,r:u32,budget:&mut u64,jobs:&mut Jobs,fallback:&mut Vec<Fallback>)->bool{
        let p=k::game_space_walk_step(&self.0,v.index.size,v.occupied(),v.index.seeded(Seed::CellRangeShort),v.index.seeded(Seed::Unbudgeted)).unwrap();
        let old=optional(self.0.previous);
        self.0=p.state;
        if p.action==0{return false;}
        if p.action==2 || !v.keys(r,span(p.span),old,budget,jobs){
            self.0.next=self.0.count;
            fallback.push((r,None,None));
        }
        true
    }
}
