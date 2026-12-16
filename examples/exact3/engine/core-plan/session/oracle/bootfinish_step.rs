use std::cell::Cell;
struct Plan {bits:u32,stop:u32,route_splits:Vec<()>,log:Cell<u64>,delivered:Cell<u64>}
impl Plan {
    fn has(&self,k:u32)->bool {self.bits&k!=0}
    fn hit(&self,n:u32){self.log.set(self.log.get()*16+u64::from(n));}
    fn issue(&self,n:u32)->Result<(),u32>{
        self.hit(n);
        if self.stop==n {Err(n)}else{Ok(())}
    }
}
struct Links {property_mask:u32,columns:bool}
struct Columns {store:Store}
struct Store {lines:fn(&Plan,&mut ())}
impl Links {
    fn selected_columns<const SELECT:u32>(&self)->Option<Columns>{
        self.columns.then_some(Columns{store:Store{lines:|p,_|p.hit(1)}})
    }
}
mod splits {
    use super::*;
    pub(super) fn apply_column_styles(p:&Plan,_:&mut State<'_>,_:Option<&()>,_:&Plan,_:())->Result<(),u32>{p.issue(2)}
}
struct Live {context:(),active:bool}
impl Live {
    fn stage(&self,p:&Plan,_:&mut (),_:u32,_:&())->Result<(Live,()),u32>{
        p.issue(3)?;
        Ok((Live{context:(),active:true},()))
    }
}
struct Book<'a>{p:&'a Plan,active:bool}
impl Book<'_>{
    fn prepare(&mut self,p:&Plan,_:&Plan,_:(),_:Option<()>,_:&impl Fn(u32))->Result<(),u32>{p.issue(4)}
    fn install(&mut self,_:(),_:u32){self.active=true;self.p.hit(6);}
}
mod data {pub(super) fn root_reads(_:&(),_:Option<()>,_:u32){}}
struct Mounted {names:()}
struct State<'a>{live_times:Option<Box<Live>>,data:Option<Book<'a>>,graph:(),now_ms:u32}
impl State<'_>{
    fn active(&self)->u64{
        u64::from(self.live_times.as_ref().is_some_and(|t|t.active))+
            2*u64::from(self.data.as_ref().is_some_and(|d|d.active))
    }
}
mod delivered {
    pub use exact_core_plan::DELIVERED;
    pub(super) fn named(state:&mut super::State<'_>,p:&super::Plan,_:u32){
        p.hit(7);p.delivered.set(state.active()+1);
    }
}
fn original<const DATA:bool,const SELECT:u32>(p:&Plan, mut state:&mut State<'_>)->Result<(),u32>{
    let links=Links{property_mask:0,columns:p.has(1)};
    let turn=p;
    let mut journal=();
    let router=None::<()>;
    let (split_geom,questions)=((),());
    let mut mounted=Mounted{names:()};
    let (work,live_times)=include!("original_bootfinish_stage.rs")?;
    p.issue(5)?;
    include!("original_bootfinish_install.rs");
    Ok(())
}
pub(super) fn cases(){
    for bits in 0u32..64 {
        for stop in 0u32..6 {
            let p=Plan{bits,stop,route_splits:vec![();usize::from(bits&2!=0)],log:Cell::new(0),delivered:Cell::new(0)};
            let mut state=State{
                live_times:p.has(4).then(||Box::new(Live{context:(),active:false})),
                data:p.has(8).then_some(Book{p:&p,active:false}),graph:(),now_ms:0,
            };
            let result=match (p.has(16),p.has(32)){
                (false,false)=>original::<false,0>(&p,&mut state),
                (true,false)=>original::<true,0>(&p,&mut state),
                (false,true)=>original::<false,{delivered::DELIVERED}>(&p,&mut state),
                (true,true)=>original::<true,{delivered::DELIVERED}>(&p,&mut state),
            };
            super::record(&format!("bootfinish_step_{stop}"),240,"",&[],&[bits.into(),stop.into()],0,
                &[u64::from(result.err().unwrap_or_default()),p.log.get(),state.active(),p.delivered.get()]);
        }
    }
}
