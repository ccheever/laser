// Compiled twice with the same test drivers. Only the linked crate changes.
use exact_game_core::{data, Data, Entity};
use exact_game_rigid_source::*;
use exact_game_tiles::Layer;
use std::{cell::RefCell, fs::File, io::{Write,BufWriter}};
thread_local! {
    static STREAM:RefCell<BufWriter<File>>=RefCell::new(BufWriter::new(File::create(
        std::path::Path::new(&std::env::var("RIGID_TRACE").unwrap()).join(std::thread::current().name().unwrap())
    ).unwrap()));
}
fn record(value:impl std::fmt::Debug){STREAM.with(|s|writeln!(s.borrow_mut(),"{value:?}").unwrap())}
fn saved<T:Data>(v:&T)->(usize,u64){
    let bytes=data::encode(v);
    (bytes.len(),bytes.iter().fold(0xcbf29ce484222325u64,|s,b|(s^*b as u64).wrapping_mul(0x100000001b3)))
}
fn geometry(p:Part,g:&PartGeometry)->u64{
    let mut d=crate::witness::Digest(0xcbf29ce484222325);
    d.part(p,g);d.0
}
pub trait RevisionTrace:RigidSource{
    fn input(&self);
    fn traced_revise(&self,seen:&mut Option<Self::Receipt>,budget:&mut Budget,each:&mut dyn FnMut(Change))->Result<bool,SourceError>{
        self.input();
        record(("revise",self.binding(),self.motion(),seen.as_ref().map(saved),*budget));
        let mut seq=vec![];
        let result=self.revise(seen,budget,&mut |c|{
            seq.push((c.part,c.moved(),c.old.as_ref().map(|g|geometry(c.part,g)),c.new.as_ref().map(|g|geometry(c.part,g))));
            each(c)
        });
        record((result,*budget,seen.as_ref().map(saved),seq));result
    }
}
impl RevisionTrace for RigidTiles<'_>{
    fn input(&self){record(("tiles",saved(self.layer),saved(self.edits),self.watch.compared(),self.watch.tallied()))}
}
impl RevisionTrace for RigidHeights<'_>{
    fn input(&self){record(("heights",saved(self.heights),self.heights.version(),self.heights.pending()))}
}
pub trait ReadTrace:Accepted {
    fn traced_cells(&self,w:Window)->Result<Cells,SourceError>{
        let r=self.cells(w);record(("cells",self.owner(),w,r));r
    }
    fn traced_part(&self,p:Part,b:&mut Budget)->Result<Option<PartGeometry>,SourceError>{
        let before=*b;
        let r=self.part(p,b);
        record(("part",p,before,*b,r.as_ref().map(|g|g.as_ref().map(|v|geometry(p,v)))));r
    }
    fn traced_list(&self,r:&[Cells],b:&mut Budget,each:&mut dyn FnMut(Part,PartGeometry))->Result<(),SourceError>{
        let before=*b;
        let mut seq=vec![];
        let result=self.list(r,b,&mut |p,g|{seq.push((p,geometry(p,&g)));each(p,g)});
        record(("list",r,before,*b,result,seq));result
    }
}
impl<T:Accepted> ReadTrace for T{}
pub trait WatchTrace{
    fn traced_observe(&mut self,e:Entity,l:&Layer,a:&mut TileEdits)->Result<(),SourceError>;
    fn traced_observe_with(&mut self,e:Entity,l:&Layer,a:&mut TileEdits,f:Faults)->Result<(),SourceError>;
}
impl WatchTrace for TileWatch{
    fn traced_observe(&mut self,e:Entity,l:&Layer,a:&mut TileEdits)->Result<(),SourceError>{
        self.traced_observe_with(e,l,a,Faults::NONE)
    }
    fn traced_observe_with(&mut self,e:Entity,l:&Layer,a:&mut TileEdits,f:Faults)->Result<(),SourceError>{
        record(("watch",e,saved(l),saved(a),f));
        let r=self.observe_with(e,l,a,f);
        record((r,self.compared(),self.tallied(),saved(a)));r
    }
}
pub trait MotionTrace{
    fn traced_reach_with(self,e:Entity,w:Window,f:Faults)->Result<Reach,SourceError>;
    fn traced_reach(self,e:Entity,w:Window)->Result<Reach,SourceError>;
    fn traced_approach_with(self,p:[[f64;3];2],b:bool,s:f32,f:Faults)->Option<Approach>;
}
impl MotionTrace for SourceMotion{
    fn traced_reach_with(self,e:Entity,w:Window,f:Faults)->Result<Reach,SourceError>{
        let r=self.reach_with(e,w,f);
        record(("reach",self,e,w,f,r));r
    }
    fn traced_reach(self,e:Entity,w:Window)->Result<Reach,SourceError>{
        self.traced_reach_with(e,w,Faults::NONE)
    }
    fn traced_approach_with(self,p:[[f64;3];2],b:bool,s:f32,f:Faults)->Option<Approach>{
        let r=self.approach_with(p,b,s,f);record(("approach",self,p,b,s,f,r));r
    }
}
